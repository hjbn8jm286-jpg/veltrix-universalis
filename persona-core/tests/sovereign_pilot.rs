//! SOVEREIGN 0.1.0 isolated pilot (non-production).
//!
//! Maps charter partitions onto Genesis three-class containers:
//! public → public, engineering/tasks/private-test → private objects,
//! audit → restricted (append-oriented).

use std::fs;
use std::sync::atomic::{AtomicU64, Ordering};

use persona_core::autonomia::{AutonomiaEngine, AuthRequest, Decision, GrantKind, OwnerDelegation};
use persona_core::entity::Grant as PersonaGrant;
use persona_core::file_subject::{
    prisma_file_entity, FileBinding, FileQuery, FileSubjectService, PackageView, PART_PUBLIC,
    PART_RESTRICTED,
};
use persona_core::meeting_file::{MeetingFileGate, MeetingPhase};
use persona_core::protocol::Op;
use persona_core::runtime::Runtime;
use prisma_core::portable::{self, Input};
use prisma_core::seal::{OpenPolicy, KDF_TEST_ONLY};
use prisma_core::{Container, TestSubject, APPEND, READ, WRITE};

static SEQ: AtomicU64 = AtomicU64::new(1);

fn fill(buf: &mut [u8]) -> prisma_core::Result<()> {
    let mut n = (SEQ.fetch_add(1, Ordering::Relaxed) as u8).wrapping_add(21);
    for b in buf {
        *b = n;
        n = n.wrapping_add(7);
    }
    Ok(())
}

fn owner() -> TestSubject {
    TestSubject::new("owner")
}

#[test]
fn sovereign_isolated_pilot_multi_vista_meeting_and_revoke() {
    let dir = std::env::temp_dir().join(format!(
        "prisma-sovereign-{}-{}",
        std::process::id(),
        SEQ.fetch_add(1, Ordering::Relaxed)
    ));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    let path = dir.join("Project.prsm");

    // --- CORPUS/SPECTRUM host container ---
    let mut container = Container::create_kdf_policy(
        &path,
        b"sovereign-pilot-only",
        KDF_TEST_ONLY,
        OpenPolicy::TEST,
    )
    .unwrap();
    let public_id = container
        .import_raw(&owner(), "public", "readme.txt", b"Project Prisma pilot (non-prod)")
        .unwrap();
    let _eng = container
        .import_raw(&owner(), "private", "engineering.md", b"# eng notes\n")
        .unwrap();
    let _task = container
        .import_raw(&owner(), "private", "tasks.jsonl", b"{\"task\":\"pilot\"}\n")
        .unwrap();
    let _priv = container
        .import_raw(&owner(), "private", "private-test.bin", b"\x00secret-test")
        .unwrap();
    let audit_id = container
        .import_raw(&owner(), "restricted", "audit.log", b"genesis\n")
        .unwrap();

    container.grant(&owner(), "dev", "private", READ | WRITE).unwrap();
    container.grant(&owner(), "auditor", "restricted", READ | APPEND).unwrap();
    container.grant(&owner(), "guest", "public", READ).unwrap();

    let guest = TestSubject::new("guest");
    let dev = TestSubject::new("dev");
    let auditor = TestSubject::new("auditor");

    let guest_view = container.project(&guest).unwrap();
    assert_eq!(guest_view.partitions.len(), 1);
    assert_eq!(guest_view.partitions[0].partition_id, "public");

    let dev_view = container.project(&dev).unwrap();
    assert!(dev_view
        .partitions
        .iter()
        .any(|p| p.partition_id == "private"));
    assert!(!dev_view
        .partitions
        .iter()
        .any(|p| p.partition_id == "restricted"));

    // Blind audit append without READ history for a pure appender path:
    // auditor has READ|APPEND here for listing; still cannot WRITE/rename.
    let receipt = container
        .blind_append(&auditor, "restricted", audit_id, b"genesis\naudit-ok\n")
        .unwrap();
    assert_ne!(receipt.revision_id, [0u8; 32]);
    assert_eq!(
        container.update_raw(&auditor, "restricted", audit_id, "x.log", b"no"),
        Err(prisma_core::Error::Denied)
    );

    // Dev proposal against private eng note.
    let eng_rev = container
        .object_index(&dev, "private")
        .unwrap()
        .into_iter()
        .find(|e| e.name == "engineering.md")
        .unwrap();
    let proposal = container
        .propose(
            &dev,
            "private",
            eng_rev.object_id,
            eng_rev.revision_id,
            b"# eng notes\n## clarified\n",
            "clarify",
            b"",
        )
        .unwrap();
    assert_eq!(
        container.read(&owner(), "private", eng_rev.object_id).unwrap(),
        b"# eng notes\n"
    );
    container.approve_proposal(&owner(), proposal).unwrap();
    assert!(container
        .read(&owner(), "private", eng_rev.object_id)
        .unwrap()
        .starts_with(b"# eng notes\n## clarified"));

    // --- PERSONA + AUTONOMIA + meeting gate on portable package ---
    let mut fill = fill;
    let package = portable::create(
        b"sovereign-pilot-only",
        &[
            Input {
                partition: "public",
                name: "readme.txt",
                bytes: b"Project Prisma pilot (non-prod)",
            },
            Input {
                partition: "restricted",
                name: "audit.log",
                bytes: b"genesis\naudit-ok\n",
            },
        ],
        KDF_TEST_ONLY,
        OpenPolicy::TEST,
        &mut fill,
    )
    .unwrap();

    let owner_e = [1u8; 16];
    let file_e = [2u8; 16];
    let guest_e = [9u8; 16];
    let mut runtime = Runtime::new(32);
    runtime.add(prisma_file_entity(file_e, [22u8; 16], 2));
    runtime.wake(&file_e).unwrap();

    let mut binding = FileBinding::dormant(file_e, owner_e, [3u8; 16], public_id);
    let mut files = FileSubjectService::new();
    files.register(binding.clone()).unwrap();
    files.enable(&owner_e, &file_e).unwrap();
    binding.enabled = true;

    let mut auto = AutonomiaEngine::new();
    auto.set_environment("pilot-lab", "sovereign-pilot", "T-pilot");
    auto.delegate(OwnerDelegation {
        owner: owner_e,
        file_entity: file_e,
        container_id: [3u8; 16],
        partition_mask: 0b001, // public only
        action_mask: 1 << ((Op::Execute as u8) - 1),
        max_not_after: 1_000,
        allow_standing: false,
        allow_single_use: true,
        require_topic_or_task: true,
        generation: 1,
        revoked: false,
    })
    .unwrap();

    let mut meeting = MeetingFileGate::default();
    let meeting_id = [7u8; 16];
    meeting
        .register(&binding, meeting_id, "sovereign-pilot", 1)
        .unwrap();
    meeting.invite(&meeting_id).unwrap();
    meeting.authenticate(&meeting_id).unwrap();
    meeting.authorize(&meeting_id, 1).unwrap();
    meeting.activate(&meeting_id).unwrap();
    assert_eq!(meeting.tickets[0].phase, MeetingPhase::Active);

    // Temporary single-use public execute for guest during meeting.
    let decision = auto
        .apply(
            &binding,
            &AuthRequest {
                requester: guest_e,
                file_entity: file_e,
                container_id: [3u8; 16],
                partition: PART_PUBLIC,
                action: Op::Execute as u8,
                kind: GrantKind::SingleUse,
                not_after: 50,
                topic: "sovereign-pilot".into(),
                task: "T-pilot".into(),
                env_tag: "pilot-lab".into(),
                generation: 1,
            },
            10,
            None,
        )
        .unwrap();
    assert_eq!(decision.decision, Decision::Grant);
    assert!(auto.is_allowed(&guest_e, &file_e, PART_PUBLIC, Op::Execute as u8, 10));

    let view = PackageView {
        container: &package.container,
        auth: &package.auth,
        password: b"sovereign-pilot-only",
        policy: OpenPolicy::TEST,
    };
    let persona_grants = [PersonaGrant {
        subject: file_e,
        target: file_e,
        partition: PART_PUBLIC,
        action: Op::Execute as u8,
        generation: 1,
        not_after: 50,
        revoked: false,
    }];
    let provided = files
        .handle(
            &runtime,
            &file_e,
            FileQuery::Provide {
                partition: PART_PUBLIC,
                name: "readme.txt",
                as_subject: "owner",
            },
            Some(&view),
            &persona_grants,
            10,
        )
        .unwrap();
    assert_eq!(provided.body, b"Project Prisma pilot (non-prod)");

    // Private partition still outside Autonomia ceiling.
    let private_try = auto.decide(
        &binding,
        &AuthRequest {
            requester: guest_e,
            file_entity: file_e,
            container_id: [3u8; 16],
            partition: 2,
            action: Op::Execute as u8,
            kind: GrantKind::Timed,
            not_after: 50,
            topic: "sovereign-pilot".into(),
            task: "T-pilot".into(),
            env_tag: "pilot-lab".into(),
            generation: 1,
        },
        10,
        None,
    );
    assert_eq!(private_try.decision, Decision::Deny);

    // Exit meeting → revoke temporary grant.
    meeting.exit_and_revoke_temp(&meeting_id).unwrap();
    auto.revoke_issued(
        &file_e,
        &guest_e,
        &file_e,
        PART_PUBLIC,
        Op::Execute as u8,
        &owner_e,
    )
    .unwrap();
    assert!(!auto.is_allowed(&guest_e, &file_e, PART_PUBLIC, Op::Execute as u8, 10));
    assert_eq!(meeting.tickets[0].phase, MeetingPhase::Exited);

    // Restricted provide without grant fails at file subject.
    let denied = files
        .handle(
            &runtime,
            &file_e,
            FileQuery::Provide {
                partition: PART_RESTRICTED,
                name: "audit.log",
                as_subject: "outsider",
            },
            Some(&view),
            &persona_grants,
            10,
        )
        .unwrap();
    assert_ne!(denied.code as u8, 0);

    // Backup/restore path still available.
    container.save().unwrap();
    let reopened = Container::open_policy(&path, b"sovereign-pilot-only", OpenPolicy::TEST).unwrap();
    assert_eq!(
        reopened.read(&owner(), "public", public_id).unwrap(),
        b"Project Prisma pilot (non-prod)"
    );

    let _ = fs::remove_dir_all(&dir);
}
