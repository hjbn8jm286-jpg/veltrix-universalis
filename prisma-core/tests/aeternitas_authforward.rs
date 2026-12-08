//! AETERNITAS Ch.8 — AuthForward correctness (content recovery ≠ auth recovery).
use std::fs;
use std::sync::atomic::{AtomicU64, Ordering};

use prisma_core::seal::{OpenPolicy, KDF_TEST_ONLY};
use prisma_core::{Container, Error, TestSubject, READ, WRITE};

static SEQ: AtomicU64 = AtomicU64::new(1);

fn password() -> &'static [u8] {
    b"aeternitas-authforward"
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
    let dir = std::env::temp_dir().join(format!("prisma-aet-af-{}-{}", std::process::id(), tag()));
    fs::create_dir_all(&dir).unwrap();
    let path = dir.join("box.prsm");
    let c = Container::create_kdf_policy(&path, password(), KDF_TEST_ONLY, OpenPolicy::TEST).unwrap();
    (path, c)
}
fn open(path: &std::path::Path) -> Result<Container, Error> {
    Container::open_policy(path, password(), OpenPolicy::TEST)
}

/// Legal owner: restore older .prsm body under current .auth (AuthForward).
#[test]
fn af01_owner_recovers_old_content_under_current_auth() {
    let (path, mut c) = sample();
    c.import_raw(&owner(), "public", "a.txt", b"v1").unwrap();
    let body_v1 = fs::read(&path).unwrap();
    fs::remove_file(format!("{}.hwm", path.display())).unwrap();
    c.import_raw(&owner(), "public", "b.txt", b"v2").unwrap();
    let auth_now = fs::read(format!("{}.auth", path.display())).unwrap();
    fs::remove_file(format!("{}.hwm", path.display())).unwrap();
    fs::write(&path, body_v1).unwrap();
    fs::write(format!("{}.auth", path.display()), auth_now).unwrap();
    let opened = open(&path).unwrap();
    assert_eq!(opened.read_named(&owner(), "public", "a.txt").unwrap(), b"v1");
    assert!(opened.read_named(&owner(), "public", "b.txt").is_err());
}

/// Revocation on current auth remains after restoring older content.
#[test]
fn af02_revocation_survives_content_rollback() {
    let (path, mut c) = sample();
    c.grant(&owner(), "reader", "public", READ).unwrap();
    let id = c.import_raw(&owner(), "public", "note.txt", b"secret").unwrap();
    let body_granted = fs::read(&path).unwrap();
    fs::remove_file(format!("{}.hwm", path.display())).unwrap();
    c.revoke(&owner(), "reader", "public", READ).unwrap();
    let auth_revoked = fs::read(format!("{}.auth", path.display())).unwrap();
    fs::remove_file(format!("{}.hwm", path.display())).unwrap();
    fs::write(&path, body_granted).unwrap();
    fs::write(format!("{}.auth", path.display()), auth_revoked).unwrap();
    let opened = open(&path).unwrap();
    assert_eq!(
        opened.read(&TestSubject::new("reader"), "public", id).err(),
        Some(Error::Denied)
    );
    assert_eq!(opened.read(&owner(), "public", id).unwrap(), b"secret");
}

/// Restoring pre-grant bak under post-grant auth does not expand rights beyond current auth.
#[test]
fn af03_old_grant_does_not_revive_via_content_only() {
    let (path, mut c) = sample();
    let id = c.import_raw(&owner(), "public", "x.txt", b"x").unwrap();
    let body_no_reader = fs::read(&path).unwrap();
    fs::remove_file(format!("{}.hwm", path.display())).unwrap();
    c.grant(&owner(), "reader", "public", READ).unwrap();
    c.revoke(&owner(), "reader", "public", READ).unwrap();
    let auth_revoked = fs::read(format!("{}.auth", path.display())).unwrap();
    fs::remove_file(format!("{}.hwm", path.display())).unwrap();
    fs::write(&path, body_no_reader).unwrap();
    fs::write(format!("{}.auth", path.display()), auth_revoked).unwrap();
    let opened = open(&path).unwrap();
    assert_eq!(
        opened.read(&TestSubject::new("reader"), "public", id).err(),
        Some(Error::Denied)
    );
}

/// Auth generation from current witness is retained (not reset to old body).
#[test]
fn af04_auth_generation_stays_current() {
    let (path, mut c) = sample();
    c.import_raw(&owner(), "public", "a.txt", b"v1").unwrap();
    let body_v1 = fs::read(&path).unwrap();
    let auth_gen_before = c.auth_generation();
    fs::remove_file(format!("{}.hwm", path.display())).unwrap();
    c.grant(&owner(), "reader", "public", READ).unwrap();
    c.revoke(&owner(), "reader", "public", READ).unwrap();
    let auth_gen_after = c.auth_generation();
    assert!(auth_gen_after > auth_gen_before);
    let auth_now = fs::read(format!("{}.auth", path.display())).unwrap();
    fs::remove_file(format!("{}.hwm", path.display())).unwrap();
    fs::write(&path, body_v1).unwrap();
    fs::write(format!("{}.auth", path.display()), auth_now).unwrap();
    let opened = open(&path).unwrap();
    assert!(opened.auth_generation() >= auth_gen_after);
}

/// WRITE never granted historically cannot appear after AuthForward open.
#[test]
fn af05_partition_rights_do_not_expand() {
    let (path, mut c) = sample();
    c.grant(&owner(), "helper", "public", READ).unwrap();
    let id = c.import_raw(&owner(), "public", "w.txt", b"w").unwrap();
    let body = fs::read(&path).unwrap();
    fs::remove_file(format!("{}.hwm", path.display())).unwrap();
    c.revoke(&owner(), "helper", "public", READ).unwrap();
    let auth = fs::read(format!("{}.auth", path.display())).unwrap();
    fs::remove_file(format!("{}.hwm", path.display())).unwrap();
    fs::write(&path, body).unwrap();
    fs::write(format!("{}.auth", path.display()), auth).unwrap();
    let mut opened = open(&path).unwrap();
    let helper = TestSubject::new("helper");
    assert_eq!(opened.read(&helper, "public", id).err(), Some(Error::Denied));
    // Never had WRITE; AuthForward must not invent it.
    assert_eq!(
        opened
            .import_raw(&helper, "public", "evil.txt", b"no")
            .err(),
        Some(Error::Denied)
    );
    let _ = WRITE;
}

/// require_highwater: AuthForward recovery must not proceed with missing HWM.
#[test]
fn af06_authforward_does_not_bypass_required_hwm() {
    let (path, mut c) = sample();
    c.enable_require_highwater().unwrap();
    c.import_raw(&owner(), "public", "a.txt", b"v1").unwrap();
    let body_v1 = fs::read(&path).unwrap();
    c.import_raw(&owner(), "public", "b.txt", b"v2").unwrap();
    let auth_v2 = fs::read(format!("{}.auth", path.display())).unwrap();
    fs::write(&path, body_v1).unwrap();
    fs::write(format!("{}.auth", path.display()), auth_v2).unwrap();
    fs::remove_file(format!("{}.hwm", path.display())).unwrap();
    assert_eq!(open(&path).err(), Some(Error::Denied));
}
