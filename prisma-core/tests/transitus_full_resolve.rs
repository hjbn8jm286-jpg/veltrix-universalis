//! Full-resolve: external witness vs triad rollback + research Wire default.
use std::fs;
use std::sync::atomic::{AtomicU64, Ordering};

use prisma_core::seal::{OpenPolicy, KDF_TEST_ONLY};
use prisma_core::wire_v2::{Architecture, SELECTED_RESEARCH_DEFAULT};
use prisma_core::{Container, Error, TestSubject};

static SEQ: AtomicU64 = AtomicU64::new(1);

fn password() -> &'static [u8] {
    b"transitus-full-resolve"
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
fn research_default_is_extensible_b() {
    assert_eq!(
        SELECTED_RESEARCH_DEFAULT,
        Architecture::ExtensiblePartitionTable
    );
}

#[test]
fn save_clears_commit_journal() {
    let dir = std::env::temp_dir().join(format!("prisma-frj-{}-{}", std::process::id(), tag()));
    fs::create_dir_all(&dir).unwrap();
    let path = dir.join("box.prsm");
    let mut c =
        Container::create_kdf_policy(&path, password(), KDF_TEST_ONLY, OpenPolicy::TEST).unwrap();
    c.import_raw(&owner(), "public", "a.txt", b"v1").unwrap();
    assert!(!fs::metadata(format!("{}.txn", path.display())).is_ok());
    assert!(Container::open_policy(&path, password(), OpenPolicy::TEST).is_ok());
}

#[test]
fn external_witness_blocks_consistent_triad_rollback() {
    let dir = std::env::temp_dir().join(format!("prisma-fr-{}-{}", std::process::id(), tag()));
    let wit_dir = std::env::temp_dir().join(format!("prisma-wit-{}-{}", std::process::id(), tag()));
    fs::create_dir_all(&dir).unwrap();
    fs::create_dir_all(&wit_dir).unwrap();
    let path = dir.join("box.prsm");
    let witness = wit_dir.join("box.witness");
    let mut c =
        Container::create_kdf_policy(&path, password(), KDF_TEST_ONLY, OpenPolicy::TEST).unwrap();
    c.enable_external_witness(&witness).unwrap();
    c.import_raw(&owner(), "public", "a.txt", b"v1").unwrap();
    let p1 = fs::read(&path).unwrap();
    let a1 = fs::read(format!("{}.auth", path.display())).unwrap();
    let h1 = fs::read(format!("{}.hwm", path.display())).unwrap();
    c.import_raw(&owner(), "public", "b.txt", b"v2").unwrap();
    assert!(witness.exists());
    // Attacker rolls back triad; independent witness remains advanced.
    fs::write(&path, &p1).unwrap();
    fs::write(format!("{}.auth", path.display()), &a1).unwrap();
    fs::write(format!("{}.hwm", path.display()), &h1).unwrap();
    assert_eq!(
        Container::open_policy(&path, password(), OpenPolicy::TEST).err(),
        Some(Error::Denied)
    );
}
