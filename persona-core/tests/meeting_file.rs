use persona_core::file_subject::FileBinding;
use persona_core::meeting_file::{MeetingFileGate, MeetingPhase};

#[test]
fn meeting_gate_happy_path_and_disabled_refuse() {
    let mut binding = FileBinding::dormant([2u8; 16], [1u8; 16], [3u8; 16], [4u8; 16]);
    let mut gate = MeetingFileGate::default();
    assert!(gate
        .register(&binding, [7u8; 16], "topic-a", 1)
        .is_err());
    binding.enabled = true;
    gate.register(&binding, [7u8; 16], "topic-a", 1).unwrap();
    gate.invite(&[7u8; 16]).unwrap();
    gate.authenticate(&[7u8; 16]).unwrap();
    gate.authorize(&[7u8; 16], 1).unwrap();
    gate.activate(&[7u8; 16]).unwrap();
    assert_eq!(gate.tickets[0].phase, MeetingPhase::Active);
    gate.exit_and_revoke_temp(&[7u8; 16]).unwrap();
    assert_eq!(gate.tickets[0].phase, MeetingPhase::Exited);
}
