use std::sync::atomic::{AtomicU64, Ordering};

use persona_core::entity::{Grant, Life, CAP_DESCRIBE, CAP_EXECUTE};
use persona_core::file_subject::{
    prisma_file_entity, refuse_code_execution, refuse_finance, refuse_network_and_tools,
    FileBinding, FileQuery, FileSubjectService, PackageView, ReplyCode, PART_PRIVATE,
    PART_PUBLIC, STAGE, STAGE_VERSION,
};
use persona_core::protocol::Op;
use persona_core::runtime::Runtime;
use prisma_core::portable::{self, Input};
use prisma_core::seal::{OpenPolicy, KDF_TEST_ONLY};

static SEQ: AtomicU64 = AtomicU64::new(1);

fn fill(buf: &mut [u8]) -> prisma_core::Result<()> {
    let mut n = (SEQ.fetch_add(1, Ordering::Relaxed) as u8).wrapping_add(17);
    for byte in buf {
        *byte = n;
        n = n.wrapping_add(3);
    }
    Ok(())
}

#[test]
fn stage_is_persona_0_0_4() {
    assert_eq!(STAGE, "PERSONA");
    assert_eq!(STAGE_VERSION, "0.0.4");
}

#[test]
fn disabled_file_subject_refuses_work_until_owner_enables() {
    let mut fill = fill;
    let package = portable::create(
        b"persona-file",
        &[
            Input {
                partition: "public",
                name: "task.txt",
                bytes: b"task-body",
            },
            Input {
                partition: "private",
                name: "secret.txt",
                bytes: b"hidden-secret",
            },
        ],
        KDF_TEST_ONLY,
        OpenPolicy::TEST,
        &mut fill,
    )
    .unwrap();

    let owner = [1u8; 16];
    let file_id = [2u8; 16];
    let mut runtime = Runtime::new(8);
    runtime.add(prisma_file_entity(file_id, [9u8; 16], 2));
    runtime.wake(&file_id).unwrap();

    let mut service = FileSubjectService::new();
    service
        .register(FileBinding::dormant(file_id, owner, [3u8; 16], [4u8; 16]))
        .unwrap();

    let view = PackageView {
        container: &package.container,
        auth: &package.auth,
        password: b"persona-file",
        policy: OpenPolicy::TEST,
    };
    let denied = service
        .handle(
            &runtime,
            &file_id,
            FileQuery::DescribeSelf,
            Some(&view),
            &[],
            1,
        )
        .unwrap();
    assert_eq!(denied.code, ReplyCode::Disabled);

    assert_eq!(service.enable(&[9u8; 16], &file_id), Err(persona_core::entity::PersonaError::Denied));
    service.enable(&owner, &file_id).unwrap();

    let described = service
        .handle(
            &runtime,
            &file_id,
            FileQuery::DescribeSelf,
            Some(&view),
            &[],
            1,
        )
        .unwrap();
    assert_eq!(described.code, ReplyCode::Ok);
    assert!(described.body.starts_with(b"persona-file\0"));

    runtime.entities[0].life = Life::Sleeping;
    let sleeping = service
        .handle(
            &runtime,
            &file_id,
            FileQuery::DescribeSelf,
            Some(&view),
            &[],
            1,
        )
        .unwrap();
    assert_eq!(sleeping.code, ReplyCode::BadState);
    runtime.wake(&file_id).unwrap();

    let grants = [Grant {
        subject: file_id,
        target: file_id,
        partition: PART_PUBLIC,
        action: Op::Execute as u8,
        generation: 1,
        not_after: 10,
        revoked: false,
    }];
    let provided = service
        .handle(
            &runtime,
            &file_id,
            FileQuery::Provide {
                partition: PART_PUBLIC,
                name: "task.txt",
                as_subject: "owner",
            },
            Some(&view),
            &grants,
            1,
        )
        .unwrap();
    assert_eq!(provided.code, ReplyCode::Ok);
    assert_eq!(provided.body, b"task-body");

    let hidden = service
        .handle(
            &runtime,
            &file_id,
            FileQuery::Provide {
                partition: PART_PRIVATE,
                name: "secret.txt",
                as_subject: "outsider",
            },
            Some(&view),
            &grants,
            1,
        )
        .unwrap();
    assert_eq!(hidden.code, ReplyCode::Denied);

    let proof = service
        .handle(
            &runtime,
            &file_id,
            FileQuery::Integrity {
                partition: PART_PUBLIC,
                name: "task.txt",
                as_subject: "owner",
            },
            Some(&view),
            &grants,
            1,
        )
        .unwrap();
    assert_eq!(proof.code, ReplyCode::Ok);
    assert_eq!(proof.body.len(), 48);

    let auth = service
        .handle(
            &runtime,
            &file_id,
            FileQuery::AuthRequest {
                from: owner,
                partition: PART_PUBLIC,
                action: Op::Execute as u8,
            },
            None,
            &grants,
            1,
        )
        .unwrap();
    assert_eq!(auth.code, ReplyCode::Ok);
    assert!(auth.body.starts_with(b"auth-req:"));

    let intent = service
        .handle(
            &runtime,
            &file_id,
            FileQuery::ProposeIntent {
                reason: "clarify",
                body: b"v2",
            },
            None,
            &grants,
            1,
        )
        .unwrap();
    assert_eq!(intent.code, ReplyCode::Ok);
    assert!(intent.body.starts_with(b"proposal-intent:"));

    assert_eq!(refuse_code_execution().code, ReplyCode::Denied);
    assert_eq!(refuse_network_and_tools().code, ReplyCode::Denied);
    assert_eq!(refuse_finance().code, ReplyCode::Denied);
    let _ = CAP_DESCRIBE | CAP_EXECUTE;
}
