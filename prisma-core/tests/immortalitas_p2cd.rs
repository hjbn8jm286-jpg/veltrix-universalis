//! IMMORTALITAS P2C/P2D smoke — anchors maturity + reader vista surfaces via core.
use prisma_core::trusted_anchor::{AnchorKind, Maturity};
use prisma_core::wire_v2::Architecture;

#[test]
fn hardware_anchor_is_model_only() {
    assert_eq!(
        AnchorKind::HardwareBackedMonotonic.maturity(),
        Maturity::ModelOnly
    );
    assert_eq!(
        AnchorKind::IndependentMonotonicWitness.maturity(),
        Maturity::Implemented
    );
    assert_eq!(AnchorKind::LocalHighWater.maturity(), Maturity::Implemented);
}

#[test]
fn wire_architectures_named_without_winner() {
    let names = [
        Architecture::FixedSovereignPartitions.as_str(),
        Architecture::ExtensiblePartitionTable.as_str(),
        Architecture::LayeredSovereignEnvelope.as_str(),
    ];
    assert_eq!(names.len(), 3);
    assert!(names.iter().all(|n| !n.is_empty()));
}
