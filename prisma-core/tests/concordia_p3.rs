//! AETERNITAS P3 CONCORDIA — format compat, patch_cas auth, portable, vista surfaces.
use std::fs;
use std::sync::atomic::{AtomicU64, Ordering};

use prisma_core::cas_portable::PortablePackage;
use prisma_core::seal::{OpenPolicy, KDF_TEST_ONLY};
use prisma_core::wire_v2::candidate_b::{ExtensibleHeader, PartitionEntry};
use prisma_core::wire_v2::{reject_v2_as_v1, Architecture, MAGIC_V2};
use prisma_core::{Container, Error, TestSubject, READ};

static SEQ: AtomicU64 = AtomicU64::new(1);

fn password() -> &'static [u8] {
    b"concordia-p3"
}
fn owner() -> TestSubject {
    TestSubject::new("owner")
}
fn tag() -> u64 {
    let n = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .subsec_nanos() as u64;
    (SEQ.fetch_add(1, Ordering::Relaxed) << 32) | n
}
fn sample() -> (std::path::PathBuf, Container) {
    let dir = std::env::temp_dir().join(format!("prisma-con-{}-{}", std::process::id(), tag()));
    fs::create_dir_all(&dir).unwrap();
    let path = dir.join("box.prsm");
    let c = Container::create_kdf_policy(&path, password(), KDF_TEST_ONLY, OpenPolicy::TEST).unwrap();
    (path, c)
}
fn open(path: &std::path::Path) -> Result<Container, Error> {
    Container::open_policy(path, password(), OpenPolicy::TEST)
}

#[test]
fn c01_v1_reader_rejects_research_prv2() {
    let h = ExtensibleHeader {
        architecture: Architecture::ExtensiblePartitionTable,
        generation: 1,
        container_id: [7u8; 16],
        table_version: 1,
        partitions: vec![PartitionEntry {
            id: "public".into(),
            key_id: [0u8; 16],
            policy_flags: 0,
            sealed: b"x".to_vec(),
        }],
    };
    let v2 = h.encode().unwrap();
    assert_eq!(&v2[0..4], MAGIC_V2);
    assert!(reject_v2_as_v1(&v2).is_err());
    // Production open must not treat PRV2 as PRSM.
    let dir = std::env::temp_dir().join(format!("prisma-con-v2-{}-{}", std::process::id(), tag()));
    fs::create_dir_all(&dir).unwrap();
    let path = dir.join("research.prsm");
    fs::write(&path, &v2).unwrap();
    assert!(open(&path).is_err());
}

#[test]
fn c02_v1_old_file_opens_on_new_reader() {
    let (path, mut c) = sample();
    c.import_raw(&owner(), "public", "note.txt", b"legacy").unwrap();
    let opened = open(&path).unwrap();
    assert_eq!(
        opened.read_named(&owner(), "public", "note.txt").unwrap(),
        b"legacy"
    );
}

#[test]
fn c03_patch_cas_requires_write_and_keeps_integrity() {
    let (path, mut c) = sample();
    let cs = 4096usize;
    let mut payload = vec![2u8; cs * 2];
    let id = c
        .import_cas(&owner(), "private", "obj.bin", &payload, cs)
        .unwrap();
    c.grant(&owner(), "reader", "private", READ).unwrap();
    // reader cannot patch
    let mut opened = open(&path).unwrap();
    assert_eq!(
        opened
            .patch_cas(&TestSubject::new("reader"), "private", id, &payload, cs)
            .err(),
        Some(Error::Denied)
    );
    // owner patches last chunk
    for b in &mut payload[cs..] {
        *b = 9;
    }
    let plan = opened
        .patch_cas(&owner(), "private", id, &payload, cs)
        .unwrap();
    assert_eq!(plan.reused_chunks, 1);
    assert_eq!(plan.rewritten_chunks, 1);
    assert_eq!(opened.read(&owner(), "private", id).unwrap(), payload);
}

#[test]
fn c04_patch_cas_denied_after_revoke_on_reopen() {
    let (path, mut c) = sample();
    let cs = 4096usize;
    let payload = vec![3u8; cs];
    let id = c
        .import_cas(&owner(), "private", "r.bin", &payload, cs)
        .unwrap();
    c.grant(&owner(), "editor", "private", prisma_core::WRITE).unwrap();
    c.revoke(&owner(), "editor", "private", prisma_core::WRITE).unwrap();
    let mut opened = open(&path).unwrap();
    assert_eq!(
        opened
            .patch_cas(&TestSubject::new("editor"), "private", id, &payload, cs)
            .err(),
        Some(Error::Denied)
    );
}

#[test]
fn c05_portable_package_self_contained_and_missing_chunk() {
    let (path, mut c) = sample();
    let payload = vec![4u8; 5000];
    let id = c
        .import_cas(&owner(), "private", "pack.bin", &payload, 4096)
        .unwrap();
    let opened = open(&path).unwrap();
    let pkg = opened
        .export_cas_package(&owner(), "private", id)
        .unwrap();
    let bytes = pkg.encode().unwrap();
    // Transfer to independent directory representation (bytes only).
    let back = PortablePackage::decode(&bytes).unwrap();
    back.require_complete().unwrap();
    assert_eq!(back.partition, "private");
    let mut incomplete = back.clone();
    incomplete.chunks.clear();
    assert!(incomplete.validate().is_err());
}

#[test]
fn c06_portable_denies_unauthorized_export() {
    let (path, mut c) = sample();
    let id = c
        .import_cas(&owner(), "private", "secret.bin", &vec![1u8; 4096], 4096)
        .unwrap();
    let opened = open(&path).unwrap();
    assert_eq!(
        opened
            .export_cas_package(&TestSubject::new("guest"), "private", id)
            .err(),
        Some(Error::Denied)
    );
}

#[test]
fn c07_dedup_cross_domain_still_denied() {
    use prisma_core::cas_dedup::{DedupDomain, DedupPolicy};
    let policy = DedupPolicy::default_sovereign();
    let a = DedupDomain {
        container_id: [1u8; 16],
        partition: "private".into(),
    };
    let b = DedupDomain {
        container_id: [2u8; 16],
        partition: "private".into(),
    };
    assert_eq!(policy.may_reuse(&a, &b, &[0u8; 32]), Err(Error::Denied));
}

#[test]
fn c08_lifecycle_gc_isolation_only() {
    use prisma_core::cas_lifecycle::BlockRefCount;
    let mut rc = BlockRefCount::default();
    rc.add_ref([9u8; 32]);
    assert_eq!(rc.gc_isolated(false, &[]).err(), Some(Error::Denied));
}

#[test]
fn c09_vista_surfaces_only_granted_partitions() {
    let (path, mut c) = sample();
    c.import_raw(&owner(), "private", "hid.txt", b"secret").unwrap();
    c.import_raw(&owner(), "public", "pub.txt", b"open").unwrap();
    c.grant(&owner(), "guest", "public", READ).unwrap();
    let opened = open(&path).unwrap();
    let guest = TestSubject::new("guest");
    let parts = opened.partition_index(&guest).unwrap();
    assert!(parts.iter().any(|p| p.partition_id == "public"));
    assert!(!parts.iter().any(|p| p.partition_id == "private"));
    assert!(opened.object_index(&guest, "private").is_err());
}

#[test]
fn c10_anchor_maturity_unchanged() {
    use prisma_core::trusted_anchor::{AnchorKind, Maturity};
    assert_eq!(
        AnchorKind::HardwareBackedMonotonic.maturity(),
        Maturity::ModelOnly
    );
    assert_eq!(
        AnchorKind::LocalHighWater.maturity(),
        Maturity::Implemented
    );
}
