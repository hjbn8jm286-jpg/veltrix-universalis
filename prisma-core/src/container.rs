//! Single-file Prisma container.
//!
//! Public partition bytes sit in the clear. Private and restricted partitions
//! each have their own random data key, wrapped by the Argon2id master key.
//! `inspect` can show public records without a password and reports integrity
//! as unchecked. `verify` requires the password.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use ed25519_dalek::{Signature, Signer, SigningKey, Verifier, VerifyingKey};
use sha2::{Digest, Sha256};

use crate::access::{self, Grant, ADMIN, OWNER_RIGHTS, READ};
use crate::blind::{self, BlindLogEntry, BlindReceipt};
use crate::chunk::{self, ChunkManifest, KIND_CHUNKED, TYPE_CHUNKED};
use crate::chunk_store::ChunkStore;
use crate::corpus;
use crate::error::{Error, Result};
use crate::identity::{TestSubject, ADAPTER};
use crate::index::{self, ObjectIndexEntry, PartitionIndexEntry};
use crate::object::{self, Record};
use crate::pbe::{self, Value};
use crate::proposal::{
    self, Proposal, STATUS_APPROVED, STATUS_NEEDS_REVISION, STATUS_PENDING, STATUS_REJECTED,
};
use crate::seal::{self, Class, NONCE_LEN};
use crate::spectrum::{self, ProjectedObject, ProjectedPartition, Projection};

const MAGIC: &[u8; 4] = corpus::MAGIC;
const VERSION: u16 = corpus::WIRE_VERSION;

#[derive(Clone, Debug)]
struct Partition {
    class: Class,
    data_key: Option<[u8; 32]>,
    wrap_nonce: [u8; NONCE_LEN],
    records: Vec<Record>,
}

#[derive(Clone, Debug)]
struct Revocation {
    subject: String,
    partition: String,
    rights: u32,
}

pub struct Container {
    path: PathBuf,
    master: [u8; 32],
    salt: [u8; 16],
    generation: u64,
    loaded_generation: u64,
    signing: SigningKey,
    partitions: BTreeMap<String, Partition>,
    grants: Vec<Grant>,
    kdf_id: u16,
    container_id: [u8; 16],
    auth_generation: u64,
    revocations: Vec<Revocation>,
    /// 1 keeps the historical signing-key wrap. 2 uses a separate derived key.
    key_schedule: u8,
    auth_trusted: bool,
    adapter: String,
    proposals: Vec<Proposal>,
    blind_log: Vec<BlindLogEntry>,
    /// AETERNITAS: when true, missing/corrupt `.hwm` denies open (no silent downgrade).
    require_highwater: bool,
    /// Optional independent witness file path (outside container dir recommended).
    external_witness_path: Option<PathBuf>,
}

impl Drop for Container {
    fn drop(&mut self) {
        seal::wipe(&mut self.master);
        for part in self.partitions.values_mut() {
            if let Some(key) = part.data_key.as_mut() {
                seal::wipe(key);
            }
            for record in &mut part.records {
                seal::wipe(&mut record.body);
            }
        }
    }
}

#[derive(Clone, Debug)]
pub struct Inspection {
    pub integrity_checked: bool,
    pub generation: u64,
    pub adapter: String,
    pub public_names: Vec<String>,
}

impl Container {
    pub fn create(path: &Path, password: &[u8]) -> Result<Self> {
        Self::create_kdf(path, password, seal::KDF_DEPLOY_CANDIDATE)
    }

    pub fn create_kdf(path: &Path, password: &[u8], kdf_id: u16) -> Result<Self> {
        if kdf_id == seal::KDF_TEST_ONLY {
            return Err(Error::Unsupported("TEST_ONLY kdf refused"));
        }
        Self::create_kdf_policy(path, password, kdf_id, seal::OpenPolicy::DEPLOY)
    }

    pub fn create_kdf_policy(
        path: &Path,
        password: &[u8],
        kdf_id: u16,
        policy: seal::OpenPolicy,
    ) -> Result<Self> {
        let _ = seal::kdf_params(kdf_id)?;
        let salt = seal::random::<16>()?;
        let master = seal::derive_master(password, &salt, kdf_id, policy)?;
        let mut secret = [0u8; 32];
        getrandom::getrandom(&mut secret).map_err(|_| Error::Random)?;
        let signing = SigningKey::from_bytes(&secret);
        seal::wipe(&mut secret);
        let mut partitions = BTreeMap::new();
        for (id, class) in [
            ("public", Class::Public),
            ("private", Class::Private),
            ("restricted", Class::Restricted),
        ] {
            let data_key = if class.encrypted() {
                Some(seal::random::<32>()?)
            } else {
                None
            };
            partitions.insert(
                id.to_string(),
                Partition {
                    class,
                    data_key,
                    wrap_nonce: seal::random::<NONCE_LEN>()?,
                    records: Vec::new(),
                },
            );
        }
        let grants = ["public", "private", "restricted"]
            .into_iter()
            .map(|partition| Grant {
                subject: "owner".into(),
                partition: partition.into(),
                rights: OWNER_RIGHTS,
            })
            .collect();
        let mut container = Self {
            path: path.to_path_buf(),
            master,
            salt,
            generation: 0,
            loaded_generation: 0,
            signing,
            partitions,
            grants,
            kdf_id,
            container_id: seal::random()?,
            auth_generation: 1,
            revocations: Vec::new(),
            key_schedule: 2,
            auth_trusted: true,
            adapter: ADAPTER.into(),
            proposals: Vec::new(),
            blind_log: Vec::new(),
            require_highwater: false,
            external_witness_path: None,
        };
        container.generation = 1;
        container.write_file(None, false)?;
        container.loaded_generation = 1;
        Ok(container)
    }

    /// Bind an independent witness file (Host Implemented — not hardware).
    /// Prefer a path on another volume so triad rollback cannot erase the mark.
    pub fn enable_external_witness(&mut self, witness_path: &Path) -> Result<()> {
        self.require_current_auth()?;
        self.external_witness_path = Some(witness_path.to_path_buf());
        self.write_file(None, false)
    }

    pub fn external_witness_path(&self) -> Option<&Path> {
        self.external_witness_path.as_deref()
    }

    pub fn open(path: &Path, password: &[u8]) -> Result<Self> {
        Self::load(path, password, true, seal::OpenPolicy::DEPLOY)
    }

    pub fn open_policy(path: &Path, password: &[u8], policy: seal::OpenPolicy) -> Result<Self> {
        Self::load(path, password, true, policy)
    }

    pub fn inspect(path: &Path) -> Result<Inspection> {
        let bytes = fs::read(path).map_err(|e| Error::Io(e.to_string()))?;
        let body = split(&bytes)?.2;
        let value = pbe::decode_exact(body)?;
        let generation = uint_field(&value, "generation")?;
        let adapter = text_field(&value, "adapter")?;
        let mut public_names = Vec::new();
        if let Some(part) = partition_value(&value, "public") {
            if part.class == Class::Public {
                for record in decode_records(&part.payload)? {
                    public_names.push(record.name);
                }
            }
        }
        Ok(Inspection {
            integrity_checked: false,
            generation,
            adapter,
            public_names,
        })
    }

    pub fn verify(&self) -> Result<()> {
        let bytes = fs::read(&self.path).map_err(|e| Error::Io(e.to_string()))?;
        check_file(&bytes, &self.master)?;
        Ok(())
    }

    /// Import original bytes without rewriting them. Structured views are separate.
    pub fn import_original(
        &mut self,
        subject: &TestSubject,
        partition: &str,
        name: &str,
        bytes: &[u8],
    ) -> Result<[u8; 16]> {
        if name.contains("..") || name.contains('\0') {
            return Err(Error::BadLength);
        }
        let _ = crate::universalis::detect(name, bytes)?;
        self.import_raw(subject, partition, name, bytes)
    }

    /// Export a converted view. Plaintext targets do not keep Prisma grants.
    pub fn export_converted(
        &self,
        subject: &TestSubject,
        partition: &str,
        name: &str,
        to: crate::universalis::FormatId,
    ) -> Result<crate::universalis::Conversion> {
        self.require_current_auth()?;
        access::require(&self.grants, &subject.name, partition, access::READ)?;
        let bytes = self.read_named(subject, partition, name)?;
        let from = crate::universalis::detect(name, &bytes)?;
        crate::universalis::convert(from, to, &bytes)
    }

    pub fn import_raw(
        &mut self,
        subject: &TestSubject,
        partition: &str,
        name: &str,
        bytes: &[u8],
    ) -> Result<[u8; 16]> {
        self.require_current_auth()?;
        access::require(&self.grants, &subject.name, partition, access::WRITE)?;
        let id = self.put(partition, None, name, bytes, false, None)?;
        self.write_file(None, false)?;
        Ok(id)
    }

    /// Import with an explicit chunk size. Forces `kind=chunked` even below the
    /// auto threshold. Chunk size must be within CORPUS limits.
    pub fn import_chunked(
        &mut self,
        subject: &TestSubject,
        partition: &str,
        name: &str,
        bytes: &[u8],
        chunk_size: usize,
    ) -> Result<[u8; 16]> {
        self.require_current_auth()?;
        access::require(&self.grants, &subject.name, partition, access::WRITE)?;
        let id = self.put(partition, None, name, bytes, false, Some(chunk_size))?;
        self.write_file(None, false)?;
        Ok(id)
    }

    pub fn append_raw(
        &mut self,
        subject: &TestSubject,
        partition: &str,
        id: [u8; 16],
        bytes: &[u8],
    ) -> Result<[u8; 32]> {
        self.require_current_auth()?;
        access::require(&self.grants, &subject.name, partition, access::APPEND)?;
        let name = self.latest(partition, id)?.name;
        self.put(partition, Some(id), &name, bytes, true, None)?;
        let revision = self.latest(partition, id)?.revision;
        self.write_file(None, false)?;
        Ok(revision)
    }

    pub fn update_raw(
        &mut self,
        subject: &TestSubject,
        partition: &str,
        id: [u8; 16],
        name: &str,
        bytes: &[u8],
    ) -> Result<[u8; 32]> {
        self.require_current_auth()?;
        access::require(&self.grants, &subject.name, partition, access::WRITE)?;
        self.put(partition, Some(id), name, bytes, true, None)?;
        let revision = self.latest(partition, id)?.revision;
        self.write_file(None, false)?;
        Ok(revision)
    }

    pub fn read(
        &self,
        subject: &TestSubject,
        partition: &str,
        id: [u8; 16],
    ) -> Result<Vec<u8>> {
        self.require_current_auth()?;
        access::require(&self.grants, &subject.name, partition, access::READ)?;
        let record = self.latest(partition, id)?;
        if record.kind == crate::chunk_store::KIND_CAS {
            self.materialize_cas(partition, &record)
        } else {
            materialize_payload(&record)
        }
    }

    /// Random chunk read for `kind=chunked` objects. Rejects raw objects.
    pub fn read_chunk(
        &self,
        subject: &TestSubject,
        partition: &str,
        id: [u8; 16],
        chunk_index: u32,
    ) -> Result<Vec<u8>> {
        self.require_current_auth()?;
        access::require(&self.grants, &subject.name, partition, access::READ)?;
        let record = self.latest(partition, id)?;
        if record.kind != KIND_CHUNKED {
            return Err(Error::Unsupported("object is not chunked"));
        }
        let manifest = ChunkManifest::decode(&record.body)?;
        Ok(manifest.read_chunk(chunk_index)?.to_vec())
    }

    pub fn partition_index(&self, subject: &TestSubject) -> Result<Vec<PartitionIndexEntry>> {
        self.require_current_auth()?;
        let mut rows = Vec::new();
        for (name, part) in &self.partitions {
            // Listing partition metadata requires READ on that partition.
            if access::require(&self.grants, &subject.name, name, access::READ).is_err() {
                continue;
            }
            let unique = unique_object_count(&part.records);
            rows.push((name.clone(), part.class, unique));
        }
        Ok(index::partition_index(&rows))
    }

    pub fn object_index(
        &self,
        subject: &TestSubject,
        partition: &str,
    ) -> Result<Vec<ObjectIndexEntry>> {
        self.require_current_auth()?;
        access::require(&self.grants, &subject.name, partition, access::READ)?;
        let part = self.partitions.get(partition).ok_or(Error::NotFound)?;
        Ok(index::object_index(partition, part.class, &part.records))
    }

    /// Public projection redacts non-exportable content hashes.
    pub fn object_index_projected(
        &self,
        subject: &TestSubject,
        partition: &str,
    ) -> Result<Vec<ObjectIndexEntry>> {
        let entries = self.object_index(subject, partition)?;
        Ok(index::project_public(&entries))
    }

    /// SPECTRUM view: only partitions with READ, with real payloads from those
    /// partitions alone. Unauthorized partitions are omitted, not blanked in UI.
    pub fn project(&self, subject: &TestSubject) -> Result<Projection> {
        self.require_current_auth()?;
        let mut parts = Vec::new();
        let total = self.partitions.len();
        for (name, part) in &self.partitions {
            if access::require(&self.grants, &subject.name, name, READ).is_err() {
                continue;
            }
            let mut objects = Vec::new();
            for entry in index::object_index(name, part.class, &part.records) {
                let record = latest_in(&part.records, entry.object_id).ok_or(Error::NotFound)?;
                let body = materialize_payload(record)?;
                objects.push(ProjectedObject {
                    object_id: record.id,
                    revision_id: record.revision,
                    name: record.name.clone(),
                    kind: record.kind.clone(),
                    content_hash: if entry.content_hash_exportable {
                        record.content_hash
                    } else {
                        record.content_hash
                    },
                    body,
                });
            }
            parts.push(ProjectedPartition {
                partition_id: name.clone(),
                class: part.class,
                objects,
            });
        }
        spectrum::assert_not_ui_only_filter(parts.len(), total)?;
        Ok(spectrum::projection_from_authorized(&subject.name, parts))
    }

    pub fn role_on(&self, subject: &TestSubject, partition: &str) -> &'static str {
        spectrum::role_label(access::held_rights(&self.grants, &subject.name, partition))
    }

    /// Blind append: APPEND only, no prior plaintext returned, signed receipt,
    /// duplicate submit rejected. Does not grant WRITE.
    pub fn blind_append(
        &mut self,
        subject: &TestSubject,
        partition: &str,
        id: [u8; 16],
        bytes: &[u8],
    ) -> Result<BlindReceipt> {
        self.require_current_auth()?;
        access::require(&self.grants, &subject.name, partition, access::APPEND)?;
        blind::validate_blind_body(bytes)?;
        if self.blind_log.len() >= blind::MAX_BLIND_LOG {
            return Err(Error::TooLarge);
        }
        let previous = self.latest(partition, id)?;
        let parent = previous.revision;
        let hash = object::content_hash(bytes);
        let entry = BlindLogEntry {
            subject: subject.name.clone(),
            partition: partition.into(),
            object_id: id,
            parent_revision: parent,
            content_hash: hash,
        };
        blind::reject_duplicate(&self.blind_log, &entry)?;
        let name = previous.name;
        self.put(partition, Some(id), &name, bytes, true, None)?;
        let revision = self.latest(partition, id)?.revision;
        let input = blind::receipt_sign_input(
            &subject.name,
            partition,
            &id,
            &parent,
            &revision,
            &hash,
        );
        let signature = self.signing.sign(&input).to_bytes();
        self.blind_log.push(entry);
        self.write_file(None, false)?;
        Ok(BlindReceipt {
            subject: subject.name.clone(),
            partition: partition.into(),
            object_id: id,
            parent_revision: parent,
            revision_id: revision,
            content_hash: hash,
            signature,
        })
    }

    pub fn propose(
        &mut self,
        subject: &TestSubject,
        partition: &str,
        object_id: [u8; 16],
        base_revision: [u8; 32],
        proposed_body: &[u8],
        reason: &str,
        evidence: &[u8],
    ) -> Result<[u8; 16]> {
        self.require_current_auth()?;
        access::require(&self.grants, &subject.name, partition, READ)?;
        if self.proposals.len() >= proposal::MAX_PROPOSALS {
            return Err(Error::TooLarge);
        }
        let current = self.latest(partition, object_id)?;
        if current.revision != base_revision {
            return Err(Error::Conflict);
        }
        if proposed_body.len() > proposal::MAX_PROPOSED_BODY
            || reason.len() > proposal::MAX_REASON
            || evidence.len() > proposal::MAX_EVIDENCE
        {
            return Err(Error::TooLarge);
        }
        let id = object::random_id()?;
        let content_hash = object::content_hash(proposed_body);
        let mut proposal = Proposal {
            id,
            proposer: subject.name.clone(),
            partition: partition.into(),
            object_id,
            base_revision,
            proposed_body: proposed_body.to_vec(),
            content_hash,
            reason: reason.into(),
            evidence: evidence.to_vec(),
            status: STATUS_PENDING.into(),
            signature: [0u8; 64],
        };
        proposal.validate_limits()?;
        let input = proposal::proposal_sign_input(&proposal)?;
        proposal.signature = self.signing.sign(&input).to_bytes();
        self.proposals.push(proposal);
        self.write_file(None, false)?;
        Ok(id)
    }

    pub fn list_proposals(&self, subject: &TestSubject, partition: &str) -> Result<Vec<Proposal>> {
        self.require_current_auth()?;
        access::require(&self.grants, &subject.name, partition, READ)?;
        Ok(self
            .proposals
            .iter()
            .filter(|p| p.partition == partition)
            .cloned()
            .collect())
    }

    pub fn approve_proposal(
        &mut self,
        approver: &TestSubject,
        proposal_id: [u8; 16],
    ) -> Result<[u8; 32]> {
        self.require_current_auth()?;
        let index = self
            .proposals
            .iter()
            .position(|p| p.id == proposal_id)
            .ok_or(Error::NotFound)?;
        let proposal = self.proposals[index].clone();
        if proposal.status != STATUS_PENDING && proposal.status != STATUS_NEEDS_REVISION {
            return Err(Error::Conflict);
        }
        access::require(
            &self.grants,
            &approver.name,
            &proposal.partition,
            access::WRITE,
        )?;
        let current = self.latest(&proposal.partition, proposal.object_id)?;
        if current.revision != proposal.base_revision {
            return Err(Error::Conflict);
        }
        let name = current.name;
        self.put(
            &proposal.partition,
            Some(proposal.object_id),
            &name,
            &proposal.proposed_body,
            true,
            None,
        )?;
        let revision = self.latest(&proposal.partition, proposal.object_id)?.revision;
        self.proposals[index].status = STATUS_APPROVED.into();
        self.write_file(None, false)?;
        Ok(revision)
    }

    pub fn reject_proposal(&mut self, approver: &TestSubject, proposal_id: [u8; 16]) -> Result<()> {
        self.set_proposal_status(approver, proposal_id, STATUS_REJECTED)
    }

    pub fn request_proposal_revision(
        &mut self,
        approver: &TestSubject,
        proposal_id: [u8; 16],
    ) -> Result<()> {
        self.set_proposal_status(approver, proposal_id, STATUS_NEEDS_REVISION)
    }

    fn set_proposal_status(
        &mut self,
        approver: &TestSubject,
        proposal_id: [u8; 16],
        status: &str,
    ) -> Result<()> {
        self.require_current_auth()?;
        let index = self
            .proposals
            .iter()
            .position(|p| p.id == proposal_id)
            .ok_or(Error::NotFound)?;
        let partition = self.proposals[index].partition.clone();
        access::require(&self.grants, &approver.name, &partition, access::WRITE)?;
        if self.proposals[index].status != STATUS_PENDING
            && self.proposals[index].status != STATUS_NEEDS_REVISION
        {
            return Err(Error::Conflict);
        }
        self.proposals[index].status = status.into();
        self.write_file(None, false)
    }

    pub fn grant(
        &mut self,
        grantor: &TestSubject,
        subject: &str,
        partition: &str,
        rights: u32,
    ) -> Result<()> {
        if subject.is_empty() || subject.len() > 64 {
            return Err(Error::Identity);
        }
        self.require_current_auth()?;
        access::grant_to(&mut self.grants, &grantor.name, subject, partition, rights)?;
        // Fresh grant supersedes overlapping revocation tombstones (re-authorization).
        for rev in &mut self.revocations {
            if rev.subject == subject && rev.partition == partition {
                rev.rights &= !rights;
            }
        }
        self.revocations.retain(|rev| rev.rights != 0);
        self.auth_generation = self.auth_generation.saturating_add(1);
        self.write_file(None, false)
    }

    pub fn revoke(
        &mut self,
        grantor: &TestSubject,
        subject: &str,
        partition: &str,
        rights: u32,
    ) -> Result<()> {
        self.require_current_auth()?;
        access::revoke_from(&mut self.grants, &grantor.name, subject, partition, rights)?;
        self.revocations.push(Revocation {
            subject: subject.to_string(),
            partition: partition.to_string(),
            rights,
        });
        self.auth_generation = self.auth_generation.saturating_add(1);
        self.write_file(None, false)
    }

    pub fn save_with_budget(&mut self, budget: usize) -> Result<()> {
        self.require_current_auth()?;
        self.write_file(Some(budget), false)
    }

    pub fn save(&mut self) -> Result<()> {
        self.require_current_auth()?;
        self.write_file(None, false)
    }

    pub fn read_named(&self, subject: &TestSubject, partition: &str, name: &str) -> Result<Vec<u8>> {
        self.require_current_auth()?;
        access::require(&self.grants, &subject.name, partition, access::READ)?;
        let record = self
            .partitions
            .get(partition)
            .ok_or(Error::NotFound)?
            .records
            .iter()
            .rev()
            .find(|record| record.name == name)
            .ok_or(Error::NotFound)?;
        if record.kind == crate::chunk_store::KIND_CAS {
            self.materialize_cas(partition, record)
        } else {
            materialize_payload(record)
        }
    }

    pub fn generation(&self) -> u64 {
        self.generation
    }

    pub fn container_id(&self) -> [u8; 16] {
        self.container_id
    }

    pub fn auth_generation(&self) -> u64 {
        self.auth_generation
    }

    pub fn require_highwater(&self) -> bool {
        self.require_highwater
    }

    /// AETERNITAS: pin HighWater as mandatory for this container (persisted on save).
    pub fn enable_require_highwater(&mut self) -> Result<()> {
        self.require_current_auth()?;
        self.require_highwater = true;
        self.write_file(None, false)
    }

    /// Import a large object via external CAS (AETERNITAS Container API).
    /// Chunks are AEAD-sealed before landing in the sidecar store; the container
    /// record holds only an authenticated manifest (`kind=cas.external`).
    pub fn import_cas(
        &mut self,
        subject: &TestSubject,
        partition: &str,
        name: &str,
        bytes: &[u8],
        chunk_size: usize,
    ) -> Result<[u8; 16]> {
        self.require_current_auth()?;
        access::require(&self.grants, &subject.name, partition, access::WRITE)?;
        let id = self.put_cas(partition, None, name, bytes, chunk_size)?;
        self.write_file(None, false)?;
        Ok(id)
    }

    /// Incremental CAS update: rewrite only changed chunk windows (IMMORTALITAS P2B).
    pub fn patch_cas(
        &mut self,
        subject: &TestSubject,
        partition: &str,
        id: [u8; 16],
        new_bytes: &[u8],
        chunk_size: usize,
    ) -> Result<crate::cas_incremental::IncrementalPlan> {
        self.require_current_auth()?;
        access::require(&self.grants, &subject.name, partition, access::WRITE)?;
        let record = self.latest(partition, id)?;
        if record.kind != crate::chunk_store::KIND_CAS {
            return Err(Error::Unsupported("not a cas.external object"));
        }
        let previous = crate::chunk_store::SealedCasManifest::decode(&record.body)?;
        let previous_plain = self.materialize_cas(partition, &record)?;
        let key = self.cas_seal_key(partition)?;
        let mut store = crate::chunk_store::dir::DirChunkStore::open(
            crate::chunk_store::dir::cas_root_for_container(&self.path),
        )?;
        let plan = crate::cas_incremental::plan_incremental_update(
            &mut store,
            &key,
            partition,
            &previous,
            &previous_plain,
            new_bytes,
            chunk_size,
        )?;
        let name = record.name.clone();
        let parent = Some(record.revision);
        let part = self.partitions.get_mut(partition).ok_or(Error::NotFound)?;
        let n = part.records.iter().filter(|r| r.id == id).count() as u64;
        let revision = object::revision_id(&id, parent.as_ref(), &plan.next.content_hash, n);
        let body = plan.next.encode()?;
        part.records.push(Record {
            id,
            revision,
            parent,
            object_type: crate::chunk_store::TYPE_CAS.into(),
            content_hash: plan.next.content_hash,
            name,
            kind: crate::chunk_store::KIND_CAS.into(),
            body,
        });
        self.write_file(None, false)?;
        Ok(plan)
    }

    /// Export a self-contained CAS portable package for one object.
    pub fn export_cas_package(
        &self,
        subject: &TestSubject,
        partition: &str,
        id: [u8; 16],
    ) -> Result<crate::cas_portable::PortablePackage> {
        self.require_current_auth()?;
        access::require(&self.grants, &subject.name, partition, access::READ)?;
        let record = self.latest(partition, id)?;
        if record.kind != crate::chunk_store::KIND_CAS {
            return Err(Error::Unsupported("not a cas.external object"));
        }
        let manifest = crate::chunk_store::SealedCasManifest::decode(&record.body)?;
        if manifest.content_hash != record.content_hash {
            return Err(Error::Integrity);
        }
        let store = crate::chunk_store::dir::DirChunkStore::open(
            crate::chunk_store::dir::cas_root_for_container(&self.path),
        )?;
        let mut chunks = Vec::new();
        for h in &manifest.sealed_chunk_hashes {
            let sealed = store.get(h)?;
            chunks.push(crate::cas_portable::PortableChunk {
                hash: *h,
                sealed,
            });
        }
        let pkg = crate::cas_portable::PortablePackage {
            container_id: self.container_id,
            partition: partition.into(),
            object_name: record.name,
            manifest,
            chunks,
        };
        pkg.require_complete()?;
        Ok(pkg)
    }

    /// Stream a byte range from a CAS object without assembling the full payload.
    pub fn read_cas_range(
        &self,
        subject: &TestSubject,
        partition: &str,
        id: [u8; 16],
        offset: u64,
        len: usize,
    ) -> Result<Vec<u8>> {
        self.require_current_auth()?;
        access::require(&self.grants, &subject.name, partition, access::READ)?;
        let record = self.latest(partition, id)?;
        if record.kind != crate::chunk_store::KIND_CAS {
            return Err(Error::Unsupported("not a cas.external object"));
        }
        let manifest = crate::chunk_store::SealedCasManifest::decode(&record.body)?;
        if manifest.content_hash != record.content_hash {
            return Err(Error::Integrity);
        }
        if offset > manifest.total_len {
            return Err(Error::BadLength);
        }
        let end = core::cmp::min(offset.saturating_add(len as u64), manifest.total_len);
        let need = (end - offset) as usize;
        let mut out = Vec::with_capacity(need);
        let mut cursor = 0u64;
        let store = crate::chunk_store::dir::DirChunkStore::open(
            crate::chunk_store::dir::cas_root_for_container(&self.path),
        )?;
        let key = self.cas_seal_key(partition)?;
        for sealed_hash in &manifest.sealed_chunk_hashes {
            let sealed = store.get(sealed_hash)?;
            let plain = crate::chunk_store::open_cas_chunk(&key, partition, sealed_hash, &sealed)?;
            let chunk_start = cursor;
            let chunk_end = cursor + plain.len() as u64;
            if chunk_end <= offset {
                cursor = chunk_end;
                continue;
            }
            if chunk_start >= end {
                break;
            }
            let local_from = offset.saturating_sub(chunk_start) as usize;
            let local_to = core::cmp::min(plain.len(), (end - chunk_start) as usize);
            out.extend_from_slice(&plain[local_from..local_to]);
            cursor = chunk_end;
            if out.len() >= need {
                break;
            }
        }
        if out.len() != need {
            return Err(Error::Integrity);
        }
        Ok(out)
    }

    pub fn read_vid(
        &self,
        registry: &crate::vid::VidRegistry,
        key_id: &[u8; 16],
        signature: &[u8; 64],
        challenge: &[u8; 16],
        partition: &str,
        object: [u8; 16],
        not_after: u64,
    ) -> Result<Vec<u8>> {
        self.require_current_auth()?;
        registry.authorize(
            &self.grants,
            key_id,
            signature,
            &self.container_id,
            challenge,
            self.auth_generation,
            partition,
            "read",
            not_after,
            access::READ,
        )?;
        let record = self.latest(partition, object)?;
        materialize_payload(&record)
    }

    fn put(
        &mut self,
        partition: &str,
        existing: Option<[u8; 16]>,
        name: &str,
        bytes: &[u8],
        link_parent: bool,
        force_chunk_size: Option<usize>,
    ) -> Result<[u8; 16]> {
        if bytes.len() > pbe::MAX_BYTES {
            return Err(Error::TooLarge);
        }
        if name.is_empty() || name.len() > 256 || name.contains('/') || name.contains('\0') {
            return Err(Error::BadLength);
        }
        let part = self.partitions.get_mut(partition).ok_or(Error::NotFound)?;
        let (id, parent, n) = if let Some(id) = existing {
            let previous = latest_in(&part.records, id).ok_or(Error::NotFound)?.clone();
            let n = part.records.iter().filter(|r| r.id == id).count() as u64;
            let parent = if link_parent { Some(previous.revision) } else { None };
            (id, parent, n)
        } else {
            (object::random_id()?, None, 0)
        };
        let hash = object::content_hash(bytes);
        let revision = object::revision_id(&id, parent.as_ref(), &hash, n);
        let identity = object::IdentityTriple::new(id, hash, revision);
        identity.validate_distinct_roles()?;
        let (kind, object_type, body) = if let Some(chunk_size) = force_chunk_size {
            let manifest = ChunkManifest::split(bytes, chunk_size)?;
            (KIND_CHUNKED.into(), TYPE_CHUNKED.into(), manifest.encode()?)
        } else if chunk::should_auto_chunk(bytes.len()) {
            let manifest = ChunkManifest::split(bytes, chunk::DEFAULT_CHUNK_SIZE)?;
            (KIND_CHUNKED.into(), TYPE_CHUNKED.into(), manifest.encode()?)
        } else {
            ("raw".into(), "file.raw".into(), bytes.to_vec())
        };
        if body.len() > pbe::MAX_BYTES {
            return Err(Error::TooLarge);
        }
        part.records.push(Record {
            id,
            revision,
            parent,
            object_type,
            content_hash: hash,
            name: name.into(),
            kind,
            body,
        });
        Ok(id)
    }

    fn put_cas(
        &mut self,
        partition: &str,
        existing: Option<[u8; 16]>,
        name: &str,
        bytes: &[u8],
        chunk_size: usize,
    ) -> Result<[u8; 16]> {
        if bytes.is_empty() {
            return Err(Error::BadLength);
        }
        if name.is_empty() || name.len() > 256 || name.contains('\0') {
            return Err(Error::BadLength);
        }
        // Zone-style names may contain a single path prefix; reject `..` traversal.
        if name.contains("..") {
            return Err(Error::BadLength);
        }
        let _part = self.partitions.get(partition).ok_or(Error::NotFound)?;
        let (id, parent, n) = if let Some(id) = existing {
            let part = self.partitions.get(partition).ok_or(Error::NotFound)?;
            let previous = latest_in(&part.records, id).ok_or(Error::NotFound)?.clone();
            let n = part.records.iter().filter(|r| r.id == id).count() as u64;
            (id, Some(previous.revision), n)
        } else {
            (object::random_id()?, None, 0)
        };
        let hash = object::content_hash(bytes);
        let revision = object::revision_id(&id, parent.as_ref(), &hash, n);
        let key = self.cas_seal_key(partition)?;
        let (plan, chunks) = crate::chunk_store::CasManifest::plan(bytes, chunk_size)?;
        let mut store = crate::chunk_store::dir::DirChunkStore::open(
            crate::chunk_store::dir::cas_root_for_container(&self.path),
        )?;
        let mut sealed_hashes = Vec::new();
        for chunk in &chunks {
            let (sealed_hash, sealed) = crate::chunk_store::seal_cas_chunk(&key, partition, chunk)?;
            store.put(&sealed_hash, &sealed)?;
            sealed_hashes.push(sealed_hash);
        }
        let manifest = crate::chunk_store::SealedCasManifest {
            chunk_size: plan.chunk_size,
            total_len: plan.total_len,
            content_hash: hash,
            sealed_chunk_hashes: sealed_hashes,
            aead: String::from("xchacha20poly1305"),
        };
        let body = manifest.encode()?;
        if body.len() > pbe::MAX_BYTES {
            return Err(Error::TooLarge);
        }
        let part = self.partitions.get_mut(partition).ok_or(Error::NotFound)?;
        part.records.push(Record {
            id,
            revision,
            parent,
            object_type: crate::chunk_store::TYPE_CAS.into(),
            content_hash: hash,
            name: name.into(),
            kind: crate::chunk_store::KIND_CAS.into(),
            body,
        });
        Ok(id)
    }

    fn cas_seal_key(&self, partition: &str) -> Result<[u8; 32]> {
        if let Some(part) = self.partitions.get(partition) {
            if let Some(key) = part.data_key {
                return Ok(key);
            }
        }
        seal::cas_key(&self.master, partition)
    }

    fn materialize_cas(&self, partition: &str, record: &Record) -> Result<Vec<u8>> {
        let manifest = crate::chunk_store::SealedCasManifest::decode(&record.body)?;
        if manifest.content_hash != record.content_hash {
            return Err(Error::Integrity);
        }
        let store = crate::chunk_store::dir::DirChunkStore::open(
            crate::chunk_store::dir::cas_root_for_container(&self.path),
        )?;
        let key = self.cas_seal_key(partition)?;
        let mut out = Vec::with_capacity(manifest.total_len as usize);
        for sealed_hash in &manifest.sealed_chunk_hashes {
            let sealed = store.get(sealed_hash)?;
            let plain = crate::chunk_store::open_cas_chunk(&key, partition, sealed_hash, &sealed)?;
            out.extend_from_slice(&plain);
        }
        if object::content_hash(&out) != record.content_hash
            || object::content_hash(&out) != manifest.content_hash
            || out.len() as u64 != manifest.total_len
        {
            return Err(Error::Integrity);
        }
        Ok(out)
    }

    fn latest(&self, partition: &str, id: [u8; 16]) -> Result<Record> {
        let part = self.partitions.get(partition).ok_or(Error::NotFound)?;
        latest_in(&part.records, id).cloned().ok_or(Error::NotFound)
    }

    fn require_current_auth(&self) -> Result<()> {
        if self.key_schedule >= 2 && !self.auth_trusted {
            Err(Error::Denied)
        } else {
            Ok(())
        }
    }

    fn write_file(&mut self, budget: Option<usize>, replace_corrupt: bool) -> Result<()> {
        if self.path.exists() {
            let bytes = fs::read(&self.path).map_err(|e| Error::Io(e.to_string()))?;
            match authenticated_generation(&bytes, &self.master) {
                Ok(generation) if generation != self.loaded_generation => return Err(Error::Conflict),
                Ok(_) => {}
                Err(_) if replace_corrupt => {}
                Err(err) => return Err(err),
            }
        }
        let auth_file = auth_path(&self.path);
        if self.key_schedule >= 2 && (self.path.exists() || auth_file.exists()) {
            match read_auth(&auth_file, &self.master, &self.container_id) {
                Ok(state) if state.generation > self.auth_generation => return Err(Error::Denied),
                Ok(state) if state.generation == self.auth_generation => {
                    // Same auth gen: merge disk revocations (concurrent writers).
                    apply_revocations(&mut self.grants, &state.revocations);
                }
                Ok(_) => {
                    // Local auth_generation is ahead (pending grant/revoke); keep in-memory grants.
                }
                Err(_) => return Err(Error::Denied),
            }
        }
        self.generation = self.generation.max(1);
        if self.loaded_generation != 0 {
            self.generation = self.loaded_generation + 1;
        }
        let body = self.encode_body()?;
        let sig = self.signing.sign(&signed_message(self.kdf_id, &self.salt, &body)).to_bytes();
        let mut signed = Vec::new();
        push_frame(&mut signed, self.kdf_id, &self.salt, &body, &sig);
        let tag = seal::mac(&self.master, &signed)?;
        signed.extend_from_slice(&tag);
        let file_mac = container_file_mac(&signed)?;
        if self.key_schedule >= 2 {
            let auth_bytes = encode_auth_bytes(self, &file_mac)?;
            let hwm_bytes = encode_hwm_bytes(self, &file_mac)?;
            let mut journal = crate::commit_journal::CommitJournal {
                container_id: self.container_id,
                generation: self.generation,
                auth_generation: self.auth_generation,
                container_mac: file_mac,
                auth_bytes: auth_bytes.clone(),
                hwm_bytes: hwm_bytes.clone(),
                stage: crate::commit_journal::Stage::Prepared,
            };
            write_journal(&self.path, &self.master, &journal)?;
            write_atomic(&self.path, &signed, budget)?;
            self.loaded_generation = self.generation;
            journal.stage = crate::commit_journal::Stage::PrsmDone;
            write_journal(&self.path, &self.master, &journal)?;
            crate::durable::write_durable(&auth_path(&self.path), &auth_bytes, None)?;
            journal.stage = crate::commit_journal::Stage::AuthDone;
            write_journal(&self.path, &self.master, &journal)?;
            crate::durable::write_durable(&hwm_path(&self.path), &hwm_bytes, None)?;
            journal.stage = crate::commit_journal::Stage::Committed;
            write_journal(&self.path, &self.master, &journal)?;
            clear_journal(&self.path)?;
            if let Some(wpath) = &self.external_witness_path {
                let mark = crate::highwater::HighWater {
                    container_id: self.container_id,
                    generation: self.generation,
                    auth_generation: self.auth_generation,
                    container_mac: file_mac,
                };
                let witness = crate::external_witness::FileWitness {
                    path: wpath.display().to_string(),
                    mark,
                };
                witness.store(&self.master)?;
            }
        } else {
            write_atomic(&self.path, &signed, budget)?;
            self.loaded_generation = self.generation;
        }
        Ok(())
    }

    fn encode_body(&self) -> Result<Vec<u8>> {
        let mut parts = Vec::new();
        for (id, part) in &self.partitions {
            let records = encode_records(&part.records)?;
            let (wrap_nonce, wrapped, data_nonce, payload) = if part.class.encrypted() {
                let key = part.data_key.ok_or(Error::Crypto)?;
                let data_nonce = seal::random::<NONCE_LEN>()?;
                let payload = seal::seal(
                    &key,
                    &data_nonce,
                    &data_aad(id, part.class, self.generation),
                    &records,
                )?;
                let wrapped = seal::wrap_key(&self.master, id, &part.wrap_nonce, &key)?;
                (part.wrap_nonce.to_vec(), wrapped, data_nonce.to_vec(), payload)
            } else {
                (Vec::new(), Vec::new(), Vec::new(), records)
            };
            parts.push(pbe::map(vec![
                ("class", Value::Text(part.class.as_str().into())),
                ("data_nonce", Value::Bytes(data_nonce)),
                ("id", Value::Text(id.clone())),
                ("payload", Value::Bytes(payload)),
                ("wrap_nonce", Value::Bytes(wrap_nonce)),
                ("wrapped_key", Value::Bytes(wrapped)),
            ])?);
        }
        let mut grants = Vec::new();
        for grant in &self.grants {
            grants.push(pbe::map(vec![
                ("partition", Value::Text(grant.partition.clone())),
                ("rights", Value::Uint(u64::from(grant.rights))),
                ("subject", Value::Text(grant.subject.clone())),
            ])?);
        }
        let sign_nonce = seal::random::<NONCE_LEN>()?;
        let wrapping = if self.key_schedule >= 2 {
            seal::sign_wrap_key(&self.master)?
        } else {
            self.master
        };
        let sign_wrapped = seal::seal(&wrapping, &sign_nonce, b"prisma-sign-v1", &self.signing.to_bytes())?;
        let mut revocations = Vec::new();
        for rev in &self.revocations {
            revocations.push(pbe::map(vec![
                ("partition", Value::Text(rev.partition.clone())),
                ("rights", Value::Uint(u64::from(rev.rights))),
                ("subject", Value::Text(rev.subject.clone())),
            ])?);
        }
        let mut proposals = Vec::new();
        for proposal in &self.proposals {
            proposals.push(proposal.encode()?);
        }
        let mut blind_log = Vec::new();
        for entry in &self.blind_log {
            blind_log.push(entry.encode()?);
        }
        let value = pbe::map(vec![
            ("adapter", Value::Text(self.adapter.clone())),
            ("auth_generation", Value::Uint(self.auth_generation)),
            ("blind_log", Value::Array(blind_log)),
            ("container_id", Value::Bytes(self.container_id.to_vec())),
            (
                "external_witness",
                match &self.external_witness_path {
                    Some(p) => Value::Text(p.display().to_string()),
                    None => Value::Null,
                },
            ),
            ("generation", Value::Uint(self.generation)),
            ("grants", Value::Array(grants)),
            ("key_schedule", Value::Uint(u64::from(self.key_schedule))),
            ("partitions", Value::Array(parts)),
            ("proposals", Value::Array(proposals)),
            ("require_highwater", Value::Bool(self.require_highwater)),
            ("revocations", Value::Array(revocations)),
            ("sign_nonce", Value::Bytes(sign_nonce.to_vec())),
            ("sign_pub", Value::Bytes(self.signing.verifying_key().to_bytes().to_vec())),
            ("sign_wrap", Value::Text(if self.key_schedule >= 2 { "purpose-v1" } else { "legacy" }.into())),
            ("sign_wrapped", Value::Bytes(sign_wrapped)),
        ])?;
        pbe::encode(&value)
    }

    fn load(path: &Path, password: &[u8], check: bool, policy: seal::OpenPolicy) -> Result<Self> {
        let bytes = fs::read(path).map_err(|e| Error::Io(e.to_string()))?;
        let (kdf_id, salt, body, mac_ok_prefix) = split(&bytes)?;
        let master = seal::derive_master(password, &salt, kdf_id, policy)?;
        if check {
            check_mac_bytes(&bytes, &master)?;
        }
        let value = pbe::decode_exact(body)?;
        let adapter = text_field(&value, "adapter")?;
        if adapter != ADAPTER && adapter != crate::vid::NATIVE_ADAPTER {
            return Err(Error::Identity);
        }
        let generation = uint_field(&value, "generation")?;
        let key_schedule = optional_uint(&value, "key_schedule")?.unwrap_or(1) as u8;
        let auth_generation = optional_uint(&value, "auth_generation")?.unwrap_or(generation);
        let container_id = optional_id(&value, "container_id")?;
        // Complete interrupted multi-file publish before PairSeal/HWM checks.
        recover_incomplete_commit(path, &master, &container_id)?;
        let signing = unwrap_signing(&master, &value, key_schedule)?;
        let mut partitions = BTreeMap::new();
        let Value::Array(part_values) = field(&value, "partitions")? else {
            return Err(Error::BadLength);
        };
        for part_value in part_values {
            let parsed = parse_partition(part_value)?;
            let _records = if parsed.class.encrypted() {
                let key = seal::unwrap_key(&master, &parsed.id, &parsed.wrap_nonce, &parsed.wrapped_key)?;
                let plain = seal::open(
                    &key,
                    &parsed.data_nonce,
                    &data_aad(&parsed.id, parsed.class, generation),
                    &parsed.payload,
                )?;
                let records = decode_records(&plain)?;
                partitions.insert(
                    parsed.id,
                    Partition {
                        class: parsed.class,
                        data_key: Some(key),
                        wrap_nonce: parsed.wrap_nonce,
                        records,
                    },
                );
            } else {
                let records = decode_records(&parsed.payload)?;
                partitions.insert(
                    parsed.id,
                    Partition {
                        class: parsed.class,
                        data_key: None,
                        wrap_nonce: [0u8; NONCE_LEN],
                        records,
                    },
                );
            };
        }
        let mut grants = Vec::new();
        let Value::Array(grant_values) = field(&value, "grants")? else {
            return Err(Error::BadLength);
        };
        for grant_value in grant_values {
            grants.push(Grant {
                subject: text_field(grant_value, "subject")?,
                partition: text_field(grant_value, "partition")?,
                rights: u32::try_from(uint_field(grant_value, "rights")?).map_err(|_| Error::Overflow)?,
            });
        }
        let mut revocations = Vec::new();
        if let Some(Value::Array(items)) = optional_field(&value, "revocations") {
            for item in items {
                revocations.push(Revocation {
                    subject: text_field(item, "subject")?,
                    partition: text_field(item, "partition")?,
                    rights: u32::try_from(uint_field(item, "rights")?).map_err(|_| Error::Overflow)?,
                });
            }
        }
        apply_revocations(&mut grants, &revocations);
        let file_mac = container_file_mac(&bytes)?;
        let (auth_generation, auth_trusted, revocations) = if key_schedule >= 2 {
            match read_auth(&auth_path(path), &master, &container_id) {
                Ok(state) => {
                    let decoded = crate::witness::DecodedAuth {
                        version: state.version,
                        generation: state.generation,
                        revocations: state
                            .revocations
                            .iter()
                            .map(|rev| crate::witness::Revocation {
                                subject: rev.subject.clone(),
                                partition: rev.partition.clone(),
                                rights: rev.rights,
                            })
                            .collect(),
                        container_mac: state.container_mac,
                        bound_generation: state.bound_generation,
                    };
                    let pair = crate::witness::pair_check(&decoded, &file_mac, generation);
                    let auth_forward = match pair {
                        crate::witness::PairCheck::BoundOk => false,
                        crate::witness::PairCheck::AuthForward => true,
                        crate::witness::PairCheck::StaleAuth => return Err(Error::Integrity),
                    };
                    let hwm_file = hwm_path(path);
                    let require_hw = match optional_field(&value, "require_highwater") {
                        Some(Value::Bool(v)) => *v,
                        _ => false,
                    };
                    if hwm_file.exists() {
                        let hwm_bytes = fs::read(&hwm_file).map_err(|e| Error::Io(e.to_string()))?;
                        let mark = crate::highwater::HighWater::decode(
                            &hwm_bytes,
                            &master,
                            &container_id,
                        )?;
                        if !mark.admits_ex(
                            generation,
                            state.generation.max(auth_generation),
                            &file_mac,
                            auth_forward,
                        ) {
                            return Err(Error::Denied);
                        }
                    } else if require_hw {
                        return Err(Error::Denied);
                    }
                    if let Some(Value::Text(wpath)) = optional_field(&value, "external_witness") {
                        if !wpath.is_empty() {
                            let witness = crate::external_witness::FileWitness::load(
                                Path::new(wpath),
                                &master,
                                &container_id,
                            )?;
                            let observed = crate::trusted_anchor::AnchorState {
                                container_id,
                                generation,
                                auth_generation: state.generation.max(auth_generation),
                                digest: file_mac,
                            };
                            if !crate::trusted_anchor::TrustedAnchor::admits(&witness, &observed) {
                                return Err(Error::Denied);
                            }
                        }
                    }
                    let mut merged = revocations;
                    merged.extend(state.revocations);
                    apply_revocations(&mut grants, &merged);
                    (auth_generation.max(state.generation), true, merged)
                }
                Err(_) => (auth_generation, false, revocations),
            }
        } else {
            (auth_generation, true, revocations)
        };
        let mut proposals = Vec::new();
        if let Some(Value::Array(items)) = optional_field(&value, "proposals") {
            if items.len() > proposal::MAX_PROPOSALS {
                return Err(Error::TooLarge);
            }
            for item in items {
                let parsed = Proposal::decode(item)?;
                parsed.validate_limits()?;
                proposals.push(parsed);
            }
        }
        let mut blind_log = Vec::new();
        if let Some(Value::Array(items)) = optional_field(&value, "blind_log") {
            if items.len() > blind::MAX_BLIND_LOG {
                return Err(Error::TooLarge);
            }
            for item in items {
                blind_log.push(BlindLogEntry::decode(item)?);
            }
        }
        let pub_bytes = bytes_field(&value, "sign_pub")?;
        if pub_bytes.as_slice() != signing.verifying_key().as_bytes() {
            return Err(Error::Integrity);
        }
        let _ = mac_ok_prefix;
        verify_signature(kdf_id, &salt, body, &bytes, &signing.verifying_key())?;
        let require_highwater = match optional_field(&value, "require_highwater") {
            Some(Value::Bool(v)) => *v,
            None => false,
            Some(_) => return Err(Error::BadLength),
        };
        let external_witness_path = match optional_field(&value, "external_witness") {
            Some(Value::Text(p)) if !p.is_empty() => Some(PathBuf::from(p)),
            Some(Value::Null) | None => None,
            Some(_) => return Err(Error::BadLength),
        };
        Ok(Self {
            path: path.to_path_buf(),
            master,
            salt,
            generation,
            loaded_generation: generation,
            signing,
            partitions,
            grants,
            kdf_id,
            container_id,
            auth_generation,
            revocations,
            key_schedule,
            auth_trusted,
            adapter,
            proposals,
            blind_log,
            require_highwater,
            external_witness_path,
        })
    }
}

pub fn recover(path: &Path, password: &[u8]) -> Result<()> {
    recover_policy(path, password, seal::OpenPolicy::DEPLOY)
}

pub fn recover_policy(path: &Path, password: &[u8], policy: seal::OpenPolicy) -> Result<()> {
    let bytes = fs::read(path).map_err(|e| Error::Io(e.to_string()))?;
    if password_opens(&bytes, password, policy) {
        return Ok(());
    }
    let bak = backup_path(path);
    let previous = fs::read(&bak).map_err(|_| Error::NotFound)?;
    if !password_opens(&previous, password, policy) {
        return Err(Error::Integrity);
    }
    let stage = path.with_extension("stage");
    write_atomic(&stage, &previous, None)?;
    let loaded = Container::load(&stage, password, true, policy);
    let _ = fs::remove_file(auth_path(&stage));
    let _ = fs::remove_file(&stage);
    let mut loaded = loaded?;
    if loaded.key_schedule >= 2 {
        match read_auth(&auth_path(path), &loaded.master, &loaded.container_id) {
            Ok(state) => {
                loaded.revocations.extend(state.revocations);
                apply_revocations(&mut loaded.grants, &loaded.revocations);
                loaded.auth_generation = loaded.auth_generation.max(state.generation);
                loaded.auth_trusted = true;
            }
            Err(_) => return Err(Error::Denied),
        }
    }
    loaded.path = path.to_path_buf();
    loaded.write_file(None, true)?;
    Ok(())
}

/// Host durable single-file replace (see `durable::write_durable`).
///
/// Does **not** alone provide multi-file atomicity; pair with commit journal.
pub fn write_atomic(path: &Path, bytes: &[u8], budget: Option<usize>) -> Result<()> {
    crate::durable::write_durable(path, bytes, budget)
}

fn password_opens(bytes: &[u8], password: &[u8], policy: seal::OpenPolicy) -> bool {
    let Ok((kdf_id, salt, _, _)) = split(bytes) else {
        return false;
    };
    let Ok(master) = seal::derive_master(password, &salt, kdf_id, policy) else {
        return false;
    };
    check_mac_bytes(bytes, &master).is_ok()
}

fn check_file(bytes: &[u8], master: &[u8; 32]) -> Result<()> {
    check_mac_bytes(bytes, master)
}

fn check_mac_bytes(bytes: &[u8], master: &[u8; 32]) -> Result<()> {
    if bytes.len() < 4 + 2 + 2 + 16 + 4 + 64 + 32 {
        return Err(Error::Truncated);
    }
    let (body, tag) = bytes.split_at(bytes.len() - 32);
    seal::check_mac(master, body, tag)
}

fn split(bytes: &[u8]) -> Result<(u16, [u8; 16], &[u8], &[u8])> {
    if bytes.len() < 4 + 2 + 2 + 16 + 4 + 64 + 32 || &bytes[0..4] != MAGIC {
        return Err(Error::BadLength);
    }
    let version = u16::from_le_bytes([bytes[4], bytes[5]]);
    if version != VERSION {
        return Err(Error::Unsupported("container version"));
    }
    let kdf_id = u16::from_le_bytes([bytes[6], bytes[7]]);
    let mut salt = [0u8; 16];
    salt.copy_from_slice(&bytes[8..24]);
    let body_len = u32::from_le_bytes(bytes[24..28].try_into().unwrap()) as usize;
    let body_end = 28 + body_len;
    let sig_end = body_end + 64;
    if sig_end + 32 != bytes.len() {
        return Err(Error::BadLength);
    }
    Ok((kdf_id, salt, &bytes[28..body_end], &bytes[..sig_end]))
}

fn authenticated_generation(bytes: &[u8], master: &[u8; 32]) -> Result<u64> {
    check_mac_bytes(bytes, master)?;
    let body = split(bytes)?.2;
    uint_field(&pbe::decode_exact(body)?, "generation")
}

fn push_frame(out: &mut Vec<u8>, kdf_id: u16, salt: &[u8; 16], body: &[u8], sig: &[u8; 64]) {
    out.extend_from_slice(MAGIC);
    out.extend_from_slice(&VERSION.to_le_bytes());
    out.extend_from_slice(&kdf_id.to_le_bytes());
    out.extend_from_slice(salt);
    out.extend_from_slice(&(body.len() as u32).to_le_bytes());
    out.extend_from_slice(body);
    out.extend_from_slice(sig);
}

fn signed_message(kdf_id: u16, salt: &[u8; 16], body: &[u8]) -> [u8; 32] {
    let mut hasher = Sha256::new();
    hasher.update(MAGIC);
    hasher.update(VERSION.to_le_bytes());
    hasher.update(kdf_id.to_le_bytes());
    hasher.update(salt);
    hasher.update(body);
    let dig = hasher.finalize();
    let mut out = [0u8; 32];
    out.copy_from_slice(&dig);
    out
}

fn verify_signature(kdf_id: u16, salt: &[u8; 16], body: &[u8], file: &[u8], key: &VerifyingKey) -> Result<()> {
    let (_, _, _, signed_prefix) = split(file)?;
    let sig_bytes = &signed_prefix[signed_prefix.len() - 64..];
    let mut sig = [0u8; 64];
    sig.copy_from_slice(sig_bytes);
    let signature = Signature::from_bytes(&sig);
    key.verify(&signed_message(kdf_id, salt, body), &signature)
        .map_err(|_| Error::Integrity)
}

fn unwrap_signing(master: &[u8; 32], value: &Value, key_schedule: u8) -> Result<SigningKey> {
    let nonce = bytes_n::<NONCE_LEN>(&bytes_field(value, "sign_nonce")?)?;
    let wrapped = bytes_field(value, "sign_wrapped")?;
    let key = if key_schedule >= 2 {
        seal::sign_wrap_key(master)?
    } else {
        *master
    };
    let secret = seal::open(&key, &nonce, b"prisma-sign-v1", &wrapped)?;
    if secret.len() != 32 {
        return Err(Error::Crypto);
    }
    let mut raw = [0u8; 32];
    raw.copy_from_slice(&secret);
    let mut secret = secret;
    seal::wipe(&mut secret);
    let key = SigningKey::from_bytes(&raw);
    seal::wipe(&mut raw);
    Ok(key)
}

struct ParsedPart {
    id: String,
    class: Class,
    wrap_nonce: [u8; NONCE_LEN],
    wrapped_key: Vec<u8>,
    data_nonce: [u8; NONCE_LEN],
    payload: Vec<u8>,
}

fn parse_partition(value: &Value) -> Result<ParsedPart> {
    let id = text_field(value, "id")?;
    let class = Class::parse(&text_field(value, "class")?)?;
    let wrap_raw = bytes_field(value, "wrap_nonce")?;
    let data_raw = bytes_field(value, "data_nonce")?;
    let wrap_nonce = if class.encrypted() {
        bytes_n::<NONCE_LEN>(&wrap_raw)?
    } else {
        [0u8; NONCE_LEN]
    };
    let data_nonce = if class.encrypted() {
        bytes_n::<NONCE_LEN>(&data_raw)?
    } else {
        [0u8; NONCE_LEN]
    };
    Ok(ParsedPart {
        id,
        class,
        wrap_nonce,
        wrapped_key: bytes_field(value, "wrapped_key")?,
        data_nonce,
        payload: bytes_field(value, "payload")?,
    })
}

fn partition_value(root: &Value, id: &str) -> Option<ParsedPart> {
    let Value::Array(parts) = field(root, "partitions").ok()? else {
        return None;
    };
    for part in parts {
        if let Ok(parsed) = parse_partition(part) {
            if parsed.id == id {
                return Some(parsed);
            }
        }
    }
    None
}

fn encode_records(records: &[Record]) -> Result<Vec<u8>> {
    let mut values = Vec::new();
    for record in records {
        values.push(record.to_value()?);
    }
    pbe::encode(&Value::Array(values))
}

fn decode_records(bytes: &[u8]) -> Result<Vec<Record>> {
    let value = pbe::decode_exact(bytes)?;
    let Value::Array(items) = value else {
        return Err(Error::BadLength);
    };
    let mut records = Vec::new();
    for item in &items {
        let record = Record::from_value(item)?;
        // Raw: content_hash covers body bytes.
        // Chunked / CAS: content_hash covers logical payload; body is a Manifest.
        // Still require Manifest parseability (+ CAS hash self-bind) so skipping the
        // raw body-hash check does not skip Manifest structural integrity.
        if record.kind == crate::chunk_store::KIND_CAS {
            let manifest = crate::chunk_store::SealedCasManifest::decode(&record.body)?;
            if manifest.content_hash != record.content_hash {
                return Err(Error::Integrity);
            }
        } else if record.kind == KIND_CHUNKED {
            let _ = chunk::ChunkManifest::decode(&record.body)?;
        } else if object::content_hash(&record.body) != record.content_hash {
            return Err(Error::Integrity);
        }
        records.push(record);
    }
    Ok(records)
}

fn latest_in(records: &[Record], id: [u8; 16]) -> Option<&Record> {
    records.iter().rev().find(|r| r.id == id)
}

fn data_aad(partition: &str, class: Class, generation: u64) -> Vec<u8> {
    let mut out = b"prisma-data-v1".to_vec();
    out.extend_from_slice(partition.as_bytes());
    out.push(0);
    out.extend_from_slice(class.as_str().as_bytes());
    out.extend_from_slice(&generation.to_le_bytes());
    out
}

fn field<'a>(value: &'a Value, key: &str) -> Result<&'a Value> {
    let Value::Map(entries) = value else {
        return Err(Error::BadLength);
    };
    entries
        .iter()
        .find(|(k, _)| k == key)
        .map(|(_, v)| v)
        .ok_or(Error::NotFound)
}

fn text_field(value: &Value, key: &str) -> Result<String> {
    match field(value, key)? {
        Value::Text(s) => Ok(s.clone()),
        _ => Err(Error::BadLength),
    }
}

fn uint_field(value: &Value, key: &str) -> Result<u64> {
    match field(value, key)? {
        Value::Uint(n) => Ok(*n),
        _ => Err(Error::BadLength),
    }
}

fn bytes_field(value: &Value, key: &str) -> Result<Vec<u8>> {
    match field(value, key)? {
        Value::Bytes(b) => Ok(b.clone()),
        _ => Err(Error::BadLength),
    }
}

fn bytes_n<const N: usize>(bytes: &[u8]) -> Result<[u8; N]> {
    if bytes.len() != N {
        return Err(Error::BadLength);
    }
    let mut out = [0u8; N];
    out.copy_from_slice(bytes);
    Ok(out)
}

fn materialize_payload(record: &Record) -> Result<Vec<u8>> {
    if record.kind == KIND_CHUNKED {
        let manifest = ChunkManifest::decode(&record.body)?;
        let payload = manifest.assemble()?;
        if object::content_hash(&payload) != record.content_hash {
            return Err(Error::Integrity);
        }
        Ok(payload)
    } else if object::content_hash(&record.body) != record.content_hash {
        Err(Error::Integrity)
    } else {
        Ok(record.body.clone())
    }
}

fn unique_object_count(records: &[Record]) -> usize {
    let mut ids = Vec::new();
    for record in records {
        if !ids.iter().any(|id| id == &record.id) {
            ids.push(record.id);
        }
    }
    ids.len()
}

fn temp_path(path: &Path) -> PathBuf {
    let mut os = path.as_os_str().to_os_string();
    os.push(".tmp");
    PathBuf::from(os)
}

fn backup_path(path: &Path) -> PathBuf {
    let mut os = path.as_os_str().to_os_string();
    os.push(".bak");
    PathBuf::from(os)
}

fn auth_path(path: &Path) -> PathBuf {
    let mut os = path.as_os_str().to_os_string();
    os.push(".auth");
    PathBuf::from(os)
}

fn hwm_path(path: &Path) -> PathBuf {
    let mut os = path.as_os_str().to_os_string();
    os.push(".hwm");
    PathBuf::from(os)
}

fn container_file_mac(bytes: &[u8]) -> Result<[u8; 32]> {
    if bytes.len() < 32 {
        return Err(Error::Truncated);
    }
    let mut mac = [0u8; 32];
    mac.copy_from_slice(&bytes[bytes.len() - 32..]);
    Ok(mac)
}

struct AuthState {
    generation: u64,
    revocations: Vec<Revocation>,
    container_mac: [u8; 32],
    bound_generation: u64,
    version: u16,
}

fn optional_field<'a>(value: &'a Value, key: &str) -> Option<&'a Value> {
    let Value::Map(entries) = value else {
        return None;
    };
    entries.iter().find(|(k, _)| k == key).map(|(_, v)| v)
}

fn optional_uint(value: &Value, key: &str) -> Result<Option<u64>> {
    match optional_field(value, key) {
        None => Ok(None),
        Some(Value::Uint(n)) => Ok(Some(*n)),
        Some(_) => Err(Error::BadLength),
    }
}

fn optional_id(value: &Value, key: &str) -> Result<[u8; 16]> {
    match optional_field(value, key) {
        None => Ok([0u8; 16]),
        Some(Value::Bytes(bytes)) => bytes_n(bytes),
        Some(_) => Err(Error::BadLength),
    }
}

fn apply_revocations(grants: &mut [Grant], revocations: &[Revocation]) {
    for rev in revocations {
        if let Some(grant) = grants
            .iter_mut()
            .find(|grant| grant.subject == rev.subject && grant.partition == rev.partition)
        {
            if grant.rights & ADMIN == 0 {
                grant.rights &= !rev.rights;
            }
        }
    }
}

fn encode_auth_bytes(container: &Container, container_mac: &[u8; 32]) -> Result<Vec<u8>> {
    let revocations: Vec<crate::witness::Revocation> = container
        .revocations
        .iter()
        .map(|rev| crate::witness::Revocation {
            subject: rev.subject.clone(),
            partition: rev.partition.clone(),
            rights: rev.rights,
        })
        .collect();
    crate::witness::encode_pair(
        &container.master,
        &container.container_id,
        container.auth_generation,
        &revocations,
        Some(container_mac),
        container.generation,
    )
}

fn encode_hwm_bytes(container: &Container, container_mac: &[u8; 32]) -> Result<Vec<u8>> {
    let mark = crate::highwater::HighWater {
        container_id: container.container_id,
        generation: container.generation,
        auth_generation: container.auth_generation,
        container_mac: *container_mac,
    };
    mark.encode(&container.master)
}

fn recover_incomplete_commit(path: &Path, master: &[u8; 32], container_id: &[u8; 16]) -> Result<()> {
    let jp = journal_path(path);
    if !jp.exists() {
        return Ok(());
    }
    let bytes = fs::read(&jp).map_err(|e| Error::Io(e.to_string()))?;
    let journal = crate::commit_journal::CommitJournal::decode(&bytes, master, container_id)?;
    match journal.stage {
        crate::commit_journal::Stage::Committed => clear_journal(path)?,
        crate::commit_journal::Stage::Prepared => {
            // Nothing published yet — drop journal; prior generation remains.
            clear_journal(path)?;
        }
        crate::commit_journal::Stage::PrsmDone | crate::commit_journal::Stage::AuthDone => {
            // Complete missing sidecars from authenticated journal payloads.
            crate::durable::write_durable(&auth_path(path), &journal.auth_bytes, None)?;
            crate::durable::write_durable(&hwm_path(path), &journal.hwm_bytes, None)?;
            clear_journal(path)?;
        }
    }
    Ok(())
}

fn journal_path(path: &Path) -> PathBuf {
    let mut os = path.as_os_str().to_os_string();
    os.push(".txn");
    PathBuf::from(os)
}

fn write_journal(path: &Path, master: &[u8; 32], journal: &crate::commit_journal::CommitJournal) -> Result<()> {
    let bytes = journal.encode(master)?;
    crate::durable::write_durable(&journal_path(path), &bytes, None)
}

fn clear_journal(path: &Path) -> Result<()> {
    let p = journal_path(path);
    if p.exists() {
        fs::remove_file(&p).map_err(|e| Error::Io(e.to_string()))?;
        let _ = crate::durable::sync_parent_dir(&p);
    }
    Ok(())
}

fn read_auth(path: &Path, master: &[u8; 32], container_id: &[u8; 16]) -> Result<AuthState> {
    let bytes = fs::read(path).map_err(|_| Error::NotFound)?;
    let decoded = crate::witness::decode_full(&bytes, master, container_id)?;
    Ok(AuthState {
        generation: decoded.generation,
        revocations: decoded
            .revocations
            .into_iter()
            .map(|rev| Revocation {
                subject: rev.subject,
                partition: rev.partition,
                rights: rev.rights,
            })
            .collect(),
        container_mac: decoded.container_mac,
        bound_generation: decoded.bound_generation,
        version: decoded.version,
    })
}
