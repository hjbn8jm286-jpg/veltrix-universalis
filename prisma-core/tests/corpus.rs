use std::fs;

use prisma_core::chunk::{ChunkManifest, DEFAULT_CHUNK_SIZE, MIN_CHUNK_SIZE};
use prisma_core::corpus::{self, PRODUCT, PRODUCT_VERSION, WIRE_VERSION};
use prisma_core::object::{content_hash, revision_id, IdentityTriple};
use prisma_core::seal::Class;
use prisma_core::{Container, TestSubject, READ};

fn password() -> &'static [u8] {
    b"corpus-test-password"
}

fn owner() -> TestSubject {
    TestSubject::new("owner")
}

#[test]
fn product_stage_keeps_wire_version_one() {
    assert_eq!(PRODUCT, "CORPUS");
    assert_eq!(PRODUCT_VERSION, "0.0.2");
    assert_eq!(WIRE_VERSION, 1);
    assert!(corpus::accept_open_suffix("sample.prsm"));
    assert!(!corpus::accept_open_suffix("sample.prisma"));
}

#[test]
fn identity_triple_roles_stay_distinct() {
    let id = [7u8; 16];
    let payload = b"corpus-identity";
    let hash = content_hash(payload);
    let rev = revision_id(&id, None, &hash, 0);
    let triple = IdentityTriple::new(id, hash, rev);
    triple.validate_distinct_roles().unwrap();
    let confused = IdentityTriple::new(id, hash, hash);
    assert!(confused.validate_distinct_roles().is_err());
}

#[test]
fn chunk_manifest_round_trip_and_random_read() {
    let payload: Vec<u8> = (0..12_000).map(|i| (i % 251) as u8).collect();
    let manifest = ChunkManifest::split(&payload, MIN_CHUNK_SIZE).unwrap();
    assert!(manifest.chunks.len() > 1);
    assert_eq!(manifest.assemble().unwrap(), payload);
    let encoded = manifest.encode().unwrap();
    let decoded = ChunkManifest::decode(&encoded).unwrap();
    assert_eq!(decoded.assemble().unwrap(), payload);
    let first = decoded.read_chunk(0).unwrap();
    assert_eq!(first, &payload[..MIN_CHUNK_SIZE]);
}

#[test]
fn container_chunked_import_read_and_index() {
    let dir = std::env::temp_dir().join(format!("prisma-corpus-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    let path = dir.join("corpus.prsm");
    let mut container = Container::create_kdf_policy(
        &path,
        password(),
        prisma_core::seal::KDF_TEST_ONLY,
        prisma_core::seal::OpenPolicy::TEST,
    )
    .unwrap();

    let payload: Vec<u8> = (0..8_192).map(|i| (i % 199) as u8).collect();
    let id = container
        .import_chunked(&owner(), "private", "blob.bin", &payload, MIN_CHUNK_SIZE)
        .unwrap();
    assert_eq!(container.read(&owner(), "private", id).unwrap(), payload);
    let chunk0 = container.read_chunk(&owner(), "private", id, 0).unwrap();
    assert_eq!(chunk0.len(), MIN_CHUNK_SIZE);
    assert_eq!(&chunk0[..], &payload[..MIN_CHUNK_SIZE]);

    let parts = container.partition_index(&owner()).unwrap();
    assert!(parts.iter().any(|p| p.partition_id == "private" && p.encrypted));
    let objects = container.object_index(&owner(), "private").unwrap();
    let entry = objects.iter().find(|e| e.object_id == id).unwrap();
    assert_eq!(entry.kind, "chunked");
    assert!(!entry.content_hash_exportable);
    let projected = container.object_index_projected(&owner(), "private").unwrap();
    let redacted = projected.iter().find(|e| e.object_id == id).unwrap();
    assert_eq!(redacted.content_hash, [0u8; 32]);

    let outsider = TestSubject::new("outsider");
    assert!(container.object_index(&outsider, "private").is_err());
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn genesis_raw_path_still_used_below_auto_threshold() {
    assert!(8_000 < DEFAULT_CHUNK_SIZE);
    let dir = std::env::temp_dir().join(format!("prisma-corpus-raw-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    let path = dir.join("raw.prsm");
    let mut container = Container::create_kdf_policy(
        &path,
        password(),
        prisma_core::seal::KDF_TEST_ONLY,
        prisma_core::seal::OpenPolicy::TEST,
    )
    .unwrap();
    let id = container
        .import_raw(&owner(), "public", "note.txt", b"hello-corpus")
        .unwrap();
    let objects = container.object_index(&owner(), "public").unwrap();
    let entry = objects.iter().find(|e| e.object_id == id).unwrap();
    assert_eq!(entry.kind, "raw");
    assert!(entry.content_hash_exportable);
    assert_eq!(Class::Public.as_str(), "public");
    assert_eq!(container.read(&owner(), "public", id).unwrap(), b"hello-corpus");
    container.grant(&owner(), "reader", "public", READ).unwrap();
    let _ = fs::remove_dir_all(&dir);
}
