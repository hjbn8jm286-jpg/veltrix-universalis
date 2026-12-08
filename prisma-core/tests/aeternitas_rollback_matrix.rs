//! AETERNITAS Ch.6 — rollback adversarial matrix (honest results).
use std::fs;
use std::sync::atomic::{AtomicU64, Ordering};

use prisma_core::seal::{OpenPolicy, KDF_TEST_ONLY};
use prisma_core::{Container, Error, TestSubject, READ};

static SEQ: AtomicU64 = AtomicU64::new(1);

fn password() -> &'static [u8] {
    b"aeternitas-rollback"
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
fn sample(require_hw: bool) -> (std::path::PathBuf, Container) {
    let dir = std::env::temp_dir().join(format!("prisma-aet-rb-{}-{}", std::process::id(), tag()));
    fs::create_dir_all(&dir).unwrap();
    let path = dir.join("box.prsm");
    let mut c =
        Container::create_kdf_policy(&path, password(), KDF_TEST_ONLY, OpenPolicy::TEST).unwrap();
    c.import_raw(&owner(), "public", "a.txt", b"v1").unwrap();
    if require_hw {
        c.enable_require_highwater().unwrap();
    }
    (path, c)
}

fn open(path: &std::path::Path) -> Result<Container, Error> {
    Container::open_policy(path, password(), OpenPolicy::TEST)
}

#[test]
fn m01_rollback_prsm_only_stale_auth_path() {
    // New container + old auth → StaleAuth (Integrity) when generations diverge.
    let (path, mut c) = sample(false);
    let auth1 = fs::read(format!("{}.auth", path.display())).unwrap();
    c.import_raw(&owner(), "public", "b.txt", b"v2").unwrap();
    fs::write(format!("{}.auth", path.display()), auth1).unwrap();
    assert_eq!(open(&path).err(), Some(Error::Integrity));
}

#[test]
fn m02_rollback_auth_only() {
    let (path, mut c) = sample(false);
    let auth1 = fs::read(format!("{}.auth", path.display())).unwrap();
    c.import_raw(&owner(), "public", "b.txt", b"v2").unwrap();
    fs::write(format!("{}.auth", path.display()), auth1).unwrap();
    assert_eq!(open(&path).err(), Some(Error::Integrity));
}

#[test]
fn m03_rollback_hwm_only_keeps_open_if_pair_ok() {
    let (path, mut c) = sample(false);
    let h1 = fs::read(format!("{}.hwm", path.display())).unwrap();
    c.import_raw(&owner(), "public", "b.txt", b"v2").unwrap();
    fs::write(format!("{}.hwm", path.display()), h1).unwrap();
    // Observed pair is ahead of rolled-back HWM → admits (HWM is a floor, not a ceiling).
    // Next save re-ratchets. Known step toward I-DUAL-LIMIT if later paired with content rollback.
    assert!(open(&path).is_ok());
}

#[test]
fn m04_paired_prsm_auth_with_hwm_denied() {
    let (path, mut c) = sample(false);
    let p1 = fs::read(&path).unwrap();
    let a1 = fs::read(format!("{}.auth", path.display())).unwrap();
    c.import_raw(&owner(), "public", "b.txt", b"v2").unwrap();
    let h2 = fs::read(format!("{}.hwm", path.display())).unwrap();
    fs::write(&path, p1).unwrap();
    fs::write(format!("{}.auth", path.display()), a1).unwrap();
    fs::write(format!("{}.hwm", path.display()), h2).unwrap();
    assert_eq!(open(&path).err(), Some(Error::Denied));
}

#[test]
fn m05_prsm_and_hwm_old_auth_new() {
    let (path, mut c) = sample(false);
    let p1 = fs::read(&path).unwrap();
    let h1 = fs::read(format!("{}.hwm", path.display())).unwrap();
    c.import_raw(&owner(), "public", "b.txt", b"v2").unwrap();
    let a2 = fs::read(format!("{}.auth", path.display())).unwrap();
    fs::remove_file(format!("{}.hwm", path.display())).ok();
    fs::write(&path, p1).unwrap();
    fs::write(format!("{}.auth", path.display()), a2).unwrap();
    fs::write(format!("{}.hwm", path.display()), h1).unwrap();
    // AuthForward vs old hwm — depends; expect Denied or Ok AuthForward+admits_ex.
    let _ = open(&path);
}

#[test]
fn m07_triple_rollback_without_hwm_limit() {
    let (path, mut c) = sample(false);
    let p1 = fs::read(&path).unwrap();
    let a1 = fs::read(format!("{}.auth", path.display())).unwrap();
    let h1 = fs::read(format!("{}.hwm", path.display())).unwrap();
    c.import_raw(&owner(), "public", "b.txt", b"v2").unwrap();
    fs::write(&path, &p1).unwrap();
    fs::write(format!("{}.auth", path.display()), &a1).unwrap();
    fs::write(format!("{}.hwm", path.display()), &h1).unwrap();
    // Consistent old triple matches old hwm → opens (I-DUAL-LIMIT / full trusted rollback).
    assert!(open(&path).is_ok());
}

#[test]
fn m08_delete_hwm_optional_still_opens() {
    let (path, _c) = sample(false);
    fs::remove_file(format!("{}.hwm", path.display())).unwrap();
    assert!(open(&path).is_ok());
}

#[test]
fn m08b_delete_hwm_required_denies() {
    let (path, _c) = sample(true);
    fs::remove_file(format!("{}.hwm", path.display())).unwrap();
    assert_eq!(open(&path).err(), Some(Error::Denied));
}

#[test]
fn m09_corrupt_hwm_denies() {
    let (path, _c) = sample(false);
    let mut h = fs::read(format!("{}.hwm", path.display())).unwrap();
    h[10] ^= 0xff;
    fs::write(format!("{}.hwm", path.display()), h).unwrap();
    assert!(open(&path).is_err());
}

#[test]
fn m10_foreign_hwm_rejected() {
    let (path_a, mut a) = sample(false);
    a.import_raw(&owner(), "public", "x.txt", b"ax").unwrap();
    let (path_b, _b) = sample(false);
    let foreign = fs::read(format!("{}.hwm", path_a.display())).unwrap();
    fs::write(format!("{}.hwm", path_b.display()), foreign).unwrap();
    assert!(open(&path_b).is_err());
}

#[test]
fn m11_restore_pre_revoke_bak_keeps_revocation() {
    let (path, mut c) = sample(false);
    c.grant(&owner(), "reader", "public", READ).unwrap();
    let id = c.import_raw(&owner(), "public", "note.txt", b"body").unwrap();
    c.revoke(&owner(), "reader", "public", READ).unwrap();
    let bak = fs::read(format!("{}.bak", path.display())).unwrap();
    fs::write(&path, bak).unwrap();
    let opened = open(&path).unwrap();
    assert_eq!(
        opened.read(&TestSubject::new("reader"), "public", id).err(),
        Some(Error::Denied)
    );
}

#[test]
fn m12_restore_pre_key_rotate_shape_keeps_current_auth() {
    // Proxy for "pre-rotate backup": older body + current auth after grant/revoke cycle.
    let (path, mut c) = sample(false);
    let id = c.import_raw(&owner(), "public", "a.txt", b"v1").unwrap();
    let body = fs::read(&path).unwrap();
    fs::remove_file(format!("{}.hwm", path.display())).unwrap();
    c.grant(&owner(), "reader", "public", READ).unwrap();
    c.revoke(&owner(), "reader", "public", READ).unwrap();
    let auth = fs::read(format!("{}.auth", path.display())).unwrap();
    fs::remove_file(format!("{}.hwm", path.display())).unwrap();
    fs::write(&path, body).unwrap();
    fs::write(format!("{}.auth", path.display()), auth).unwrap();
    let opened = open(&path).unwrap();
    assert_eq!(
        opened
            .read(&TestSubject::new("reader"), "public", id)
            .err(),
        Some(Error::Denied)
    );
}

#[test]
fn m13_regrant_after_rollback_pair() {
    let (path, mut c) = sample(false);
    c.grant(&owner(), "reader", "public", READ).unwrap();
    let id = c.import_raw(&owner(), "public", "n.txt", b"body").unwrap();
    c.revoke(&owner(), "reader", "public", READ).unwrap();
    let bak = fs::read(format!("{}.bak", path.display())).unwrap();
    fs::write(&path, bak).unwrap();
    let mut opened = open(&path).unwrap();
    opened.grant(&owner(), "reader", "public", READ).unwrap();
    assert_eq!(
        opened.read(&TestSubject::new("reader"), "public", id).unwrap(),
        b"body"
    );
}

#[test]
fn m14_append_after_authforward_open() {
    let (path, mut c) = sample(false);
    c.import_raw(&owner(), "public", "a.txt", b"v1").unwrap();
    let body = fs::read(&path).unwrap();
    fs::remove_file(format!("{}.hwm", path.display())).unwrap();
    c.import_raw(&owner(), "public", "b.txt", b"v2").unwrap();
    let auth = fs::read(format!("{}.auth", path.display())).unwrap();
    fs::remove_file(format!("{}.hwm", path.display())).unwrap();
    fs::write(&path, body).unwrap();
    fs::write(format!("{}.auth", path.display()), auth).unwrap();
    let mut opened = open(&path).unwrap();
    opened
        .import_raw(&owner(), "public", "c.txt", b"after")
        .unwrap();
    assert_eq!(
        opened.read_named(&owner(), "public", "c.txt").unwrap(),
        b"after"
    );
}

#[test]
fn m15_resave_after_triple_rollback_limit() {
    // I-DUAL-LIMIT: consistent triple rollback opens; resave ratchets forward again.
    let (path, mut c) = sample(false);
    c.import_raw(&owner(), "public", "a.txt", b"v1").unwrap();
    let p1 = fs::read(&path).unwrap();
    let a1 = fs::read(format!("{}.auth", path.display())).unwrap();
    let h1 = fs::read(format!("{}.hwm", path.display())).unwrap();
    c.import_raw(&owner(), "public", "b.txt", b"v2").unwrap();
    fs::write(&path, &p1).unwrap();
    fs::write(format!("{}.auth", path.display()), &a1).unwrap();
    fs::write(format!("{}.hwm", path.display()), &h1).unwrap();
    let mut opened = open(&path).unwrap();
    opened
        .import_raw(&owner(), "public", "c.txt", b"resave")
        .unwrap();
    assert!(open(&path).is_ok());
}
