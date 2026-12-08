//! CONCORDIA TRANSITUS — Host durability + multi-file commit window honesty.
use std::fs;
use std::sync::atomic::{AtomicU64, Ordering};

use prisma_core::seal::{OpenPolicy, KDF_TEST_ONLY};
use prisma_core::{Container, Error, TestSubject, READ};

static SEQ: AtomicU64 = AtomicU64::new(1);

fn password() -> &'static [u8] {
    b"transitus-durability"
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
    let dir = std::env::temp_dir().join(format!("prisma-tr-{}-{}", std::process::id(), tag()));
    fs::create_dir_all(&dir).unwrap();
    let path = dir.join("box.prsm");
    let c = Container::create_kdf_policy(&path, password(), KDF_TEST_ONLY, OpenPolicy::TEST).unwrap();
    (path, c)
}
fn open(path: &std::path::Path) -> Result<Container, Error> {
    Container::open_policy(path, password(), OpenPolicy::TEST)
}

#[test]
fn t01_auth_and_hwm_written_durably_beside_container() {
    let (path, mut c) = sample();
    c.import_raw(&owner(), "public", "a.txt", b"v1").unwrap();
    assert!(path.exists());
    assert!(fs::metadata(format!("{}.auth", path.display())).unwrap().len() > 0);
    assert!(fs::metadata(format!("{}.hwm", path.display())).unwrap().len() > 0);
    // No leftover tmp sidecars after durable replace.
    let dir = path.parent().unwrap();
    for ent in fs::read_dir(dir).unwrap() {
        let name = ent.unwrap().file_name().to_string_lossy().into_owned();
        assert!(!name.ends_with(".tmp"), "leftover tmp: {name}");
    }
    assert!(open(&path).is_ok());
}

#[test]
fn t02_cas_chunks_persist_before_reopen_read() {
    let (path, mut c) = sample();
    let payload = vec![6u8; 4096];
    let id = c
        .import_cas(&owner(), "private", "x.bin", &payload, 4096)
        .unwrap();
    let cas = format!("{}.cas", path.display());
    assert!(fs::read_dir(&cas).unwrap().next().is_some());
    let opened = open(&path).unwrap();
    assert_eq!(opened.read(&owner(), "private", id).unwrap(), payload);
}

#[test]
fn t03_auth_failure_window_does_not_revive_via_old_auth_restore() {
    // After revoke, restoring old auth under new container is StaleAuth — not a fix for txn gaps.
    let (path, mut c) = sample();
    c.grant(&owner(), "reader", "public", READ).unwrap();
    let id = c.import_raw(&owner(), "public", "n.txt", b"body").unwrap();
    let auth_granted = fs::read(format!("{}.auth", path.display())).unwrap();
    c.revoke(&owner(), "reader", "public", READ).unwrap();
    fs::write(format!("{}.auth", path.display()), auth_granted).unwrap();
    assert_eq!(open(&path).err(), Some(Error::Integrity));
    let _ = id;
}

#[test]
fn t04_orphan_cas_without_manifest_not_indexed() {
    let (path, mut c) = sample();
    c.import_raw(&owner(), "public", "a.txt", b"a").unwrap();
    let cas = format!("{}.cas", path.display());
    fs::create_dir_all(&cas).unwrap();
    fs::write(
        format!("{cas}/aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"),
        b"orphan",
    )
    .unwrap();
    let opened = open(&path).unwrap();
    assert_eq!(opened.object_index(&owner(), "public").unwrap().len(), 1);
}

#[test]
fn t05_disk_full_budget_refuses_oversized_save() {
    let (path, mut c) = sample();
    c.import_raw(&owner(), "public", "a.txt", b"hello").unwrap();
    assert_eq!(c.save_with_budget(8).err(), Some(Error::DiskFull));
    // Prior generation remains openable.
    assert!(open(&path).is_ok());
}

#[test]
fn t06_require_hwm_still_enforced_after_durable_path() {
    let (path, mut c) = sample();
    c.enable_require_highwater().unwrap();
    fs::remove_file(format!("{}.hwm", path.display())).unwrap();
    assert_eq!(open(&path).err(), Some(Error::Denied));
}
