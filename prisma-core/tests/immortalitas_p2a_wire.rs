//! IMMORTALITAS P2A — Wire v2 competitive codecs + v1 reject.
use prisma_core::wire_v2::candidate_a::{FixedHeader, PARTITION_IDS};
use prisma_core::wire_v2::candidate_b::{ExtensibleHeader, PartitionEntry};
use prisma_core::wire_v2::candidate_c::LayeredEnvelope;
use prisma_core::wire_v2::fuzz::probe_reject_all;
use prisma_core::wire_v2::{reject_v2_as_v1, Architecture, MAGIC_V2};

#[test]
fn three_candidates_round_trip_isolated() {
    let a = FixedHeader {
        architecture: Architecture::FixedSovereignPartitions,
        generation: 1,
        container_id: [1u8; 16],
        sealed_partitions: [
            b"1".to_vec(),
            b"2".to_vec(),
            b"3".to_vec(),
            b"4".to_vec(),
            b"5".to_vec(),
        ],
    };
    let ab = a.encode().unwrap();
    assert_eq!(&ab[0..4], MAGIC_V2);
    assert_eq!(FixedHeader::decode(&ab).unwrap().sealed_partitions[0], b"1");
    assert_eq!(PARTITION_IDS.len(), 5);

    let b = ExtensibleHeader {
        architecture: Architecture::ExtensiblePartitionTable,
        generation: 1,
        container_id: [2u8; 16],
        table_version: 1,
        partitions: vec![PartitionEntry {
            id: "only".into(),
            key_id: [0u8; 16],
            policy_flags: 0,
            sealed: b"z".to_vec(),
        }],
    };
    assert_eq!(
        ExtensibleHeader::decode(&b.encode().unwrap())
            .unwrap()
            .partitions[0]
            .id,
        "only"
    );

    let c = LayeredEnvelope {
        architecture: Architecture::LayeredSovereignEnvelope,
        generation: 1,
        container_id: [3u8; 16],
        inner_v1: b"PRSM-fake".to_vec(),
        outer_layers: vec![],
    };
    assert!(!LayeredEnvelope::decode(&c.encode().unwrap())
        .unwrap()
        .inner_v1
        .is_empty());
}

#[test]
fn production_v1_path_rejects_research_magic() {
    let mut v2 = Vec::from(MAGIC_V2);
    v2.extend_from_slice(&2u16.to_le_bytes());
    v2.extend_from_slice(&0u32.to_le_bytes());
    assert!(reject_v2_as_v1(&v2).is_err());
}

#[test]
fn bounded_fuzz_rejects() {
    assert!(probe_reject_all(b"p2a") >= 15);
}
