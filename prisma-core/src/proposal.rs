//! Edit proposals for SPECTRUM 0.0.3.
//!
//! Proposals never change formal object content until an authorized approver
//! applies them. Models cannot self-elevate to WRITE through this path.

use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use crate::error::{Error, Result};
use crate::object::{self, ContentHash, ObjectId, RevisionId};
use crate::pbe::{self, Value};

pub const MAX_REASON: usize = 4096;
pub const MAX_EVIDENCE: usize = 64 * 1024;
pub const MAX_PROPOSALS: usize = 1000;
pub const MAX_PROPOSED_BODY: usize = 1024 * 1024;

pub const STATUS_PENDING: &str = "pending";
pub const STATUS_APPROVED: &str = "approved";
pub const STATUS_REJECTED: &str = "rejected";
pub const STATUS_NEEDS_REVISION: &str = "needs_revision";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Proposal {
    pub id: ObjectId,
    pub proposer: String,
    pub partition: String,
    pub object_id: ObjectId,
    pub base_revision: RevisionId,
    pub proposed_body: Vec<u8>,
    pub content_hash: ContentHash,
    pub reason: String,
    pub evidence: Vec<u8>,
    pub status: String,
    pub signature: [u8; 64],
}

impl Proposal {
    pub fn encode(&self) -> Result<Value> {
        pbe::map(vec![
            ("base_revision", Value::Bytes(self.base_revision.to_vec())),
            ("body", Value::Bytes(self.proposed_body.clone())),
            ("evidence", Value::Bytes(self.evidence.clone())),
            ("hash", Value::Bytes(self.content_hash.to_vec())),
            ("id", Value::Bytes(self.id.to_vec())),
            ("object_id", Value::Bytes(self.object_id.to_vec())),
            ("partition", Value::Text(self.partition.clone())),
            ("proposer", Value::Text(self.proposer.clone())),
            ("reason", Value::Text(self.reason.clone())),
            ("signature", Value::Bytes(self.signature.to_vec())),
            ("status", Value::Text(self.status.clone())),
        ])
    }

    pub fn decode(value: &Value) -> Result<Self> {
        let map = match value {
            Value::Map(entries) => entries,
            _ => return Err(Error::BadLength),
        };
        let get = |key: &str| map.iter().find(|(k, _)| k == key).map(|(_, v)| v);
        Ok(Self {
            id: bytes16(get("id"))?,
            proposer: text(get("proposer"))?,
            partition: text(get("partition"))?,
            object_id: bytes16(get("object_id"))?,
            base_revision: bytes32(get("base_revision"))?,
            proposed_body: bytes(get("body"))?,
            content_hash: bytes32(get("hash"))?,
            reason: text(get("reason"))?,
            evidence: bytes(get("evidence"))?,
            status: text(get("status"))?,
            signature: bytes64(get("signature"))?,
        })
    }

    pub fn validate_limits(&self) -> Result<()> {
        if self.proposer.is_empty() || self.proposer.len() > 64 {
            return Err(Error::Identity);
        }
        if self.reason.len() > MAX_REASON || self.evidence.len() > MAX_EVIDENCE {
            return Err(Error::TooLarge);
        }
        if self.proposed_body.len() > MAX_PROPOSED_BODY {
            return Err(Error::TooLarge);
        }
        if object::content_hash(&self.proposed_body) != self.content_hash {
            return Err(Error::Integrity);
        }
        match self.status.as_str() {
            STATUS_PENDING | STATUS_APPROVED | STATUS_REJECTED | STATUS_NEEDS_REVISION => Ok(()),
            _ => Err(Error::Unsupported("proposal status")),
        }
    }
}

/// Bytes signed for a proposal (excludes signature field).
pub fn proposal_sign_input(proposal: &Proposal) -> Result<Vec<u8>> {
    let mut unsigned = proposal.clone();
    unsigned.signature = [0u8; 64];
    let value = unsigned.encode()?;
    pbe::encode(&value)
}

fn text(value: Option<&Value>) -> Result<String> {
    match value {
        Some(Value::Text(s)) => Ok(s.clone()),
        _ => Err(Error::BadLength),
    }
}

fn bytes(value: Option<&Value>) -> Result<Vec<u8>> {
    match value {
        Some(Value::Bytes(b)) => Ok(b.clone()),
        _ => Err(Error::BadLength),
    }
}

fn bytes16(value: Option<&Value>) -> Result<[u8; 16]> {
    match value {
        Some(Value::Bytes(b)) if b.len() == 16 => {
            let mut a = [0u8; 16];
            a.copy_from_slice(b);
            Ok(a)
        }
        _ => Err(Error::BadLength),
    }
}

fn bytes32(value: Option<&Value>) -> Result<[u8; 32]> {
    match value {
        Some(Value::Bytes(b)) if b.len() == 32 => {
            let mut a = [0u8; 32];
            a.copy_from_slice(b);
            Ok(a)
        }
        _ => Err(Error::BadLength),
    }
}

fn bytes64(value: Option<&Value>) -> Result<[u8; 64]> {
    match value {
        Some(Value::Bytes(b)) if b.len() == 64 => {
            let mut a = [0u8; 64];
            a.copy_from_slice(b);
            Ok(a)
        }
        _ => Err(Error::BadLength),
    }
}
