use prisma_core::chunk::MIN_CHUNK_SIZE;
use prisma_core::circulatio::{
    local_open_requires_bridge, target_platforms, TransferManifest, STAGE, STAGE_VERSION,
};
use prisma_core::object::{content_hash, revision_id};

#[test]
fn circulatio_stage_and_local_open() {
    assert_eq!(STAGE, "CIRCULATIO");
    assert_eq!(STAGE_VERSION, "0.0.6");
    assert!(!local_open_requires_bridge());
    assert!(target_platforms().contains(&"macos"));
    assert!(target_platforms().contains(&"vos"));
    // Workspace tip may be SOVEREIGN while this module keeps CIRCULATIO labels.
    assert!(!prisma_core::STAGE.is_empty());
}

#[test]
fn transfer_manifest_round_trip_and_chunk_verify() {
    let payload: Vec<u8> = (0..9_000).map(|i| (i % 211) as u8).collect();
    let object_id = [5u8; 16];
    let hash = content_hash(&payload);
    let rev = revision_id(&object_id, None, &hash, 0);
    let manifest =
        TransferManifest::from_payload(object_id, rev, "public", &payload, MIN_CHUNK_SIZE).unwrap();
    assert!(manifest.chunk_hashes.len() > 1);
    let encoded = manifest.encode().unwrap();
    let decoded = TransferManifest::decode(&encoded).unwrap();
    assert_eq!(decoded.content_hash, hash);
    let first = &payload[..MIN_CHUNK_SIZE];
    decoded.verify_chunk(0, first).unwrap();
    assert!(decoded.verify_chunk(0, b"tampered").is_err());
}
