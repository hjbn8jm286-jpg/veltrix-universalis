//! MAXIMA S3: PairSeal + LocalHighWater adversarial tests.
use std::fs;
use std::sync::atomic::{AtomicU64, Ordering};

use prisma_core::seal::{OpenPolicy, KDF_TEST_ONLY};
use prisma_core::{Container, Error, TestSubject, READ};

static SEQ: AtomicU64 = AtomicU64::new(1);

fn password() -> &'static [u8] {
    b"maxima-pair-seal"
}

fn owner() -> TestSubject {
    TestSubject::new("owner")
}

fn rand_tag() -> u64 {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .subsec_nanos() as u64;
    (SEQ.fetch_add(1, Ordering::Relaxed) << 32) | nanos
}

fn sample() -> (std::path::PathBuf, Container) {
    let dir = std::env::temp_dir().join(format!(
        "prisma-maxima-pair-{}-{}",
        std::process::id(),
        rand_tag()
    ));
    fs::create_dir_all(&dir).unwrap();
    let path = dir.join("box.prsm");
    let container =
        Container::create_kdf_policy(&path, password(), KDF_TEST_ONLY, OpenPolicy::TEST).unwrap();
    (path, container)
}

#[test]
fn asymmetric_auth_rollback_is_rejected() {
    let (path, mut container) = sample();
    container
        .import_raw(&owner(), "public", "a.txt", b"one")
        .unwrap();
    let auth_v1 = fs::read(format!("{}.auth", path.display())).unwrap();
    container
        .import_raw(&owner(), "public", "b.txt", b"two")
        .unwrap();
    // Keep new container, restore old auth → PairSeal I-ASYM.
    fs::write(format!("{}.auth", path.display()), &auth_v1).unwrap();
    assert_eq!(
        Container::open_policy(&path, password(), OpenPolicy::TEST).err(),
        Some(Error::Integrity)
    );
}

#[test]
fn asymmetric_container_rollback_with_newer_auth_is_auth_forward() {
    // Custodia recovery shape: older .bak body + current auth (revocations retained).
    // PairSeal allows AuthForward; HighWater still blocks if retained.
    let (path, mut container) = sample();
    container
        .import_raw(&owner(), "public", "a.txt", b"one")
        .unwrap();
    let container_v1 = fs::read(&path).unwrap();
    fs::remove_file(format!("{}.hwm", path.display())).unwrap();
    container
        .import_raw(&owner(), "public", "b.txt", b"two")
        .unwrap();
    let auth_v2 = fs::read(format!("{}.auth", path.display())).unwrap();
    fs::remove_file(format!("{}.hwm", path.display())).unwrap();
    fs::write(&path, &container_v1).unwrap();
    fs::write(format!("{}.auth", path.display()), &auth_v2).unwrap();
    let opened = Container::open_policy(&path, password(), OpenPolicy::TEST).unwrap();
    assert_eq!(
        opened.read_named(&owner(), "public", "a.txt").unwrap(),
        b"one"
    );
}

#[test]
fn paired_rollback_denied_with_retained_hwm() {
    let (path, mut container) = sample();
    container
        .import_raw(&owner(), "public", "a.txt", b"one")
        .unwrap();
    let c1 = fs::read(&path).unwrap();
    let a1 = fs::read(format!("{}.auth", path.display())).unwrap();
    container
        .import_raw(&owner(), "public", "b.txt", b"two")
        .unwrap();
    let h_advanced = fs::read(format!("{}.hwm", path.display())).unwrap();
    fs::write(&path, &c1).unwrap();
    fs::write(format!("{}.auth", path.display()), &a1).unwrap();
    fs::write(format!("{}.hwm", path.display()), &h_advanced).unwrap();
    assert_eq!(
        Container::open_policy(&path, password(), OpenPolicy::TEST).err(),
        Some(Error::Denied)
    );
}

#[test]
fn paired_rollback_without_hwm_still_opens_document_limit() {
    let (path, mut container) = sample();
    container
        .import_raw(&owner(), "public", "a.txt", b"one")
        .unwrap();
    let c1 = fs::read(&path).unwrap();
    let a1 = fs::read(format!("{}.auth", path.display())).unwrap();
    container
        .import_raw(&owner(), "public", "b.txt", b"two")
        .unwrap();
    fs::write(&path, &c1).unwrap();
    fs::write(format!("{}.auth", path.display()), &a1).unwrap();
    fs::remove_file(format!("{}.hwm", path.display())).unwrap();
    // I-DUAL-LIMIT: PairSeal alone cannot stop consistent old pair.
    let opened = Container::open_policy(&path, password(), OpenPolicy::TEST).unwrap();
    assert_eq!(
        opened
            .read_named(&owner(), "public", "a.txt")
            .unwrap(),
        b"one"
    );
}

#[test]
fn grant_still_works_under_pair_seal() {
    let (path, mut container) = sample();
    container.grant(&owner(), "reader", "public", READ).unwrap();
    let id = container
        .import_raw(&owner(), "public", "note.txt", b"body")
        .unwrap();
    let opened = Container::open_policy(&path, password(), OpenPolicy::TEST).unwrap();
    assert_eq!(
        opened.read(&TestSubject::new("reader"), "public", id).unwrap(),
        b"body"
    );
}
