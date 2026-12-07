use persona_core::entity::{allows, Grant, PersonaError};
use persona_core::protocol::Op;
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
