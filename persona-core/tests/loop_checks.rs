use persona_core::entity::{allows, Entity, Grant, Kind, Life, PersonaError, CAP_DESCRIBE, CAP_EXECUTE};
use persona_core::protocol::{Message, Op};
use persona_core::runtime::Runtime;
use persona_core::scenario::{resume_denies_revoked_grant, run_loop, PUBLIC_BODY};
use persona_core::vid::{proof_message, VidKey, VidService};

fn fill(buf: &mut [u8]) -> prisma_core::Result<()> {
    static mut N: u8 = 11;
    for byte in buf {
        unsafe {
            *byte = N;
            N = N.wrapping_add(5);
        }
    }
    Ok(())
}

#[test]
fn four_entities_finish_and_stay_revoked() {
    let saved = run_loop(7, &mut fill).unwrap();
    assert_eq!(saved.report.evidence, PUBLIC_BODY);
    assert!(saved.report.revoked && saved.report.slept);
    resume_denies_revoked_grant(&saved).unwrap();
}

#[test]
fn bad_signature_replay_and_wrong_pid_fail() {
    let mut vid = VidService::default();
    let key = VidKey::from_seed([9u8; 32]);
    let id = vid.register(&key.public_key()).unwrap();
    let nonce = [4u8; 16];
    vid.issue_challenge(nonce);
    let good = key.sign(&proof_message(id, &nonce, 7, vid.epoch(), vid.epoch()));
    assert_eq!(vid.prove(id, &[0u8; 64], &nonce, 7, vid.epoch()).unwrap_err(), PersonaError::Identity);
    vid.issue_challenge(nonce);
    let token = vid.prove(id, &good, &nonce, 7, vid.epoch()).unwrap();
    assert_eq!(vid.session_ok(token, 8).unwrap_err(), PersonaError::Identity);
    assert_eq!(vid.prove(id, &good, &nonce, 7, vid.epoch()).unwrap_err(), PersonaError::Replay);
    vid.revoke_session(token).unwrap();
    assert_eq!(vid.session_ok(token, 7).unwrap_err(), PersonaError::Revoked);
}

#[test]
fn expired_session_and_rotation_close_old_use() {
    let mut vid = VidService::default();
    let key = VidKey::from_seed([3u8; 32]);
    let id = vid.register(&key.public_key()).unwrap();
    let nonce = [1u8; 16];
    vid.issue_challenge(nonce);
    let proof = key.sign(&proof_message(id, &nonce, 1, 1, 1));
    let token = vid.prove(id, &proof, &nonce, 1, 1).unwrap();
    vid.revoke_key(id).unwrap();
    assert_eq!(vid.session_ok(token, 1).unwrap_err(), PersonaError::Revoked);
    let grants = [Grant {
        subject: [1u8; 16],
        target: [2u8; 16],
        partition: 2,
        action: Op::Execute as u8,
        generation: 1,
        not_after: 1,
        revoked: true,
    }];
    assert!(!allows(&grants, &[1u8; 16], &[2u8; 16], 2, Op::Execute as u8, 2));
}

fn awake(tag: u8, caps: u32) -> Entity {
    Entity {
        id: [tag; 16],
        kind: Kind::Service,
        identity: [tag; 16],
        life: Life::Dormant,
        authority_generation: 1,
        capabilities: caps,
        private_listing: false,
        endpoint: u32::from(tag),
    }
}

#[test]
fn runtime_rejects_the_remaining_attack_cases() {
    let mut runtime = Runtime::new(2);
    let left = awake(1, CAP_EXECUTE);
    let right = awake(2, CAP_DESCRIBE);
    let left_id = left.id;
    let right_id = right.id;
    runtime.add(left);
    runtime.add(right);
    let cross = Message::new([9u8; 16], left_id, right_id, Op::Execute, vec![1], 1, 1);
    assert_eq!(runtime.deliver(&cross).unwrap_err(), PersonaError::BadState);
    assert_eq!(runtime.budget, 2);
    runtime.wake(&left_id).unwrap();
    runtime.wake(&right_id).unwrap();
    assert_eq!(runtime.deliver(&cross).unwrap_err(), PersonaError::Denied);
    assert_eq!(runtime.budget, 2);
    let own = Message::new([8u8; 16], left_id, left_id, Op::Execute, PUBLIC_BODY.to_vec(), 1, 1);
    let first = runtime.deliver(&own).unwrap();
    let second = runtime.deliver(&own).unwrap();
    assert_eq!(first, second);
    assert_eq!(runtime.budget, 1);
    runtime.sleep_all();
    let after_sleep = Message::new([7u8; 16], left_id, left_id, Op::Execute, vec![1], 1, 1);
    assert_eq!(runtime.deliver(&after_sleep).unwrap_err(), PersonaError::BadState);
    runtime.wake(&left_id).unwrap();
    assert_eq!(runtime.deliver(&after_sleep).unwrap_err(), PersonaError::Budget);
    assert_ne!(PUBLIC_BODY, b"forged-evidence");
}
