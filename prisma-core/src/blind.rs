//! Prisma Blind Write — SPECTRUM 0.0.3.
//!
//! APPEND may submit a new revision without receiving prior plaintext. APPEND
//! never upgrades to WRITE/GRANT/ADMIN through this module.

use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use crate::error::{Error, Result};
use crate::object::{self, ContentHash, ObjectId, RevisionId};
use crate::pbe::{self, Value};

pub const MAX_BLIND_BODY: usize = 1024 * 1024;
pub const MAX_BLIND_LOG: usize = 10_000;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BlindReceipt {
    pub subject: String,
    pub partition: String,
    pub object_id: ObjectId,
    pub parent_revision: RevisionId,
    pub revision_id: RevisionId,
    pub content_hash: ContentHash,
    pub signature: [u8; 64],
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BlindLogEntry {
    pub subject: String,
    pub partition: String,
    pub object_id: ObjectId,
    pub parent_revision: RevisionId,
    pub content_hash: ContentHash,
}

impl BlindLogEntry {
    pub fn encode(&self) -> Result<Value> {
        pbe::map(vec![
            ("hash", Value::Bytes(self.content_hash.to_vec())),
            ("object_id", Value::Bytes(self.object_id.to_vec())),
            ("parent", Value::Bytes(self.parent_revision.to_vec())),
            ("partition", Value::Text(self.partition.clone())),
            ("subject", Value::Text(self.subject.clone())),
        ])
    }

    pub fn decode(value: &Value) -> Result<Self> {
        let map = match value {
            Value::Map(entries) => entries,
            _ => return Err(Error::BadLength),
        };
        let get = |key: &str| map.iter().find(|(k, _)| k == key).map(|(_, v)| v);
        Ok(Self {
            subject: text(get("subject"))?,
            partition: text(get("partition"))?,
            object_id: bytes16(get("object_id"))?,
            parent_revision: bytes32(get("parent"))?,
            content_hash: bytes32(get("hash"))?,
        })
    }
}

impl BlindReceipt {
    pub fn encode(&self) -> Result<Value> {
        pbe::map(vec![
            ("hash", Value::Bytes(self.content_hash.to_vec())),
            ("object_id", Value::Bytes(self.object_id.to_vec())),
            ("parent", Value::Bytes(self.parent_revision.to_vec())),
            ("partition", Value::Text(self.partition.clone())),
            ("revision", Value::Bytes(self.revision_id.to_vec())),
            ("signature", Value::Bytes(self.signature.to_vec())),
            ("subject", Value::Text(self.subject.clone())),
        ])
    }
}

pub fn receipt_sign_input(
    subject: &str,
    partition: &str,
    object_id: &ObjectId,
    parent: &RevisionId,
    revision: &RevisionId,
    hash: &ContentHash,
) -> Vec<u8> {
    let mut out = Vec::new();
    out.extend_from_slice(b"prisma-blind-v1\0");
    out.extend_from_slice(subject.as_bytes());
    out.push(0);
    out.extend_from_slice(partition.as_bytes());
    out.push(0);
    out.extend_from_slice(object_id);
    out.extend_from_slice(parent);
    out.extend_from_slice(revision);
    out.extend_from_slice(hash);
    out
}

pub fn reject_duplicate(log: &[BlindLogEntry], entry: &BlindLogEntry) -> Result<()> {
    if log.iter().any(|old| {
        old.subject == entry.subject
            && old.partition == entry.partition
            && old.object_id == entry.object_id
            && old.parent_revision == entry.parent_revision
            && old.content_hash == entry.content_hash
    }) {
        Err(Error::Conflict)
    } else {
        Ok(())
    }
}

pub fn validate_blind_body(bytes: &[u8]) -> Result<()> {
    if bytes.is_empty() {
        return Err(Error::BadLength);
    }
    if bytes.len() > MAX_BLIND_BODY {
        return Err(Error::TooLarge);
    }
    let _ = object::content_hash(bytes);
    Ok(())
}

fn text(value: Option<&Value>) -> Result<String> {
    match value {
        Some(Value::Text(s)) => Ok(s.clone()),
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
