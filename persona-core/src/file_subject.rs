//! PERSONA 0.0.4 — Prisma file subject binding.
//!
//! Reuses [`crate::runtime::Runtime`]. Does not start a second runtime, process,
//! or model. A Prisma file stays a static object until the owner enables a
//! binding. Handlers never execute file bytes as code.

use alloc::string::String;
use alloc::vec::Vec;

use sha2::{Digest, Sha256};

use prisma_core::object;
use prisma_core::portable;
use prisma_core::seal::OpenPolicy;

use crate::entity::{allows, Entity, Grant, Kind, Life, PersonaError, CAP_DESCRIBE, CAP_EXECUTE};
use crate::protocol::Op;
use crate::runtime::Runtime;

pub const STAGE: &str = "PERSONA";
pub const STAGE_VERSION: &str = "0.0.4";

pub const PART_PUBLIC: u8 = 1;
pub const PART_PRIVATE: u8 = 2;
pub const PART_RESTRICTED: u8 = 3;

pub const MAX_REPLY: usize = 64 * 1024;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CapabilityRules {
    pub describe: bool,
    pub provide: bool,
    pub integrity: bool,
    pub receive_auth_request: bool,
    pub propose: bool,
    pub max_reply: usize,
}

impl Default for CapabilityRules {
    fn default() -> Self {
        Self {
            describe: true,
            provide: true,
            integrity: true,
            receive_auth_request: true,
            propose: true,
            max_reply: MAX_REPLY,
        }
    }
}

/// Owner-enabled binding between a Persona entity and a Prisma container.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FileBinding {
    pub entity_id: [u8; 16],
    pub owner_entity: [u8; 16],
    pub container_id: [u8; 16],
    pub object_id: [u8; 16],
    pub enabled: bool,
    pub rules: CapabilityRules,
    pub interaction_count: u64,
}

impl FileBinding {
    pub fn dormant(
        entity_id: [u8; 16],
        owner_entity: [u8; 16],
        container_id: [u8; 16],
        object_id: [u8; 16],
    ) -> Self {
        Self {
            entity_id,
            owner_entity,
            container_id,
            object_id,
            enabled: false,
            rules: CapabilityRules::default(),
            interaction_count: 0,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FileQuery<'a> {
    DescribeSelf,
    /// Deterministic question: which partition codes are named here.
    AnswerPartitions,
    Provide {
        partition: u8,
        name: &'a str,
        as_subject: &'a str,
    },
    Integrity {
        partition: u8,
        name: &'a str,
        as_subject: &'a str,
    },
    AuthRequest {
        from: [u8; 16],
        partition: u8,
        action: u8,
    },
    /// Host may attach a proposal receipt; this path only records intent bytes.
    ProposeIntent {
        reason: &'a str,
        body: &'a [u8],
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReplyCode {
    Ok = 0,
    Denied = 1,
    Disabled = 2,
    BadState = 3,
    NotFound = 4,
    Unsupported = 5,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FileReply {
    pub code: ReplyCode,
    pub body: Vec<u8>,
    pub evidence_hash: [u8; 32],
}

pub struct PackageView<'a> {
    pub container: &'a [u8],
    pub auth: &'a [u8],
    pub password: &'a [u8],
    pub policy: OpenPolicy,
}

/// File-subject facade. Holds bindings only; execution stays on [`Runtime`].
#[derive(Clone, Debug, Default)]
pub struct FileSubjectService {
    pub bindings: Vec<FileBinding>,
}

impl FileSubjectService {
    pub fn new() -> Self {
        Self {
            bindings: Vec::new(),
        }
    }

    pub fn register(&mut self, binding: FileBinding) -> Result<(), PersonaError> {
        if self.bindings.iter().any(|b| b.entity_id == binding.entity_id) {
            return Err(PersonaError::Conflict);
        }
        self.bindings.push(binding);
        Ok(())
    }

    /// Owner must explicitly enable subject capability.
    pub fn enable(&mut self, owner: &[u8; 16], entity_id: &[u8; 16]) -> Result<(), PersonaError> {
        let binding = self
            .bindings
            .iter_mut()
            .find(|b| b.entity_id == *entity_id)
            .ok_or(PersonaError::NotFound)?;
        if binding.owner_entity != *owner {
            return Err(PersonaError::Denied);
        }
        binding.enabled = true;
        Ok(())
    }

    pub fn disable(&mut self, owner: &[u8; 16], entity_id: &[u8; 16]) -> Result<(), PersonaError> {
        let binding = self
            .bindings
            .iter_mut()
            .find(|b| b.entity_id == *entity_id)
            .ok_or(PersonaError::NotFound)?;
        if binding.owner_entity != *owner {
            return Err(PersonaError::Denied);
        }
        binding.enabled = false;
        Ok(())
    }

    pub fn handle(
        &mut self,
        runtime: &Runtime,
        entity_id: &[u8; 16],
        query: FileQuery<'_>,
        package: Option<&PackageView<'_>>,
        grants: &[Grant],
        now: u64,
    ) -> Result<FileReply, PersonaError> {
        let entity = runtime
            .entities
            .iter()
            .find(|e| e.id == *entity_id)
            .ok_or(PersonaError::NotFound)?;
        if entity.kind != Kind::PrismaFile {
            return Err(PersonaError::Denied);
        }
        if entity.life == Life::Revoked {
            return Err(PersonaError::Revoked);
        }
        if entity.life != Life::Awake && entity.life != Life::Executing {
            return Ok(reply(ReplyCode::BadState, b"sleeping"));
        }
        let index = self
            .bindings
            .iter()
            .position(|b| b.entity_id == *entity_id)
            .ok_or(PersonaError::NotFound)?;
        if !self.bindings[index].enabled {
            return Ok(reply(ReplyCode::Disabled, b"file-subject-disabled"));
        }

        let result = match query {
            FileQuery::DescribeSelf => {
                if !self.bindings[index].rules.describe || entity.capabilities & CAP_DESCRIBE == 0 {
                    return Ok(reply(ReplyCode::Denied, b"describe-denied"));
                }
                Ok(reply(
                    ReplyCode::Ok,
                    &describe_bytes(&self.bindings[index], entity),
                ))
            }
            FileQuery::AnswerPartitions => Ok(reply(ReplyCode::Ok, b"public,private,restricted")),
            FileQuery::Provide {
                partition,
                name,
                as_subject,
            } => {
                if !self.bindings[index].rules.provide || entity.capabilities & CAP_EXECUTE == 0 {
                    return Ok(reply(ReplyCode::Denied, b"provide-denied"));
                }
                if !allows(
                    grants,
                    entity_id,
                    entity_id,
                    partition,
                    Op::Execute as u8,
                    now,
                ) {
                    return Ok(reply(ReplyCode::Denied, b"partition-denied"));
                }
                let package = package.ok_or(PersonaError::NotFound)?;
                let part = partition_name(partition)?;
                match portable::read_named(
                    package.container,
                    package.password,
                    as_subject,
                    part,
                    name,
                    package.policy,
                    package.auth,
                ) {
                    Ok(body) => {
                        if body.len() > self.bindings[index].rules.max_reply {
                            return Ok(reply(ReplyCode::Denied, b"too-large"));
                        }
                        Ok(reply(ReplyCode::Ok, &body))
                    }
                    Err(prisma_core::Error::Denied) | Err(prisma_core::Error::NotFound) => {
                        Ok(reply(ReplyCode::Denied, b"provide-failed"))
                    }
                    Err(_) => Err(PersonaError::Integrity),
                }
            }
            FileQuery::Integrity {
                partition,
                name,
                as_subject,
            } => {
                if !self.bindings[index].rules.integrity {
                    return Ok(reply(ReplyCode::Denied, b"integrity-denied"));
                }
                if !allows(
                    grants,
                    entity_id,
                    entity_id,
                    partition,
                    Op::Execute as u8,
                    now,
                ) {
                    return Ok(reply(ReplyCode::Denied, b"partition-denied"));
                }
                let package = package.ok_or(PersonaError::NotFound)?;
                let part = partition_name(partition)?;
                match portable::read_named(
                    package.container,
                    package.password,
                    as_subject,
                    part,
                    name,
                    package.policy,
                    package.auth,
                ) {
                    Ok(body) => {
                        let hash = object::content_hash(&body);
                        let mut out = Vec::with_capacity(32 + 16);
                        out.extend_from_slice(&self.bindings[index].object_id);
                        out.extend_from_slice(&hash);
                        Ok(reply(ReplyCode::Ok, &out))
                    }
                    Err(prisma_core::Error::Denied) => Ok(reply(ReplyCode::Denied, b"integrity-denied")),
                    Err(_) => Err(PersonaError::Integrity),
                }
            }
            FileQuery::AuthRequest {
                from,
                partition,
                action,
            } => {
                if !self.bindings[index].rules.receive_auth_request {
                    return Ok(reply(ReplyCode::Denied, b"auth-request-denied"));
                }
                // File subject records the request; it does not self-elevate.
                let mut out = Vec::new();
                out.extend_from_slice(b"auth-req:");
                out.extend_from_slice(&from);
                out.push(partition);
                out.push(action);
                out.extend_from_slice(b":pending-owner");
                Ok(reply(ReplyCode::Ok, &out))
            }
            FileQuery::ProposeIntent { reason, body } => {
                if !self.bindings[index].rules.propose {
                    return Ok(reply(ReplyCode::Denied, b"propose-denied"));
                }
                if reason.len() > 4096 || body.len() > self.bindings[index].rules.max_reply {
                    return Ok(reply(ReplyCode::Denied, b"too-large"));
                }
                // Intent only — applying edits requires Prisma WRITE / SPECTRUM approve.
                let mut out = Vec::new();
                out.extend_from_slice(b"proposal-intent:");
                out.extend_from_slice(reason.as_bytes());
                out.push(0);
                out.extend_from_slice(&object::content_hash(body));
                Ok(reply(ReplyCode::Ok, &out))
            }
        };

        if let Ok(ref ok) = result {
            if ok.code == ReplyCode::Ok {
                self.bindings[index].interaction_count =
                    self.bindings[index].interaction_count.saturating_add(1);
            }
        }
        result
    }
}

fn describe_bytes(binding: &FileBinding, entity: &Entity) -> Vec<u8> {
    let mut out = Vec::new();
    out.extend_from_slice(b"persona-file\0");
    out.extend_from_slice(&binding.entity_id);
    out.extend_from_slice(&binding.object_id);
    out.extend_from_slice(&binding.container_id);
    out.push(entity.kind as u8);
    out.push(entity.life as u8);
    out.extend_from_slice(&entity.capabilities.to_le_bytes());
    out.extend_from_slice(&binding.interaction_count.to_le_bytes());
    out
}

fn partition_name(code: u8) -> Result<&'static str, PersonaError> {
    match code {
        PART_PUBLIC => Ok("public"),
        PART_PRIVATE => Ok("private"),
        PART_RESTRICTED => Ok("restricted"),
        _ => Err(PersonaError::Denied),
    }
}

fn reply(code: ReplyCode, body: &[u8]) -> FileReply {
    let mut hasher = Sha256::new();
    hasher.update([code as u8]);
    hasher.update(body);
    let dig = hasher.finalize();
    let mut evidence_hash = [0u8; 32];
    evidence_hash.copy_from_slice(&dig);
    FileReply {
        code,
        body: body.to_vec(),
        evidence_hash,
    }
}

pub fn refuse_code_execution() -> FileReply {
    reply(ReplyCode::Denied, b"code-execution-forbidden")
}

pub fn refuse_network_and_tools() -> FileReply {
    reply(ReplyCode::Denied, b"external-tools-forbidden")
}

pub fn refuse_finance() -> FileReply {
    reply(ReplyCode::Denied, b"finance-forbidden")
}

/// Helper to build a PrismaFile entity record (still added to the shared Runtime).
pub fn prisma_file_entity(id: [u8; 16], identity: [u8; 16], endpoint: u32) -> Entity {
    Entity {
        id,
        kind: Kind::PrismaFile,
        identity,
        life: Life::Dormant,
        authority_generation: 1,
        capabilities: CAP_DESCRIBE | CAP_EXECUTE,
        private_listing: true,
        endpoint,
    }
}

/// Encode a short label for directory listing without leaking private names.
pub fn public_label(binding: &FileBinding) -> String {
    if binding.enabled {
        String::from("prisma-file-enabled")
    } else {
        String::from("prisma-file-dormant")
    }
}
