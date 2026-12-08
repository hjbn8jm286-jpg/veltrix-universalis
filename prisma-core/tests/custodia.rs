use std::fs;
use std::sync::atomic::{AtomicU64, Ordering};

use prisma_core::seal::{OpenPolicy, KDF_TEST_ONLY};
use prisma_core::{Container, Error, TestSubject, READ};

static SEQ: AtomicU64 = AtomicU64::new(1);

fn password() -> &'static [u8] {
    b"custodia-password"
}

fn owner() -> TestSubject {
    TestSubject::new("owner")
}

fn sample() -> (std::path::PathBuf, Container) {
    let dir = std::env::temp_dir().join(format!(
        "prisma-custodia-{}-{}",
        std::process::id(),
        rand_tag()
    ));
    fs::create_dir_all(&dir).unwrap();
    let path = dir.join("box.prsm");
    let container = Container::create_kdf_policy(&path, password(), KDF_TEST_ONLY, OpenPolicy::TEST).unwrap();
    (path, container)
}

fn rand_tag() -> u64 {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .subsec_nanos() as u64;
    (SEQ.fetch_add(1, Ordering::Relaxed) << 32) | nanos
}

#[test]
fn default_create_refuses_test_only_kdf() {
    let dir = std::env::temp_dir().join(format!("prisma-custodia-kdf-{}-{}", std::process::id(), rand_tag()));
    fs::create_dir_all(&dir).unwrap();
    match Container::create_kdf(&dir.join("no.prsm"), password(), KDF_TEST_ONLY) {
        Err(Error::Unsupported(_)) => {}
        Ok(_) => panic!("test kdf was created"),
        Err(other) => panic!("unexpected {other}"),
    }
}

#[test]
fn tampered_generation_is_not_written_over() {
    let (path, mut container) = sample();
    let id = container.import_raw(&owner(), "public", "a.txt", b"kept").unwrap();
    let mut forged = fs::read(&path).unwrap();
    forged[40] ^= 0x01;
    fs::write(&path, &forged).unwrap();
    assert!(Container::open_policy(&path, password(), OpenPolicy::TEST).is_err());
    assert_eq!(
        container.import_raw(&owner(), "public", "b.txt", b"new"),
        Err(Error::Integrity)
    );
    assert_eq!(fs::read(&path).unwrap(), forged);
    let _ = id;
}

#[test]
fn backup_restore_keeps_a_revocation() {
    let (path, mut container) = sample();
    container.grant(&owner(), "reader", "public", READ).unwrap();
    let id = container.import_raw(&owner(), "public", "note.txt", b"body").unwrap();
    container.revoke(&owner(), "reader", "public", READ).unwrap();
    let backup = fs::read(format!("{}.bak", path.display())).unwrap();
    fs::write(&path, &backup).unwrap();
    let opened = Container::open_policy(&path, password(), OpenPolicy::TEST).unwrap();
    assert_eq!(
        opened.read(&TestSubject::new("reader"), "public", id),
        Err(Error::Denied)
    );
    assert_eq!(opened.read(&owner(), "public", id).unwrap(), b"body");
    let mut reopened = Container::open_policy(&path, password(), OpenPolicy::TEST).unwrap();
    reopened.save().unwrap();
    let saved = Container::open_policy(&path, password(), OpenPolicy::TEST).unwrap();
    assert_eq!(
        saved.read(&TestSubject::new("reader"), "public", id),
        Err(Error::Denied)
    );
    assert_eq!(saved.read_named(&TestSubject::new("reader"), "public", "note.txt"), Err(Error::Denied));
    let backup = fs::read(format!("{}.bak", path.display())).unwrap();
    let auth = fs::read(format!("{}.auth", path.display())).unwrap();
    assert_eq!(
        prisma_core::portable::read_named(&backup, password(), "reader", "public", "note.txt", OpenPolicy::TEST, &auth),
        Err(Error::Denied)
    );
    assert_eq!(
        prisma_core::portable::read_named(&backup, password(), "owner", "public", "note.txt", OpenPolicy::TEST, b""),
        Err(Error::Denied)
    );
    assert_eq!(
        prisma_core::portable::read_named(&backup, password(), "owner", "public", "note.txt", OpenPolicy::TEST, &auth).unwrap(),
        b"body"
    );
    fs::remove_file(format!("{}.auth", path.display())).unwrap();
    assert_eq!(container.save(), Err(Error::Denied));
    let (path, mut stale) = sample();
    stale.grant(&owner(), "reader", "public", READ).unwrap();
    let _ = stale.import_raw(&owner(), "public", "note.txt", b"body").unwrap();
    let mut current = Container::open_policy(&path, password(), OpenPolicy::TEST).unwrap();
    current.revoke(&owner(), "reader", "public", READ).unwrap();
    fs::remove_file(&path).unwrap();
    assert_eq!(stale.save(), Err(Error::Denied));
}

#[test]
fn missing_auth_state_denies_current_access() {
    let (path, mut container) = sample();
    let id = container.import_raw(&owner(), "public", "a.txt", b"body").unwrap();
    fs::remove_file(format!("{}.auth", path.display())).unwrap();
    let opened = Container::open_policy(&path, password(), OpenPolicy::TEST).unwrap();
    assert_eq!(opened.read(&owner(), "public", id), Err(Error::Denied));
}

#[test]
fn proof_is_bound_to_the_open_container() {
    let (path, mut container) = sample();
    let id = container.import_raw(&owner(), "public", "a.txt", b"body").unwrap();
    let key = prisma_core::VidKey::generate().unwrap();
    let mut registry = prisma_core::VidRegistry::default();
    let key_id = registry.enroll(&key.public_key(), "owner").unwrap();
    let challenge = [3u8; 16];
    let signature = key
        .sign(
            &container.container_id(),
            &challenge,
            container.auth_generation(),
            "public",
            "read",
            "owner",
            container.auth_generation(),
        )
        .unwrap();
    assert_eq!(
        container
            .read_vid(&registry, &key_id, &signature, &challenge, "public", id, container.auth_generation())
            .unwrap(),
        b"body"
    );
    let elsewhere = [0u8; 16];
    let foreign = key
        .sign(&elsewhere, &challenge, 1, "public", "read", "owner", 1)
        .unwrap();
    assert!(container
        .read_vid(&registry, &key_id, &foreign, &challenge, "public", id, container.auth_generation())
        .is_err());
    let _ = path;
}

#[test]
fn new_containers_use_a_separate_signing_wrap() {
    let (path, _) = sample();
    let bytes = fs::read(&path).unwrap();
    assert!(bytes.windows(10).any(|window| window == b"purpose-v1"));
}
