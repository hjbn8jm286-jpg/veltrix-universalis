//! CIRCULATIO 0.0.6 — controlled circulation helpers.
//!
//! Independent local open must not require Bridge. This module defines an
//! incremental chunk transfer manifest that preserves object identity and
//! partition boundaries. Cross-compile success is not claimed as runtime proof.

use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use crate::chunk::{ChunkManifest, DEFAULT_CHUNK_SIZE};
use crate::error::{Error, Result};
use crate::object::{self, ContentHash, ObjectId, RevisionId};
use crate::pbe::{self, Value};

pub const STAGE: &str = "CIRCULATIO";
pub const STAGE_VERSION: &str = "0.0.6";

pub const TRANSFER_VERSION: u16 = 1;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TransferManifest {
    pub object_id: ObjectId,
    pub revision_id: RevisionId,
    pub content_hash: ContentHash,
    pub partition: String,
    pub chunk_size: u32,
    pub total_len: u64,
    pub chunk_hashes: Vec<[u8; 32]>,
}

impl TransferManifest {
    pub fn from_payload(
        object_id: ObjectId,
        revision_id: RevisionId,
        partition: &str,
        payload: &[u8],
        chunk_size: usize,
    ) -> Result<Self> {
        let manifest = ChunkManifest::split(payload, chunk_size)?;
        Ok(Self {
            object_id,
            revision_id,
            content_hash: object::content_hash(payload),
            partition: String::from(partition),
            chunk_size: manifest.chunk_size,
            total_len: manifest.total_len,
            chunk_hashes: manifest.chunks.iter().map(|c| c.hash).collect(),
        })
    }

    pub fn encode(&self) -> Result<Vec<u8>> {
        let mut hashes = Vec::new();
        for hash in &self.chunk_hashes {
            hashes.push(Value::Bytes(hash.to_vec()));
        }
        let value = pbe::map(vec![
            ("chunk_hashes", Value::Array(hashes)),
            ("chunk_size", Value::Uint(u64::from(self.chunk_size))),
            ("content_hash", Value::Bytes(self.content_hash.to_vec())),
            ("object_id", Value::Bytes(self.object_id.to_vec())),
            ("partition", Value::Text(self.partition.clone())),
            ("revision_id", Value::Bytes(self.revision_id.to_vec())),
            ("total_len", Value::Uint(self.total_len)),
            ("v", Value::Uint(u64::from(TRANSFER_VERSION))),
        ])?;
        pbe::encode(&value)
    }

    pub fn decode(bytes: &[u8]) -> Result<Self> {
        let value = pbe::decode_exact(bytes)?;
        let map = match value {
            Value::Map(entries) => entries,
            _ => return Err(Error::BadLength),
        };
        let get = |key: &str| map.iter().find(|(k, _)| k == key).map(|(_, v)| v);
        match get("v") {
            Some(Value::Uint(v)) if *v == u64::from(TRANSFER_VERSION) => {}
            Some(Value::Uint(_)) => return Err(Error::Unsupported("transfer version")),
            _ => return Err(Error::BadLength),
        }
        let chunk_hashes = match get("chunk_hashes") {
            Some(Value::Array(items)) => {
                let mut out = Vec::new();
                for item in items {
                    match item {
                        Value::Bytes(b) if b.len() == 32 => {
                            let mut a = [0u8; 32];
                            a.copy_from_slice(b);
                            out.push(a);
                        }
                        _ => return Err(Error::BadLength),
                    }
                }
                out
            }
            _ => return Err(Error::BadLength),
        };
        Ok(Self {
            object_id: bytes16(get("object_id"))?,
            revision_id: bytes32(get("revision_id"))?,
            content_hash: bytes32(get("content_hash"))?,
            partition: text(get("partition"))?,
            chunk_size: match get("chunk_size") {
                Some(Value::Uint(n)) if *n <= u64::from(u32::MAX) => *n as u32,
                _ => return Err(Error::BadLength),
            },
            total_len: match get("total_len") {
                Some(Value::Uint(n)) => *n,
                _ => return Err(Error::BadLength),
            },
            chunk_hashes,
        })
    }

    pub fn verify_chunk(&self, index: usize, data: &[u8]) -> Result<()> {
        let expected = self.chunk_hashes.get(index).ok_or(Error::NotFound)?;
        if object::content_hash(data) != *expected {
            return Err(Error::Integrity);
        }
        if data.len() as u64 > u64::from(self.chunk_size) {
            return Err(Error::TooLarge);
        }
        Ok(())
    }
}

pub fn default_chunk_size() -> usize {
    DEFAULT_CHUNK_SIZE
}

/// Platforms targeted for semantic parity. Listing is not a runtime proof.
pub fn target_platforms() -> &'static [&'static str] {
    &["macos", "windows", "linux", "vos"]
}

pub fn local_open_requires_bridge() -> bool {
    false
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
