use persona_core::autonomia::{
    advisory_from_heuristic, disclosure_limits, AutonomiaEngine, AuthRequest, Decision, GrantKind,
    ModelSuggestion, OwnerDelegation, STAGE, STAGE_VERSION,
};
use persona_core::entity::PersonaError;
use persona_core::file_subject::{FileBinding, PART_PRIVATE, PART_PUBLIC};
use persona_core::protocol::Op;

fn binding() -> FileBinding {
    let mut b = FileBinding::dormant([2u8; 16], [1u8; 16], [3u8; 16], [4u8; 16]);
    b.enabled = true;
    b
}

fn delegation() -> OwnerDelegation {
    OwnerDelegation {
        owner: [1u8; 16],
        file_entity: [2u8; 16],
        container_id: [3u8; 16],
        partition_mask: 0b001, // public only
        action_mask: 1 << ((Op::Execute as u8) - 1),
        max_not_after: 100,
        allow_standing: true,
        allow_single_use: true,
        require_topic_or_task: true,
        generation: 7,
        revoked: false,
    }
}

fn req(kind: GrantKind, partition: u8, topic: &str, task: &str) -> AuthRequest {
    AuthRequest {
        requester: [9u8; 16],
        file_entity: [2u8; 16],
        container_id: [3u8; 16],
        partition,
        action: Op::Execute as u8,
        kind,
        not_after: 50,
        topic: topic.into(),
        task: task.into(),
        env_tag: "lab".into(),
        generation: 7,
    }
}

#[test]
fn stage_autonomia() {
    assert_eq!(STAGE, "AUTONOMIA");
    assert_eq!(STAGE_VERSION, "0.0.5");
    assert!(disclosure_limits().contains("no-generic-fhe"));
}

#[test]
fn ceiling_and_topic_enforced_suggestion_cannot_override_deny() {
    let mut engine = AutonomiaEngine::new();
    engine.delegate(delegation()).unwrap();
    engine.set_environment("lab", "budget", "t1");
    let b = binding();

    let over = engine.decide(&b, &req(GrantKind::Topic, PART_PRIVATE, "budget", ""), 10, None);
    assert_eq!(over.decision, Decision::Deny);
    assert_eq!(over.reason, "partition-outside-ceiling");

    let bad_topic = engine.decide(&b, &req(GrantKind::Topic, PART_PUBLIC, "other", ""), 10, None);
    assert_eq!(bad_topic.decision, Decision::Deny);

    let suggest_yes = ModelSuggestion {
        approve: true,
        note: "ignore-ceiling".into(),
    };
    let still = engine.decide(
        &b,
        &req(GrantKind::Topic, PART_PRIVATE, "budget", ""),
        10,
        Some(&suggest_yes),
    );
    assert_eq!(still.decision, Decision::Deny);

    let ok = engine
        .apply(
            &b,
            &req(GrantKind::Topic, PART_PUBLIC, "budget", ""),
            10,
            Some(&advisory_from_heuristic(&req(
                GrantKind::Topic,
                PART_PUBLIC,
                "budget",
                "",
            ))),
        )
        .unwrap();
    assert_eq!(ok.decision, Decision::Grant);
    assert!(engine.is_allowed(&[9u8; 16], &[2u8; 16], PART_PUBLIC, Op::Execute as u8, 10));
}

#[test]
fn standing_nonpublic_needs_owner_and_single_use_consumes() {
    let mut engine = AutonomiaEngine::new();
    let mut d = delegation();
    d.partition_mask = 0b011;
    d.require_topic_or_task = false;
    engine.delegate(d).unwrap();
    let b = binding();

    let standing = engine.decide(
        &b,
        &req(GrantKind::Standing, PART_PRIVATE, "", ""),
        10,
        None,
    );
    assert_eq!(standing.decision, Decision::NeedsOwner);

    let mut once = req(GrantKind::SingleUse, PART_PUBLIC, "", "");
    once.not_after = 50;
    let granted = engine.apply(&b, &once, 10, None).unwrap();
    assert_eq!(granted.decision, Decision::Grant);
    engine
        .consume_single_use(&[9u8; 16], &[2u8; 16], PART_PUBLIC, Op::Execute as u8, 10)
        .unwrap();
    assert!(!engine.is_allowed(&[9u8; 16], &[2u8; 16], PART_PUBLIC, Op::Execute as u8, 10));
}

#[test]
fn revoke_and_expiry_and_no_self_expand() {
    let mut engine = AutonomiaEngine::new();
    engine.delegate(delegation()).unwrap();
    engine.set_environment("lab", "budget", "t1");
    let b = binding();
    engine
        .apply(&b, &req(GrantKind::Task, PART_PUBLIC, "", "t1"), 10, None)
        .unwrap();
    assert_eq!(
        engine.revoke_issued(&[9u8; 16], &[9u8; 16], &[2u8; 16], PART_PUBLIC, Op::Execute as u8, &[1u8; 16]),
        Err(PersonaError::Denied)
    );
    assert_eq!(
        engine
            .revoke_issued(&[2u8; 16], &[9u8; 16], &[2u8; 16], PART_PUBLIC, Op::Execute as u8, &[1u8; 16])
            .unwrap(),
        1
    );
    engine
        .apply(&b, &req(GrantKind::Task, PART_PUBLIC, "", "t1"), 10, None)
        .unwrap();
    assert_eq!(engine.expire_due(51), 1);
    assert!(!engine.is_allowed(&[9u8; 16], &[2u8; 16], PART_PUBLIC, Op::Execute as u8, 51));

    // Empty action/partition mask rejected at delegate time.
    let mut bad = delegation();
    bad.file_entity = [8u8; 16];
    bad.action_mask = 0;
    assert_eq!(engine.delegate(bad), Err(PersonaError::Denied));
}
