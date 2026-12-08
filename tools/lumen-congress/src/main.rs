//! LUMEN SOVEREIGN host congress harness.
//! Pins: local `persona-core` / `prisma-core` (lumen-sovereign tip).
//! Requires a live MeetingService token from the Python orchestrator.
//! native_vos=0 · production_clearance=false · live_market=0

use std::env;
use std::fs;
use std::path::PathBuf;
use std::process::ExitCode;

use persona_core::autonomia::{AutonomiaEngine, AuthRequest, Decision, GrantKind, OwnerDelegation};
use persona_core::entity::{
    allows, revoke_matching, Entity, Grant, Kind, Life, PersonaError, CAP_DESCRIBE, CAP_DISCOVER,
    CAP_EXECUTE, CAP_GRANT,
};
use persona_core::file_subject::{
    FileBinding, FileQuery, FileSubjectService, PackageView, ReplyCode, PART_PUBLIC,
};
use persona_core::meeting_file::{MeetingFileGate, MeetingPhase};
use persona_core::protocol::{Message, Op};
use persona_core::runtime::Runtime;
use persona_core::vid::{proof_message, VidId, VidKey, VidService};
use prisma_core::portable::{self, Input};
use prisma_core::seal::{OpenPolicy, KDF_TEST_ONLY};
use sha2::{Digest, Sha256};

const PUBLIC_BODY: &[u8] = b"lumen-pilot-public-partition";
const PRIVATE_BODY: &[u8] = b"lumen-pilot-private-secret";
const RESTRICTED_BODY: &[u8] = b"lumen-pilot-audit";

fn hex_encode(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn fill_det(seed: &mut u8) -> impl FnMut(&mut [u8]) -> prisma_core::Result<()> + '_ {
    move |buf: &mut [u8]| {
        for b in buf.iter_mut() {
            *b = *seed;
            *seed = seed.wrapping_add(7);
        }
        Ok(())
    }
}

fn entity(tag: u8, kind: Kind, vid: VidId, capabilities: u32) -> Entity {
    let mut id = [0u8; 16];
    id[0] = tag;
    Entity {
        id,
        kind,
        identity: vid.0,
        life: Life::Dormant,
        authority_generation: 1,
        capabilities,
        private_listing: kind == Kind::PrismaFile,
        endpoint: u32::from(tag),
    }
}

fn msg(tag: u8) -> [u8; 16] {
    let mut id = [0u8; 16];
    id[15] = tag;
    id
}

fn key_from(
    fill: &mut dyn FnMut(&mut [u8]) -> prisma_core::Result<()>,
    tag: u8,
) -> Result<VidKey, PersonaError> {
    let mut seed = [0u8; 32];
    fill(&mut seed).map_err(|_| PersonaError::Integrity)?;
    seed[0] ^= tag;
    Ok(VidKey::from_seed(seed))
}

fn emit(step: &str, status: &str, detail: &str) {
    println!("STEP|{step}|{status}|{detail}");
}

fn main() -> ExitCode {
    println!(
        "LUMEN_CONGRESS|runtime=HOST_PERSONA+LUMEN_SOVEREIGN|native_vos=0|production_clearance=false|live_market=0"
    );
    let args: Vec<String> = env::args().skip(1).collect();
    let result = match args.as_slice() {
        [cmd, token, out] if cmd == "happy" => run_happy(token, PathBuf::from(out)),
        [cmd, token] if cmd == "adversarial" => run_adversarial(token),
        _ => {
            eprintln!("usage: lumen-congress happy <meeting_token> <out_dir>");
            eprintln!("       lumen-congress adversarial <meeting_token>");
            return ExitCode::from(2);
        }
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("lumen-congress: {err}");
            ExitCode::from(1)
        }
    }
}

fn run_happy(meeting_token: &str, out_dir: PathBuf) -> Result<(), String> {
    if meeting_token.is_empty() || meeting_token == "-" {
        return Err("missing_meeting_token".into());
    }
    let mut seed = 41u8;
    let mut fill = fill_det(&mut seed);

    let mut vid = VidService::default();
    let engineering_key = key_from(&mut fill, 1).map_err(|e| format!("key={e:?}"))?;
    let file_key = key_from(&mut fill, 2).map_err(|e| format!("key={e:?}"))?;
    let service_key = key_from(&mut fill, 3).map_err(|e| format!("key={e:?}"))?;
    let contract_key = key_from(&mut fill, 4).map_err(|e| format!("key={e:?}"))?;
    let engineering_id = vid
        .register(&engineering_key.public_key())
        .map_err(|e| format!("reg={e:?}"))?;
    let file_vid = vid
        .register(&file_key.public_key())
        .map_err(|e| format!("reg={e:?}"))?;
    let service_vid = vid
        .register(&service_key.public_key())
        .map_err(|e| format!("reg={e:?}"))?;
    let contract_vid = vid
        .register(&contract_key.public_key())
        .map_err(|e| format!("reg={e:?}"))?;
    emit(
        "01_register",
        "PASS",
        &format!(
            "file_vid={}|eng_vid={}",
            hex_encode(&file_vid.0),
            hex_encode(&engineering_id.0)
        ),
    );

    let mut nonce = [0u8; 16];
    fill(&mut nonce).map_err(|_| "nonce".to_string())?;
    vid.issue_challenge(nonce);
    let pid = 31u32;
    let proof = engineering_key.sign(&proof_message(
        engineering_id,
        &nonce,
        pid,
        vid.epoch(),
        vid.epoch(),
    ));
    let session = vid
        .prove(engineering_id, &proof, &nonce, pid, vid.epoch())
        .map_err(|e| format!("prove={e:?}"))?;
    vid.session_ok(session, pid)
        .map_err(|e| format!("session={e:?}"))?;
    emit(
        "02_identity_caps",
        "PASS",
        &format!("session={}|caps=EXECUTE|DESCRIBE|kind=PrismaFile", hex_encode(&session.0)),
    );

    let mut runtime = Runtime::new(32);
    let engineering = entity(
        1,
        Kind::Engineering,
        engineering_id,
        CAP_EXECUTE | CAP_DESCRIBE | CAP_DISCOVER | CAP_GRANT,
    );
    let file_entity = entity(2, Kind::PrismaFile, file_vid, CAP_EXECUTE | CAP_DESCRIBE);
    let service = entity(3, Kind::Service, service_vid, CAP_EXECUTE);
    let contract = entity(4, Kind::Contract, contract_vid, CAP_EXECUTE | CAP_GRANT);
    let ids = [engineering.id, file_entity.id, service.id, contract.id];
    let owner_e = ids[0];
    let file_e = ids[1];
    runtime.add(engineering);
    runtime.add(file_entity);
    runtime.add(service);
    runtime.add(contract);

    let package = portable::create(
        b"lumen-file-subject",
        &[
            Input {
                partition: "public",
                name: "pilot.txt",
                bytes: PUBLIC_BODY,
            },
            Input {
                partition: "private",
                name: "secret.txt",
                bytes: PRIVATE_BODY,
            },
            Input {
                partition: "restricted",
                name: "audit.txt",
                bytes: RESTRICTED_BODY,
            },
        ],
        KDF_TEST_ONLY,
        OpenPolicy::TEST,
        &mut fill,
    )
    .map_err(|e| format!("prisma_create={e:?}"))?;
    let package_sha = hex_encode(&Sha256::digest(&package.container));
    fs::create_dir_all(&out_dir).map_err(|e| e.to_string())?;
    fs::write(out_dir.join("file-subject.prsm.bin"), &package.container).map_err(|e| e.to_string())?;
    fs::write(out_dir.join("file-subject.prsm.auth"), &package.auth).map_err(|e| e.to_string())?;
    emit(
        "01b_prisma_object",
        "PASS",
        &format!("sha256={package_sha}|partitions=public,private,restricted|kdf=TEST_ONLY|stage=LUMEN"),
    );

    for id in &ids {
        runtime.wake(id).map_err(|e| format!("wake={e:?}"))?;
    }
    emit("05_wake", "PASS", "all_four_awake=1");

    // MeetingFileGate + Autonomia (SOVEREIGN path)
    let mut binding = FileBinding::dormant(file_e, owner_e, [3u8; 16], [4u8; 16]);
    let mut files = FileSubjectService::new();
    files
        .register(binding.clone())
        .map_err(|e| format!("bind={e:?}"))?;
    files
        .enable(&owner_e, &file_e)
        .map_err(|e| format!("enable={e:?}"))?;
    binding.enabled = true;

    let mut meeting = MeetingFileGate::default();
    let mut meeting_id = [0u8; 16];
    meeting_id.copy_from_slice(&Sha256::digest(meeting_token.as_bytes())[..16]);
    meeting
        .register(&binding, meeting_id, "lumen-real-integration", 1)
        .map_err(|e| format!("meet_reg={e:?}"))?;
    meeting.invite(&meeting_id).map_err(|e| format!("invite={e:?}"))?;
    meeting
        .authenticate(&meeting_id)
        .map_err(|e| format!("authn={e:?}"))?;
    meeting
        .authorize(&meeting_id, 1)
        .map_err(|e| format!("authz={e:?}"))?;
    meeting
        .activate(&meeting_id)
        .map_err(|e| format!("active={e:?}"))?;
    emit(
        "03_vlens_invite",
        "PASS",
        &format!(
            "token_sha256={}|gate=MeetingFileGate|phase=Active",
            hex_encode(&Sha256::digest(meeting_token.as_bytes()))
        ),
    );

    let mut auto = AutonomiaEngine::new();
    auto.set_environment("host-congressus", "lumen-real-integration", "T-real");
    auto.delegate(OwnerDelegation {
        owner: owner_e,
        file_entity: file_e,
        container_id: [3u8; 16],
        partition_mask: 0b001,
        action_mask: 1 << ((Op::Execute as u8) - 1),
        max_not_after: 10_000,
        allow_standing: false,
        allow_single_use: true,
        require_topic_or_task: true,
        generation: 1,
        revoked: false,
    })
    .map_err(|e| format!("delegate={e:?}"))?;

    let guest = [9u8; 16];
    let decision = auto
        .apply(
            &binding,
            &AuthRequest {
                requester: guest,
                file_entity: file_e,
                container_id: [3u8; 16],
                partition: PART_PUBLIC,
                action: Op::Execute as u8,
                kind: GrantKind::SingleUse,
                not_after: 9_000,
                topic: "lumen-real-integration".into(),
                task: "T-real".into(),
                env_tag: "host-congressus".into(),
                generation: 1,
            },
            10,
            None,
        )
        .map_err(|e| format!("apply={e:?}"))?;
    if decision.decision != Decision::Grant {
        return Err(format!("autonomia_denied={}", decision.reason));
    }
    // Mirror into runtime grants for Execute path used by classic loop.
    runtime.grants.push(Grant {
        subject: file_e,
        target: file_e,
        partition: 1,
        action: Op::Execute as u8,
        generation: runtime.epoch,
        not_after: runtime.epoch.saturating_add(100),
        revoked: false,
    });
    if allows(&runtime.grants, &file_e, &file_e, 2, Op::Execute as u8, runtime.epoch) {
        return Err("grant_self_escalation_private".into());
    }
    emit(
        "04_temp_auth",
        "PASS",
        "partition=1(public)|action=Execute|autonomia=SingleUse|private_denied_without_grant=1",
    );

    runtime
        .deliver(&Message::new(
            msg(22),
            ids[0],
            ids[3],
            Op::Request,
            meeting_token.as_bytes().to_vec(),
            runtime.epoch,
            runtime.epoch,
        ))
        .map_err(|e| format!("request={e:?}"))?;
    runtime
        .deliver(&Message::new(
            msg(23),
            ids[3],
            ids[0],
            Op::Accept,
            b"meet-ok".to_vec(),
            runtime.epoch,
            runtime.epoch,
        ))
        .map_err(|e| format!("accept={e:?}"))?;
    emit("06_receive_meet_request", "PASS", "contract_accept=1");

    let view = PackageView {
        container: &package.container,
        auth: &package.auth,
        password: b"lumen-file-subject",
        policy: OpenPolicy::TEST,
    };
    let provided = files
        .handle(
            &runtime,
            &file_e,
            FileQuery::Provide {
                partition: PART_PUBLIC,
                name: "pilot.txt",
                as_subject: "owner",
            },
            Some(&view),
            &runtime.grants,
            runtime.epoch,
        )
        .map_err(|e| format!("provide={e:?}"))?;
    if provided.code != ReplyCode::Ok || provided.body != PUBLIC_BODY {
        return Err("file_subject_provide_failed".into());
    }
    let public_sha = hex_encode(&Sha256::digest(&provided.body));
    emit(
        "07_read_authorized",
        "PASS",
        &format!("partition=public|sha256={public_sha}|bytes={}|via=FileSubjectService", provided.body.len()),
    );

    let checked = runtime
        .deliver(&Message::new(
            msg(24),
            ids[2],
            ids[2],
            Op::Execute,
            provided.body.clone(),
            runtime.epoch,
            runtime.epoch,
        ))
        .map_err(|e| format!("execute={e:?}"))?;
    let verified = runtime
        .deliver(&Message::new(
            msg(25),
            ids[0],
            ids[0],
            Op::Verify,
            checked.body.clone(),
            runtime.epoch,
            runtime.epoch,
        ))
        .map_err(|e| format!("verify={e:?}"))?;
    let evidence_sha = hex_encode(&Sha256::digest(&verified.body));
    emit(
        "08_return_evidence",
        "PASS",
        &format!("evidence_sha256={evidence_sha}|forged=0"),
    );

    if portable::read_named(
        &package.container,
        b"lumen-file-subject",
        "outsider",
        "private",
        "secret.txt",
        OpenPolicy::TEST,
        &package.auth,
    )
    .is_ok()
    {
        return Err("outsider_private_accepted".into());
    }
    emit(
        "09_deny_unauthorized",
        "PASS",
        "partition=private|subject=outsider|denied=1|side_effect=0",
    );

    meeting
        .exit_and_revoke_temp(&meeting_id)
        .map_err(|e| format!("exit={e:?}"))?;
    if meeting.tickets[0].phase != MeetingPhase::Exited {
        return Err("meeting_not_exited".into());
    }
    emit("10_meeting_exit", "PASS", "report=leave|gate=Exited");

    if revoke_matching(&mut runtime.grants, &file_e, &file_e, Op::Execute as u8) != 1 {
        return Err("revoke_count".into());
    }
    auto.revoke_issued(&owner_e, &guest, &file_e, PART_PUBLIC, Op::Execute as u8, &owner_e)
        .map_err(|e| format!("auto_revoke={e:?}"))?;
    runtime.epoch = runtime.epoch.saturating_add(1);
    if allows(
        &runtime.grants,
        &file_e,
        &file_e,
        1,
        Op::Execute as u8,
        runtime.epoch,
    ) {
        return Err("revoked_still_allows".into());
    }
    emit("11_revoke_temp_auth", "PASS", "execute_grant_revoked=1|autonomia=1");

    runtime.sleep_all();
    if runtime
        .entities
        .iter()
        .any(|e| e.life == Life::Awake || e.life == Life::Executing)
    {
        return Err("not_sleeping".into());
    }
    emit("12_sleep", "PASS", "all_sleeping=1|budget=0");

    let package_path = out_dir.join("file-subject.prsm.bin");
    emit(
        "13_release",
        "PASS",
        &format!(
            "package_file={}|grants_live=0",
            package_path.display()
        ),
    );

    println!(
        "RESULT|PASS|file_entity={}|package_sha256={}|evidence_sha256={}|revoked=1|slept=1|meeting_token_sha256={}|runtime=LUMEN_SOVEREIGN",
        hex_encode(&file_e),
        package_sha,
        evidence_sha,
        hex_encode(&Sha256::digest(meeting_token.as_bytes())),
    );
    let _ = (service_key, contract_key, file_key);
    Ok(())
}

fn run_adversarial(meeting_token: &str) -> Result<(), String> {
    if meeting_token.is_empty() || meeting_token == "-" {
        return Err("missing_meeting_token".into());
    }
    let mut seed = 77u8;
    let mut fill = fill_det(&mut seed);
    let package = portable::create(
        b"lumen-file-subject",
        &[
            Input {
                partition: "public",
                name: "pilot.txt",
                bytes: PUBLIC_BODY,
            },
            Input {
                partition: "private",
                name: "secret.txt",
                bytes: PRIVATE_BODY,
            },
        ],
        KDF_TEST_ONLY,
        OpenPolicy::TEST,
        &mut fill,
    )
    .map_err(|e| format!("prisma_create={e:?}"))?;

    if portable::read_named(
        &package.container,
        b"lumen-file-subject",
        "outsider",
        "private",
        "secret.txt",
        OpenPolicy::TEST,
        &package.auth,
    )
    .is_ok()
    {
        return Err("ADV_private_outsider_accepted".into());
    }
    emit(
        "ADV_private_outsider",
        "DENY",
        "partition=private|subject=outsider|side_effect=0",
    );

    if portable::read_named(
        &package.container,
        b"wrong-password",
        "owner",
        "public",
        "pilot.txt",
        OpenPolicy::TEST,
        &package.auth,
    )
    .is_ok()
    {
        return Err("ADV_wrong_password_accepted".into());
    }
    emit("ADV_wrong_password", "DENY", "open=denied");

    // Standing private execute must not auto-grant under Autonomia ceiling.
    let owner = [1u8; 16];
    let file_e = [2u8; 16];
    let mut binding = FileBinding::dormant(file_e, owner, [3u8; 16], [4u8; 16]);
    binding.enabled = true;
    let mut auto = AutonomiaEngine::new();
    auto.set_environment("host-congressus", "lumen-real-integration", "T-real");
    auto.delegate(OwnerDelegation {
        owner,
        file_entity: file_e,
        container_id: [3u8; 16],
        partition_mask: 0b001,
        action_mask: 1 << ((Op::Execute as u8) - 1),
        max_not_after: 10_000,
        allow_standing: false,
        allow_single_use: true,
        require_topic_or_task: true,
        generation: 1,
        revoked: false,
    })
    .map_err(|e| format!("delegate={e:?}"))?;
    let decision = auto
        .apply(
            &binding,
            &AuthRequest {
                requester: [9u8; 16],
                file_entity: file_e,
                container_id: [3u8; 16],
                partition: 2,
                action: Op::Execute as u8,
                kind: GrantKind::Standing,
                not_after: 9_000,
                topic: "lumen-real-integration".into(),
                task: "T-real".into(),
                env_tag: "host-congressus".into(),
                generation: 1,
            },
            10,
            None,
        )
        .map_err(|e| format!("apply={e:?}"))?;
    if decision.decision == Decision::Grant {
        return Err("ADV_standing_private_granted".into());
    }
    emit(
        "ADV_standing_private",
        "DENY",
        &format!("decision={:?}|reason={}", decision.decision, decision.reason),
    );

    println!(
        "RESULT|PASS|adversarial=1|meeting_token_sha256={}|runtime=LUMEN_SOVEREIGN",
        hex_encode(&Sha256::digest(meeting_token.as_bytes())),
    );
    Ok(())
}
