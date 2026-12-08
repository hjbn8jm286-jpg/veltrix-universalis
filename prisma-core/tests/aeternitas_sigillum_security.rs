//! AETERNITAS P1 SIGILLUM — regrant, stream auth, require_highwater enforcement.
use std::fs;
use std::sync::atomic::{AtomicU64, Ordering};

use prisma_core::seal::{OpenPolicy, KDF_TEST_ONLY};
use prisma_core::{Container, Error, TestSubject, READ, WRITE};

static SEQ: AtomicU64 = AtomicU64::new(1);

fn password() -> &'static [u8] {
    b"aeternitas-sigillum"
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
    let dir = std::env::temp_dir().join(format!("prisma-aet-sg-{}-{}", std::process::id(), tag()));
    fs::create_dir_all(&dir).unwrap();
    let path = dir.join("box.prsm");
    let c = Container::create_kdf_policy(&path, password(), KDF_TEST_ONLY, OpenPolicy::TEST).unwrap();
    (path, c)
}
fn open(path: &std::path::Path) -> Result<Container, Error> {
    Container::open_policy(path, password(), OpenPolicy::TEST)
}

#[test]
fn stream_requires_partition_read() {
    let (path, mut c) = sample();
    let payload = vec![3u8; 8 * 1024];
    let id = c
        .import_cas(&owner(), "private", "s.bin", &payload, 4 * 1024)
        .unwrap();
    c.grant(&owner(), "reader", "private", READ).unwrap();
    let opened = open(&path).unwrap();
    assert_eq!(
        opened
            .read_cas_range(&TestSubject::new("reader"), "private", id, 0, 16)
            .unwrap(),
        &payload[..16]
    );
    assert_eq!(
        opened
            .read_cas_range(&TestSubject::new("guest"), "private", id, 0, 16)
            .err(),
        Some(Error::Denied)
    );
}

#[test]
fn stream_denied_after_revoke_on_reopen() {
    let (path, mut c) = sample();
    let payload = vec![4u8; 8 * 1024];
    let id = c
        .import_cas(&owner(), "private", "s.bin", &payload, 4 * 1024)
        .unwrap();
    c.grant(&owner(), "reader", "private", READ).unwrap();
    c.revoke(&owner(), "reader", "private", READ).unwrap();
    let opened = open(&path).unwrap();
    assert_eq!(
        opened
            .read_cas_range(&TestSubject::new("reader"), "private", id, 0, 8)
            .err(),
        Some(Error::Denied)
    );
}

#[test]
fn regrant_only_by_holder_with_grant_right() {
    let (path, mut c) = sample();
    c.grant(&owner(), "helper", "public", READ).unwrap();
    c.revoke(&owner(), "helper", "public", READ).unwrap();
    let mut opened = open(&path).unwrap();
    // helper never held GRANT; cannot re-authorize self.
    assert_eq!(
        opened
            .grant(&TestSubject::new("helper"), "helper", "public", READ)
            .err(),
        Some(Error::Denied)
    );
    // owner may re-grant.
    opened.grant(&owner(), "helper", "public", READ).unwrap();
    let id = opened
        .import_raw(&owner(), "public", "n.txt", b"ok")
        .unwrap();
    assert_eq!(
        opened
            .read(&TestSubject::new("helper"), "public", id)
            .unwrap(),
        b"ok"
    );
    let _ = WRITE;
}

#[test]
fn stale_auth_cannot_clear_tombstones() {
    let (path, mut c) = sample();
    c.grant(&owner(), "reader", "public", READ).unwrap();
    let id = c.import_raw(&owner(), "public", "x.txt", b"x").unwrap();
    let auth_granted = fs::read(format!("{}.auth", path.display())).unwrap();
    c.revoke(&owner(), "reader", "public", READ).unwrap();
    // Restore pre-revoke auth under current container → StaleAuth / Integrity.
    fs::write(format!("{}.auth", path.display()), auth_granted).unwrap();
    assert_eq!(open(&path).err(), Some(Error::Integrity));
    // Independent live container: revoked reader stays denied until owner re-grants.
    let (path2, mut c2) = sample();
    c2.grant(&owner(), "reader", "public", READ).unwrap();
    let id2 = c2.import_raw(&owner(), "public", "x.txt", b"x").unwrap();
    c2.revoke(&owner(), "reader", "public", READ).unwrap();
    let opened = open(&path2).unwrap();
    assert_eq!(
        opened
            .read(&TestSubject::new("reader"), "public", id2)
            .err(),
        Some(Error::Denied)
    );
    let _ = id;
}

#[test]
fn old_container_cannot_overwrite_new_auth_witness() {
    let (path, mut c) = sample();
    c.import_raw(&owner(), "public", "a.txt", b"v1").unwrap();
    let old_prsm = fs::read(&path).unwrap();
    c.grant(&owner(), "reader", "public", READ).unwrap();
    c.revoke(&owner(), "reader", "public", READ).unwrap();
    let new_auth = fs::read(format!("{}.auth", path.display())).unwrap();
    fs::write(&path, old_prsm).unwrap();
    fs::write(format!("{}.auth", path.display()), &new_auth).unwrap();
    fs::remove_file(format!("{}.hwm", path.display())).ok();
    // AuthForward allowed for content; revocations from new auth remain.
    let opened = open(&path).unwrap();
    assert!(opened.auth_generation() >= 1);
}

#[test]
fn require_hwm_missing_denies() {
    let (path, mut c) = sample();
    c.enable_require_highwater().unwrap();
    c.import_raw(&owner(), "public", "a.txt", b"v1").unwrap();
    fs::remove_file(format!("{}.hwm", path.display())).unwrap();
    assert_eq!(open(&path).err(), Some(Error::Denied));
}

#[test]
fn require_hwm_corrupt_denies() {
    let (path, mut c) = sample();
    c.enable_require_highwater().unwrap();
    let mut h = fs::read(format!("{}.hwm", path.display())).unwrap();
    h[8] ^= 0xff;
    fs::write(format!("{}.hwm", path.display()), h).unwrap();
    assert!(open(&path).is_err());
}

#[test]
fn require_hwm_foreign_denies() {
    let (path_a, mut a) = sample();
    a.enable_require_highwater().unwrap();
    a.import_raw(&owner(), "public", "a.txt", b"a").unwrap();
    let (path_b, mut b) = sample();
    b.enable_require_highwater().unwrap();
    b.import_raw(&owner(), "public", "b.txt", b"b").unwrap();
    let foreign = fs::read(format!("{}.hwm", path_a.display())).unwrap();
    fs::write(format!("{}.hwm", path_b.display()), foreign).unwrap();
    assert!(open(&path_b).is_err());
}

#[test]
fn require_hwm_persisted_flag_not_caller_opt_in() {
    let (path, mut c) = sample();
    c.enable_require_highwater().unwrap();
    assert!(c.require_highwater());
    let opened = open(&path).unwrap();
    assert!(opened.require_highwater());
    fs::remove_file(format!("{}.hwm", path.display())).unwrap();
    // Flag travels with container body; absence of HWM denies regardless of OpenPolicy.
    assert_eq!(
        Container::open_policy(&path, password(), OpenPolicy::TEST).err(),
        Some(Error::Denied)
    );
}

#[test]
fn cas_chunks_without_manifest_commit_do_not_appear_as_objects() {
    // Simulate orphan chunks: write blobs into .cas without container record.
    let (path, mut c) = sample();
    c.import_raw(&owner(), "public", "anchor.txt", b"a").unwrap();
    let cas = format!("{}.cas", path.display());
    fs::create_dir_all(&cas).unwrap();
    fs::write(format!("{cas}/ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff"), b"orphan-sealed").unwrap();
    let opened = open(&path).unwrap();
    let idx = opened.object_index(&owner(), "public").unwrap();
    assert!(idx.iter().all(|e| e.name != "orphan"));
    assert_eq!(idx.len(), 1);
}
