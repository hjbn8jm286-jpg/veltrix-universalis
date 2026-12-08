use std::fs;

use prisma_core::blind::{reject_duplicate, BlindLogEntry};
use prisma_core::spectrum::{self, PRODUCT, PRODUCT_VERSION};
use prisma_core::{
    access, Container, Error, TestSubject, APPEND, READ, STAGE, STAGE_VERSION, WRITE,
};

fn password() -> &'static [u8] {
    b"spectrum-test-password"
}

fn owner() -> TestSubject {
    TestSubject::new("owner")
}

fn open_fresh(name: &str) -> (std::path::PathBuf, Container) {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .subsec_nanos();
    let dir = std::env::temp_dir().join(format!(
        "prisma-spectrum-{name}-{}-{}",
        std::process::id(),
        nanos
    ));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    let path = dir.join("spectrum.prsm");
    let container = Container::create_kdf_policy(
        &path,
        password(),
        prisma_core::seal::KDF_TEST_ONLY,
        prisma_core::seal::OpenPolicy::TEST,
    )
    .unwrap();
    (dir, container)
}

#[test]
fn stage_constants() {
    assert_eq!(PRODUCT, "SPECTRUM");
    assert_eq!(PRODUCT_VERSION, "0.0.3");
    // Workspace tip may advance; SPECTRUM product label stays for the module.
    assert!(!STAGE.is_empty());
    assert!(!STAGE_VERSION.is_empty());
}

#[test]
fn admin_alone_does_not_imply_read() {
    assert!(!access::allows(access::ADMIN, READ));
    assert!(access::allows(access::OWNER_RIGHTS, READ));
    assert_eq!(spectrum::role_label(READ), "仅查看");
    assert_eq!(spectrum::role_label(READ | APPEND), "可补充");
    assert_eq!(spectrum::role_label(READ | APPEND | WRITE), "可编辑");
}

#[test]
fn projection_omits_unauthorized_partitions() {
    let (dir, mut container) = open_fresh("project");
    container
        .import_raw(&owner(), "public", "open.txt", b"public-bytes")
        .unwrap();
    container
        .import_raw(&owner(), "private", "secret.txt", b"private-bytes")
        .unwrap();
    container.grant(&owner(), "auditor", "public", READ).unwrap();

    let auditor = TestSubject::new("auditor");
    let view = container.project(&auditor).unwrap();
    assert_eq!(view.partitions.len(), 1);
    assert_eq!(view.partitions[0].partition_id, "public");
    assert_eq!(view.partitions[0].objects[0].body, b"public-bytes");
    assert!(container.project(&auditor).unwrap().partitions.iter().all(|p| p.partition_id != "private"));
    assert_eq!(container.role_on(&auditor, "public"), "仅查看");
    assert_eq!(container.role_on(&auditor, "private"), "禁止访问");
    let private_id = container
        .object_index(&owner(), "private")
        .unwrap()
        .into_iter()
        .next()
        .unwrap()
        .object_id;
    assert_eq!(container.read(&auditor, "private", private_id), Err(Error::Denied));
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn blind_append_rejects_history_read_and_duplicates() {
    let (dir, mut container) = open_fresh("blind");
    let id = container
        .import_raw(&owner(), "public", "log.txt", b"genesis\n")
        .unwrap();
    container.grant(&owner(), "writer", "public", APPEND).unwrap();
    let writer = TestSubject::new("writer");
    assert_eq!(container.read(&writer, "public", id), Err(Error::Denied));

    let receipt = container
        .blind_append(&writer, "public", id, b"genesis\nline-2\n")
        .unwrap();
    assert_eq!(receipt.object_id, id);
    assert_ne!(receipt.revision_id, [0u8; 32]);
    assert_eq!(
        container.read(&owner(), "public", id).unwrap(),
        b"genesis\nline-2\n"
    );
    let replay = BlindLogEntry {
        subject: receipt.subject.clone(),
        partition: receipt.partition.clone(),
        object_id: receipt.object_id,
        parent_revision: receipt.parent_revision,
        content_hash: receipt.content_hash,
    };
    assert_eq!(reject_duplicate(&[replay.clone()], &replay), Err(Error::Conflict));
    // APPEND still cannot rename/update via WRITE path.
    assert_eq!(
        container.update_raw(&writer, "public", id, "renamed.txt", b"x"),
        Err(Error::Denied)
    );
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn proposal_requires_approval_and_detects_stale_base() {
    let (dir, mut container) = open_fresh("proposal");
    let id = container
        .import_raw(&owner(), "private", "spec.md", b"v1")
        .unwrap();
    let base = {
        let objects = container.object_index(&owner(), "private").unwrap();
        objects.iter().find(|e| e.object_id == id).unwrap().revision_id
    };
    container.grant(&owner(), "dev", "private", READ).unwrap();
    let dev = TestSubject::new("dev");
    assert_eq!(
        container.update_raw(&dev, "private", id, "spec.md", b"hack"),
        Err(Error::Denied)
    );
    let proposal_id = container
        .propose(&dev, "private", id, base, b"v2", "clarify API", b"note")
        .unwrap();
    assert_eq!(container.read(&owner(), "private", id).unwrap(), b"v1");
    let listed = container.list_proposals(&dev, "private").unwrap();
    assert_eq!(listed.len(), 1);
    assert_eq!(listed[0].id, proposal_id);
    assert_eq!(listed[0].status, "pending");

    // Concurrent edit makes base stale.
    container
        .update_raw(&owner(), "private", id, "spec.md", b"v1-owner")
        .unwrap();
    assert_eq!(
        container.approve_proposal(&owner(), proposal_id),
        Err(Error::Conflict)
    );

    let base2 = {
        let objects = container.object_index(&owner(), "private").unwrap();
        objects.iter().find(|e| e.object_id == id).unwrap().revision_id
    };
    let proposal2 = container
        .propose(&dev, "private", id, base2, b"v3", "retry", &[])
        .unwrap();
    let rev = container.approve_proposal(&owner(), proposal2).unwrap();
    assert_ne!(rev, [0u8; 32]);
    assert_eq!(container.read(&owner(), "private", id).unwrap(), b"v3");
    let _ = fs::remove_dir_all(&dir);
}
