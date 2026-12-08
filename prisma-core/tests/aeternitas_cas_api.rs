//! AETERNITAS Ch.10 — External CAS wired through Container API.
use std::fs;
use std::sync::atomic::{AtomicU64, Ordering};

use prisma_core::chunk::DEFAULT_CHUNK_SIZE;
use prisma_core::seal::{OpenPolicy, KDF_TEST_ONLY};
use prisma_core::{Container, Error, TestSubject, READ};

static SEQ: AtomicU64 = AtomicU64::new(1);

fn password() -> &'static [u8] {
    b"aeternitas-cas-api"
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
fn container_import_cas_round_trip_and_range() {
    let dir = std::env::temp_dir().join(format!("prisma-aet-cas-{}-{}", std::process::id(), tag()));
    fs::create_dir_all(&dir).unwrap();
    let path = dir.join("box.prsm");
    let mut c =
        Container::create_kdf_policy(&path, password(), KDF_TEST_ONLY, OpenPolicy::TEST).unwrap();
    let payload = vec![0x5Au8; DEFAULT_CHUNK_SIZE + 1234];
    let id = c
        .import_cas(&owner(), "private", "big.bin", &payload, DEFAULT_CHUNK_SIZE)
        .unwrap();
    let opened = Container::open_policy(&path, password(), OpenPolicy::TEST).unwrap();
    assert_eq!(opened.read(&owner(), "private", id).unwrap(), payload);
    let mid = opened
        .read_cas_range(&owner(), "private", id, 100, 50)
        .unwrap();
    assert_eq!(mid, &payload[100..150]);
}

#[test]
fn cas_denies_reader_without_grant() {
    let dir = std::env::temp_dir().join(format!("prisma-aet-cas2-{}-{}", std::process::id(), tag()));
    fs::create_dir_all(&dir).unwrap();
    let path = dir.join("box.prsm");
    let mut c =
        Container::create_kdf_policy(&path, password(), KDF_TEST_ONLY, OpenPolicy::TEST).unwrap();
    let payload = vec![1u8; 8 * 1024];
    let id = c
        .import_cas(&owner(), "private", "secret.bin", &payload, 4 * 1024)
        .unwrap();
    let opened = Container::open_policy(&path, password(), OpenPolicy::TEST).unwrap();
    assert_eq!(
        opened
            .read(&TestSubject::new("guest"), "private", id)
            .err(),
        Some(Error::Denied)
    );
    let _ = READ;
}

#[test]
fn cas_tampered_block_fails() {
    let dir = std::env::temp_dir().join(format!("prisma-aet-cas3-{}-{}", std::process::id(), tag()));
    fs::create_dir_all(&dir).unwrap();
    let path = dir.join("box.prsm");
    let mut c =
        Container::create_kdf_policy(&path, password(), KDF_TEST_ONLY, OpenPolicy::TEST).unwrap();
    let payload = vec![9u8; 12 * 1024];
    let id = c
        .import_cas(&owner(), "private", "t.bin", &payload, 4 * 1024)
        .unwrap();
    let cas_root = format!("{}.cas", path.display());
    let mut flipped = false;
    for ent in fs::read_dir(&cas_root).unwrap() {
        let p = ent.unwrap().path();
        let mut b = fs::read(&p).unwrap();
        if b.len() > 40 {
            b[40] ^= 0xff;
            fs::write(&p, b).unwrap();
            flipped = true;
            break;
        }
    }
    assert!(flipped);
    let opened = Container::open_policy(&path, password(), OpenPolicy::TEST).unwrap();
    assert_eq!(opened.read(&owner(), "private", id).err(), Some(Error::Integrity));
}

#[test]
fn cas_32mib_logical_object_bounded_chunks() {
    let dir = std::env::temp_dir().join(format!("prisma-aet-32m-{}-{}", std::process::id(), tag()));
    fs::create_dir_all(&dir).unwrap();
    let path = dir.join("box.prsm");
    let mut c =
        Container::create_kdf_policy(&path, password(), KDF_TEST_ONLY, OpenPolicy::TEST).unwrap();
    // Deterministic pattern; 32 MiB within safe temp budget for this host suite.
    let size = 32 * 1024 * 1024;
    let mut payload = vec![0u8; size];
    for (i, b) in payload.iter_mut().enumerate() {
        *b = (i % 251) as u8;
    }
    let id = c
        .import_cas(&owner(), "private", "large32.bin", &payload, DEFAULT_CHUNK_SIZE)
        .unwrap();
    let opened = Container::open_policy(&path, password(), OpenPolicy::TEST).unwrap();
    let head = opened.read_cas_range(&owner(), "private", id, 0, 16).unwrap();
    assert_eq!(head, &payload[..16]);
    let tail = opened
        .read_cas_range(&owner(), "private", id, (size - 16) as u64, 16)
        .unwrap();
    assert_eq!(tail, &payload[size - 16..]);
}
