//! AUTONOMIA 0.0.5 — owner-delegated dynamic authorization.
//!
//! Final permission decisions are deterministic. Model suggestions are advisory
//! only and never become grants by themselves. File subjects cannot raise the
//! owner ceiling or mint unrestricted permanent partition keys.

use alloc::string::String;
use alloc::vec::Vec;

use crate::entity::{allows, Grant, PersonaError};
use crate::file_subject::FileBinding;
use crate::protocol::Op;

pub const STAGE: &str = "AUTONOMIA";
pub const STAGE_VERSION: &str = "0.0.5";

pub const MAX_TOPIC: usize = 128;
pub const MAX_TASK: usize = 128;
pub const MAX_ACTIVE_GRANTS: usize = 1024;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GrantKind {
    /// Long-lived until revoked.
    Standing = 1,
    /// Expires at `not_after`.
    Timed = 2,
    /// Bound to a topic label.
    Topic = 3,
    /// Bound to a task id label.
    Task = 4,
    /// Consumed after one successful use.
    SingleUse = 5,
    /// Requires an environment tag match.
    Conditional = 6,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OwnerDelegation {
    pub owner: [u8; 16],
    pub file_entity: [u8; 16],
    pub container_id: [u8; 16],
    /// Partitions the file subject may ever grant (bit mask: bit0 public…).
    pub partition_mask: u8,
    /// Actions the file subject may grant (Op discriminants as bits).
    pub action_mask: u32,
    pub max_not_after: u64,
    pub allow_standing: bool,
    pub allow_single_use: bool,
    pub require_topic_or_task: bool,
    pub generation: u64,
    pub revoked: bool,
}

impl OwnerDelegation {
    pub fn allows_partition(&self, partition: u8) -> bool {
        if partition == 0 || partition > 7 {
            return false;
        }
        self.partition_mask & (1 << (partition - 1)) != 0
    }

    pub fn allows_action(&self, action: u8) -> bool {
        if action == 0 || action > 31 {
            return false;
        }
        self.action_mask & (1 << (action - 1)) != 0
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AuthRequest {
    pub requester: [u8; 16],
    pub file_entity: [u8; 16],
    pub container_id: [u8; 16],
    pub partition: u8,
    pub action: u8,
    pub kind: GrantKind,
    pub not_after: u64,
    pub topic: String,
    pub task: String,
    pub env_tag: String,
    pub generation: u64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ModelSuggestion {
    pub approve: bool,
    pub note: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Decision {
    Grant,
    Deny,
    NeedsOwner,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DecisionRecord {
    pub decision: Decision,
    pub reason: &'static str,
    pub used_suggestion: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IssuedGrant {
    pub grant: Grant,
    pub kind: GrantKind,
    pub topic: String,
    pub task: String,
    pub env_tag: String,
    pub single_use_remaining: bool,
    pub delegation_generation: u64,
}

#[derive(Clone, Debug, Default)]
pub struct AutonomiaEngine {
    pub delegations: Vec<OwnerDelegation>,
    pub issued: Vec<IssuedGrant>,
    pub env_tag: String,
    pub current_topic: String,
    pub current_task: String,
}

impl AutonomiaEngine {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn set_environment(&mut self, env_tag: &str, topic: &str, task: &str) {
        self.env_tag = String::from(env_tag);
        self.current_topic = String::from(topic);
        self.current_task = String::from(task);
    }

    pub fn delegate(&mut self, delegation: OwnerDelegation) -> Result<(), PersonaError> {
        if delegation.revoked {
            return Err(PersonaError::Denied);
        }
        if self
            .delegations
            .iter()
            .any(|d| d.file_entity == delegation.file_entity && !d.revoked)
        {
            return Err(PersonaError::Conflict);
        }
        // Never encode "all partitions forever with all actions" as a silent default.
        if delegation.partition_mask == 0 || delegation.action_mask == 0 {
            return Err(PersonaError::Denied);
        }
        self.delegations.push(delegation);
        Ok(())
    }

    pub fn revoke_delegation(&mut self, owner: &[u8; 16], file_entity: &[u8; 16]) -> Result<(), PersonaError> {
        let d = self
            .delegations
            .iter_mut()
            .find(|d| d.file_entity == *file_entity && !d.revoked)
            .ok_or(PersonaError::NotFound)?;
        if d.owner != *owner {
            return Err(PersonaError::Denied);
        }
        d.revoked = true;
        for issued in &mut self.issued {
            if issued.grant.target == *file_entity {
                issued.grant.revoked = true;
                issued.single_use_remaining = false;
            }
        }
        Ok(())
    }

    /// Deterministic final decision. `suggestion` cannot override a Deny/NeedsOwner
    /// forced by policy; it may only confirm an already allowable Grant.
    pub fn decide(
        &self,
        binding: &FileBinding,
        request: &AuthRequest,
        now: u64,
        suggestion: Option<&ModelSuggestion>,
    ) -> DecisionRecord {
        if !binding.enabled || binding.entity_id != request.file_entity {
            return DecisionRecord {
                decision: Decision::Deny,
                reason: "file-subject-disabled",
                used_suggestion: false,
            };
        }
        if binding.container_id != request.container_id {
            return DecisionRecord {
                decision: Decision::Deny,
                reason: "container-mismatch",
                used_suggestion: false,
            };
        }
        let Some(delegation) = self
            .delegations
            .iter()
            .find(|d| d.file_entity == request.file_entity && !d.revoked)
        else {
            return DecisionRecord {
                decision: Decision::NeedsOwner,
                reason: "no-delegation",
                used_suggestion: false,
            };
        };
        if request.generation != delegation.generation {
            return DecisionRecord {
                decision: Decision::Deny,
                reason: "stale-generation",
                used_suggestion: false,
            };
        }
        if !delegation.allows_partition(request.partition) {
            return DecisionRecord {
                decision: Decision::Deny,
                reason: "partition-outside-ceiling",
                used_suggestion: false,
            };
        }
        if !delegation.allows_action(request.action) {
            return DecisionRecord {
                decision: Decision::Deny,
                reason: "action-outside-ceiling",
                used_suggestion: false,
            };
        }
        // Refuse permanent key release patterns: standing + private/restricted + execute
        // without topic/task when policy requires binding context.
        if request.kind == GrantKind::Standing && !delegation.allow_standing {
            return DecisionRecord {
                decision: Decision::Deny,
                reason: "standing-forbidden",
                used_suggestion: false,
            };
        }
        if request.kind == GrantKind::SingleUse && !delegation.allow_single_use {
            return DecisionRecord {
                decision: Decision::Deny,
                reason: "single-use-forbidden",
                used_suggestion: false,
            };
        }
        if request.not_after > delegation.max_not_after || request.not_after < now {
            return DecisionRecord {
                decision: Decision::Deny,
                reason: "expiry-outside-ceiling",
                used_suggestion: false,
            };
        }
        if request.topic.len() > MAX_TOPIC || request.task.len() > MAX_TASK {
            return DecisionRecord {
                decision: Decision::Deny,
                reason: "label-too-large",
                used_suggestion: false,
            };
        }
        if delegation.require_topic_or_task
            && request.topic.is_empty()
            && request.task.is_empty()
            && request.kind != GrantKind::SingleUse
        {
            return DecisionRecord {
                decision: Decision::NeedsOwner,
                reason: "topic-or-task-required",
                used_suggestion: false,
            };
        }
        if request.kind == GrantKind::Topic && (request.topic.is_empty() || request.topic != self.current_topic)
        {
            return DecisionRecord {
                decision: Decision::Deny,
                reason: "topic-mismatch",
                used_suggestion: false,
            };
        }
        if request.kind == GrantKind::Task && (request.task.is_empty() || request.task != self.current_task) {
            return DecisionRecord {
                decision: Decision::Deny,
                reason: "task-mismatch",
                used_suggestion: false,
            };
        }
        if request.kind == GrantKind::Conditional
            && (request.env_tag.is_empty() || request.env_tag != self.env_tag)
        {
            return DecisionRecord {
                decision: Decision::Deny,
                reason: "env-mismatch",
                used_suggestion: false,
            };
        }
        // Malicious / empty requester.
        if request.requester == [0u8; 16] {
            return DecisionRecord {
                decision: Decision::Deny,
                reason: "identity-unauthenticated",
                used_suggestion: false,
            };
        }
        // Sensitive standing grant on non-public partition needs owner.
        if request.kind == GrantKind::Standing && request.partition != 1 {
            return DecisionRecord {
                decision: Decision::NeedsOwner,
                reason: "standing-nonpublic-needs-owner",
                used_suggestion: false,
            };
        }
        if self.issued.len() >= MAX_ACTIVE_GRANTS {
            return DecisionRecord {
                decision: Decision::Deny,
                reason: "grant-capacity",
                used_suggestion: false,
            };
        }

        let mut decision = Decision::Grant;
        let mut reason = "within-delegation";
        let mut used_suggestion = false;
        if let Some(s) = suggestion {
            used_suggestion = true;
            if !s.approve {
                // Suggestion may urge deny; policy already passed, still honor deny advice
                // for sensitive ops by escalating to owner rather than auto-granting.
                decision = Decision::NeedsOwner;
                reason = "model-suggested-deny";
            }
        }
        DecisionRecord {
            decision,
            reason,
            used_suggestion,
        }
    }

    pub fn apply(
        &mut self,
        binding: &FileBinding,
        request: &AuthRequest,
        now: u64,
        suggestion: Option<&ModelSuggestion>,
    ) -> Result<DecisionRecord, PersonaError> {
        let record = self.decide(binding, request, now, suggestion);
        if record.decision != Decision::Grant {
            return Ok(record);
        }
        let issued = IssuedGrant {
            grant: Grant {
                subject: request.requester,
                target: request.file_entity,
                partition: request.partition,
                action: request.action,
                generation: request.generation,
                not_after: request.not_after,
                revoked: false,
            },
            kind: request.kind,
            topic: request.topic.clone(),
            task: request.task.clone(),
            env_tag: request.env_tag.clone(),
            single_use_remaining: request.kind == GrantKind::SingleUse,
            delegation_generation: request.generation,
        };
        self.issued.push(issued);
        Ok(record)
    }

    pub fn revoke_issued(
        &mut self,
        actor: &[u8; 16],
        subject: &[u8; 16],
        file_entity: &[u8; 16],
        partition: u8,
        action: u8,
        owner: &[u8; 16],
    ) -> Result<usize, PersonaError> {
        let is_owner = actor == owner;
        let is_file = actor == file_entity;
        if !is_owner && !is_file {
            return Err(PersonaError::Denied);
        }
        let mut count = 0;
        for issued in &mut self.issued {
            if issued.grant.subject == *subject
                && issued.grant.target == *file_entity
                && issued.grant.partition == partition
                && issued.grant.action == action
                && !issued.grant.revoked
            {
                issued.grant.revoked = true;
                issued.single_use_remaining = false;
                count += 1;
            }
        }
        if count == 0 {
            Err(PersonaError::NotFound)
        } else {
            Ok(count)
        }
    }

    pub fn expire_due(&mut self, now: u64) -> usize {
        let mut count = 0;
        for issued in &mut self.issued {
            if !issued.grant.revoked && issued.grant.not_after < now {
                issued.grant.revoked = true;
                issued.single_use_remaining = false;
                count += 1;
            }
        }
        count
    }

    pub fn consume_single_use(
        &mut self,
        subject: &[u8; 16],
        file_entity: &[u8; 16],
        partition: u8,
        action: u8,
        now: u64,
    ) -> Result<(), PersonaError> {
        let issued = self
            .issued
            .iter_mut()
            .find(|g| {
                !g.grant.revoked
                    && g.grant.subject == *subject
                    && g.grant.target == *file_entity
                    && g.grant.partition == partition
                    && g.grant.action == action
                    && g.grant.not_after >= now
                    && g.kind == GrantKind::SingleUse
                    && g.single_use_remaining
            })
            .ok_or(PersonaError::NotFound)?;
        issued.single_use_remaining = false;
        issued.grant.revoked = true;
        Ok(())
    }

    pub fn effective_grants(&self) -> Vec<Grant> {
        self.issued
            .iter()
            .filter(|g| !g.grant.revoked)
            .map(|g| g.grant.clone())
            .collect()
    }

    pub fn is_allowed(
        &self,
        subject: &[u8; 16],
        file_entity: &[u8; 16],
        partition: u8,
        action: u8,
        now: u64,
    ) -> bool {
        let grants = self.effective_grants();
        allows(&grants, subject, file_entity, partition, action, now)
    }
}

/// Advisory helper — never call `apply` based only on this without `decide`.
pub fn advisory_from_heuristic(request: &AuthRequest) -> ModelSuggestion {
    let approve = request.partition == 1 && request.action == Op::Execute as u8;
    ModelSuggestion {
        approve,
        note: if approve {
            String::from("heuristic-public-execute")
        } else {
            String::from("heuristic-needs-review")
        },
    }
}

pub fn disclosure_limits() -> &'static str {
    "disclosed-plaintext-cannot-be-recalled; offline-copies-not-guaranteed-deleted; key-rotation-protects-future-only; no-generic-fhe"
}
