//! IMMORTALITAS P2B — incremental CAS + portable package via Container API.
use std::fs;
use std::sync::atomic::{AtomicU64, Ordering};

use prisma_core::cas_portable::PortablePackage;
use prisma_core::seal::{OpenPolicy, KDF_TEST_ONLY};
use prisma_core::{Container, TestSubject};

static SEQ: AtomicU64 = AtomicU64::new(1);

fn password() -> &'static [u8] {
    b"immortalitas-p2b"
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

#[test]
fn patch_cas_reuses_unchanged_chunks() {
    let dir = std::env::temp_dir().join(format!("prisma-imm-p2b-{}-{}", std::process::id(), tag()));
    fs::create_dir_all(&dir).unwrap();
    let path = dir.join("box.prsm");
    let mut c =
        Container::create_kdf_policy(&path, password(), KDF_TEST_ONLY, OpenPolicy::TEST).unwrap();
    let cs = 4096usize;
    let mut payload = vec![7u8; cs * 3];
    let id = c
        .import_cas(&owner(), "private", "big.bin", &payload, cs)
        .unwrap();
    for b in &mut payload[cs * 2..] {
        *b = 1;
    }
    let plan = c
        .patch_cas(&owner(), "private", id, &payload, cs)
        .unwrap();
    assert_eq!(plan.reused_chunks, 2);
    assert_eq!(plan.rewritten_chunks, 1);
    let opened = Container::open_policy(&path, password(), OpenPolicy::TEST).unwrap();
    assert_eq!(opened.read(&owner(), "private", id).unwrap(), payload);
}

#[test]
fn portable_package_round_trip_and_incomplete_reject() {
    let dir = std::env::temp_dir().join(format!("prisma-imm-pkg-{}-{}", std::process::id(), tag()));
    fs::create_dir_all(&dir).unwrap();
    let path = dir.join("box.prsm");
    let mut c =
        Container::create_kdf_policy(&path, password(), KDF_TEST_ONLY, OpenPolicy::TEST).unwrap();
    let payload = vec![5u8; 5000];
    let id = c
        .import_cas(&owner(), "private", "pack.bin", &payload, 4096)
        .unwrap();
    let opened = Container::open_policy(&path, password(), OpenPolicy::TEST).unwrap();
    let pkg = opened
        .export_cas_package(&owner(), "private", id)
        .unwrap();
    let bytes = pkg.encode().unwrap();
    let back = PortablePackage::decode(&bytes).unwrap();
    assert_eq!(back.chunks.len(), pkg.chunks.len());
    let mut bad = back.clone();
    bad.chunks.pop();
    assert!(bad.validate().is_err());
}
