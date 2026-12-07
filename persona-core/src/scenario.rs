//! Four entities, one runtime. The file entity follows rules. It does not run a model.

use alloc::vec::Vec;

use prisma_core::portable::{self, Input};
use prisma_core::seal::{OpenPolicy, KDF_TEST_ONLY};

use crate::address::{Directory, Name};
use crate::entity::{allows, revoke_matching, Entity, Grant, Kind, Life, PersonaError, CAP_DESCRIBE, CAP_DISCOVER, CAP_EXECUTE, CAP_GRANT};
use crate::protocol::{Message, Op};
use crate::runtime::Runtime;
use crate::vid::{proof_message, VidId, VidKey, VidService};

pub const PUBLIC_BODY: &[u8] = b"task-body";
pub const PRIVATE_BODY: &[u8] = b"hidden-secret";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LoopReport {
    pub engineering: [u8; 16],
    pub file_entity: [u8; 16],
    pub service: [u8; 16],
    pub contract: [u8; 16],
    pub evidence: Vec<u8>,
    pub revoked: bool,
    pub slept: bool,
}

pub struct SavedLoop {
    pub report: LoopReport,
    pub revoked_generation: u64,
}

pub fn run_loop(pid: u32, fill: &mut dyn FnMut(&mut [u8]) -> prisma_core::Result<()>) -> Result<SavedLoop, PersonaError> {
    let mut vid = VidService::default();
    let engineering_key = key_from(fill, 1)?;
    let file_key = key_from(fill, 2)?;
    let service_key = key_from(fill, 3)?;
    let contract_key = key_from(fill, 4)?;
    let engineering_id = vid.register(&engineering_key.public_key()).map_err(same)?;
    let file_vid = vid.register(&file_key.public_key()).map_err(same)?;
    let service_vid = vid.register(&service_key.public_key()).map_err(same)?;
    let contract_vid = vid.register(&contract_key.public_key()).map_err(same)?;

    let mut nonce = [0u8; 16];
    fill(&mut nonce).map_err(|_| PersonaError::Integrity)?;
    vid.issue_challenge(nonce);
    let proof = engineering_key.sign(&proof_message(engineering_id, &nonce, pid, vid.epoch(), vid.epoch()));
    let session = vid.prove(engineering_id, &proof, &nonce, pid, vid.epoch()).map_err(same)?;
    vid.session_ok(session, pid).map_err(same)?;
    if vid.prove(engineering_id, &proof, &nonce, pid, vid.epoch()).is_ok() {
        return Err(PersonaError::Replay);
    }

    let mut runtime = Runtime::new(16);
    let engineering = entity(1, Kind::Engineering, engineering_id, CAP_EXECUTE | CAP_DESCRIBE | CAP_DISCOVER | CAP_GRANT);
    let file_entity = entity(2, Kind::PrismaFile, file_vid, CAP_EXECUTE | CAP_DESCRIBE);
    let service = entity(3, Kind::Service, service_vid, CAP_EXECUTE);
    let contract = entity(4, Kind::Contract, contract_vid, CAP_EXECUTE | CAP_GRANT);
    let ids = [engineering.id, file_entity.id, service.id, contract.id];
    runtime.add(engineering);
    runtime.add(file_entity);
    runtime.add(service);
    runtime.add(contract);
    for id in ids {
        runtime.wake(&id)?;
    }

    let mut directory = Directory::default();
    directory.insert(Name { entity: ids[0], label: alloc::string::String::from("engineering"), endpoint: 1, generation: 1, private_listing: false }).map_err(same)?;
    directory.insert(Name { entity: ids[1], label: alloc::string::String::from("file"), endpoint: 2, generation: 1, private_listing: true }).map_err(same)?;
    directory.insert(Name { entity: ids[2], label: alloc::string::String::from("service"), endpoint: 3, generation: 1, private_listing: false }).map_err(same)?;
    directory.insert(Name { entity: ids[3], label: alloc::string::String::from("contract"), endpoint: 4, generation: 1, private_listing: false }).map_err(same)?;
    if directory.resolve(&ids[1], false).is_ok() {
        return Err(PersonaError::Denied);
    }
    directory.resolve(&ids[1], true).map_err(same)?;

    let package = portable::create(
        b"persona-file",
        &[
            Input { partition: "public", name: "task.txt", bytes: PUBLIC_BODY },
            Input { partition: "private", name: "secret.txt", bytes: PRIVATE_BODY },
            Input { partition: "restricted", name: "team.txt", bytes: b"team" },
        ],
        KDF_TEST_ONLY,
        OpenPolicy::TEST,
        fill,
    )
    .map_err(|_| PersonaError::Integrity)?;

    runtime.deliver(&Message::new(msg(10), ids[0], ids[3], Op::Request, alloc::vec![1], runtime.epoch, runtime.epoch))?;
    runtime.deliver(&Message::new(msg(11), ids[3], ids[0], Op::Accept, alloc::vec![1], runtime.epoch, runtime.epoch))?;
    runtime.grants.push(Grant {
        subject: ids[1],
        target: ids[1],
        partition: 1,
        action: Op::Execute as u8,
        generation: runtime.epoch,
        not_after: runtime.epoch,
        revoked: false,
    });

    if allows(&runtime.grants, &ids[1], &ids[1], 2, Op::Execute as u8, runtime.epoch) {
        return Err(PersonaError::Denied);
    }
    let public = portable::read_named(&package.container, b"persona-file", "owner", "public", "task.txt", OpenPolicy::TEST, &package.auth)
        .map_err(|_| PersonaError::Integrity)?;
    if public.as_slice() != PUBLIC_BODY {
        return Err(PersonaError::Integrity);
    }
    if portable::read_named(&package.container, b"persona-file", "outsider", "private", "secret.txt", OpenPolicy::TEST, &package.auth).is_ok() {
        return Err(PersonaError::Denied);
    }
    let checked = runtime.deliver(&Message::new(msg(12), ids[2], ids[2], Op::Execute, public, runtime.epoch, runtime.epoch))?;
    if checked.body.as_slice() != PUBLIC_BODY {
        return Err(PersonaError::Integrity);
    }
    let verified = runtime.deliver(&Message::new(msg(13), ids[0], ids[0], Op::Verify, checked.body.clone(), runtime.epoch, runtime.epoch))?;
    if verified.body.as_slice() != PUBLIC_BODY {
        return Err(PersonaError::Integrity);
    }
    if revoke_matching(&mut runtime.grants, &ids[1], &ids[1], Op::Execute as u8) != 1 {
        return Err(PersonaError::Integrity);
    }
    runtime.epoch = runtime.epoch.saturating_add(1);
    if allows(&runtime.grants, &ids[1], &ids[1], 1, Op::Execute as u8, runtime.epoch) {
        return Err(PersonaError::Revoked);
    }
    runtime.deliver(&Message::new(msg(14), ids[0], ids[3], Op::Revoke, alloc::vec![1], runtime.epoch, runtime.epoch))?;
    runtime.sleep_all();
    if runtime.entities.iter().any(|entity| entity.life == Life::Awake || entity.life == Life::Executing) {
        return Err(PersonaError::BadState);
    }
    let _ = (file_key, service_key, contract_key);
    Ok(SavedLoop {
        report: LoopReport {
            engineering: ids[0],
            file_entity: ids[1],
            service: ids[2],
            contract: ids[3],
            evidence: verified.body,
            revoked: true,
            slept: true,
        },
        revoked_generation: runtime.epoch,
    })
}

pub fn resume_denies_revoked_grant(saved: &SavedLoop) -> Result<(), PersonaError> {
    if !saved.report.revoked || saved.report.evidence.as_slice() != PUBLIC_BODY {
        return Err(PersonaError::Integrity);
    }
    let grants = [Grant {
        subject: saved.report.file_entity,
        target: saved.report.file_entity,
        partition: 1,
        action: Op::Execute as u8,
        generation: 1,
        not_after: 1,
        revoked: true,
    }];
    if allows(&grants, &saved.report.file_entity, &saved.report.file_entity, 1, Op::Execute as u8, saved.revoked_generation) {
        return Err(PersonaError::Revoked);
    }
    Ok(())
}

fn entity(tag: u8, kind: Kind, vid: VidId, capabilities: u32) -> Entity {
    let mut id = [0u8; 16];
    id[0] = tag;
    Entity {
        id,
        kind,
        identity: vid.0,
        life: Life::Dormant,
        authority_generation: 1,
        capabilities,
        private_listing: kind == Kind::PrismaFile,
        endpoint: u32::from(tag),
    }
}

fn key_from(fill: &mut dyn FnMut(&mut [u8]) -> prisma_core::Result<()>, tag: u8) -> Result<VidKey, PersonaError> {
    let mut seed = [0u8; 32];
    fill(&mut seed).map_err(|_| PersonaError::Integrity)?;
    seed[0] ^= tag;
    Ok(VidKey::from_seed(seed))
}

fn msg(tag: u8) -> [u8; 16] {
    let mut id = [0u8; 16];
    id[15] = tag;
    id
}

fn same(error: PersonaError) -> PersonaError {
    error
}
