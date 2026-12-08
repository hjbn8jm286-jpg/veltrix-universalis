//! MAXIMA S1-B logical zones + S2-A external CAS candidate tests.
use prisma_core::chunk_store::{
    get_payload, put_payload, corrupt_hash, MemoryChunkStore, ChunkStore, CasManifest,
};
use prisma_core::chunk::{DEFAULT_CHUNK_SIZE, MAX_CHUNK_SIZE};
use prisma_core::pbe;
use prisma_core::zone::{filter_names_for_zone, visible_zones, Zone};
use prisma_core::Error;

#[test]
fn five_zones_map_onto_three_partitions() {
    assert_eq!(Zone::PublicInfo.storage_partition(), "public");
    assert_eq!(Zone::Engineering.storage_partition(), "private");
    assert_eq!(Zone::Tasks.storage_partition(), "private");
    assert_eq!(Zone::PrivateTest.storage_partition(), "private");
    assert_eq!(Zone::Audit.storage_partition(), "restricted");
    assert!(Zone::Engineering
        .object_name("note.txt")
        .unwrap()
        .starts_with("zone/engineering/"));
    assert_eq!(
        Zone::from_object_name("zone/audit/log.txt"),
        Some(Zone::Audit)
    );
}

#[test]
fn zone_visibility_respects_partition_rights() {
    let guest = visible_zones(true, false, false);
    assert_eq!(guest, vec![Zone::PublicInfo]);
    let eng = visible_zones(true, true, false);
    assert!(eng.contains(&Zone::Engineering));
    assert!(eng.contains(&Zone::Tasks));
    assert!(!eng.contains(&Zone::Audit));
    let names = vec![
        "zone/public/a.txt".into(),
        "zone/engineering/b.txt".into(),
        "other.txt".into(),
    ];
    assert_eq!(
        filter_names_for_zone(&names, Zone::Engineering),
        vec!["zone/engineering/b.txt"]
    );
}

#[test]
fn cas_round_trip_and_missing_chunk() {
    let mut store = MemoryChunkStore::default();
    let payload = vec![7u8; DEFAULT_CHUNK_SIZE + 100];
    let manifest = put_payload(&mut store, &payload, DEFAULT_CHUNK_SIZE).unwrap();
    assert_eq!(get_payload(&store, &manifest).unwrap(), payload);
    let mut bad = manifest.clone();
    bad.chunk_hashes[0] = corrupt_hash(&bad.chunk_hashes[0]);
    assert_eq!(get_payload(&store, &bad).err(), Some(Error::NotFound));
}

#[test]
fn cas_detects_bit_flip_in_stored_chunk() {
    let mut store = MemoryChunkStore::default();
    let payload = vec![3u8; 5000];
    let manifest = put_payload(&mut store, &payload, 4 * 1024).unwrap();
    let hash = manifest.chunk_hashes[0];
    let mut data = store.get(&hash).unwrap();
    data[0] ^= 0xff;
    // Direct overwrite in memory store bypassing put hash check:
    store.entries[0].1 = data;
    assert_eq!(get_payload(&store, &manifest).err(), Some(Error::Integrity));
}

#[test]
fn cas_logical_size_may_exceed_single_pbe_object() {
    // Plan a payload larger than pbe::MAX_BYTES using small chunks that each fit.
    let chunk = 64 * 1024;
    let total = pbe::MAX_BYTES + chunk;
    let payload = vec![1u8; total];
    let (manifest, chunks) = CasManifest::plan(&payload, chunk).unwrap();
    assert!(manifest.total_len as usize > pbe::MAX_BYTES);
    assert!(chunks.iter().all(|c| c.len() <= pbe::MAX_BYTES));
    let mut store = MemoryChunkStore::default();
    for (h, c) in manifest.chunk_hashes.iter().zip(chunks.iter()) {
        store.put(h, c).unwrap();
    }
    assert_eq!(get_payload(&store, &manifest).unwrap().len(), total);
}

#[test]
fn dir_cas_persists() {
    use prisma_core::chunk_store::dir::DirChunkStore;
    let dir = std::env::temp_dir().join(format!(
        "prisma-cas-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .subsec_nanos()
    ));
    let mut store = DirChunkStore::open(&dir).unwrap();
    let payload = vec![9u8; 20 * 1024];
    let manifest = put_payload(&mut store, &payload, 8 * 1024).unwrap();
    let store2 = DirChunkStore::open(&dir).unwrap();
    assert_eq!(get_payload(&store2, &manifest).unwrap(), payload);
    let _ = MAX_CHUNK_SIZE;
}
