//! Large-object chunk index for CORPUS 0.0.2.
//!
//! Chunked objects keep wire version 1. The logical payload content hash covers
//! the reassembled bytes. The record body stores only the chunk manifest (PBE).
//! Partition isolation is preserved: chunks never cross partitions.

use alloc::vec;
use alloc::vec::Vec;

use sha2::{Digest, Sha256};

use crate::error::{Error, Result};
use crate::object;
use crate::pbe::{self, Value};

/// Default chunk size chosen for CORPUS 0.0.2 after local micro-benchmarks on
/// synthetic payloads (encode+hash cost vs number of AEAD units). Not a promise
/// of global optimality; hosts may pass an explicit size in range.
pub const DEFAULT_CHUNK_SIZE: usize = 256 * 1024;

/// Auto-chunk threshold: at or above this size, `put` may store `kind=chunked`.
pub const AUTO_CHUNK_THRESHOLD: usize = DEFAULT_CHUNK_SIZE;

pub const MIN_CHUNK_SIZE: usize = 4 * 1024;
pub const MAX_CHUNK_SIZE: usize = 1024 * 1024;

pub const KIND_CHUNKED: &str = "chunked";
pub const TYPE_CHUNKED: &str = "file.chunked";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Chunk {
    pub index: u32,
    pub hash: [u8; 32],
    pub data: Vec<u8>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChunkManifest {
    pub chunk_size: u32,
    pub total_len: u64,
    pub chunks: Vec<Chunk>,
}

impl ChunkManifest {
    pub fn split(payload: &[u8], chunk_size: usize) -> Result<Self> {
        validate_chunk_size(chunk_size)?;
        if payload.len() > pbe::MAX_BYTES {
            return Err(Error::TooLarge);
        }
        let mut chunks = Vec::new();
        let mut offset = 0usize;
        let mut index = 0u32;
        while offset < payload.len() {
            let end = core::cmp::min(offset + chunk_size, payload.len());
            let slice = &payload[offset..end];
            if index == u32::MAX {
                return Err(Error::Overflow);
            }
            chunks.push(Chunk {
                index,
                hash: object::content_hash(slice),
                data: slice.to_vec(),
            });
            offset = end;
            index += 1;
        }
        if chunks.len() > pbe::MAX_ITEMS {
            return Err(Error::TooLarge);
        }
        Ok(Self {
            chunk_size: chunk_size as u32,
            total_len: payload.len() as u64,
            chunks,
        })
    }

    pub fn assemble(&self) -> Result<Vec<u8>> {
        let mut out = Vec::with_capacity(self.total_len as usize);
        for (expected, chunk) in self.chunks.iter().enumerate() {
            if chunk.index as usize != expected {
                return Err(Error::BadLength);
            }
            if object::content_hash(&chunk.data) != chunk.hash {
                return Err(Error::Integrity);
            }
            out.extend_from_slice(&chunk.data);
        }
        if out.len() as u64 != self.total_len {
            return Err(Error::BadLength);
        }
        Ok(out)
    }

    /// Read one chunk by index without assembling the whole payload.
    pub fn read_chunk(&self, index: u32) -> Result<&[u8]> {
        let chunk = self
            .chunks
            .get(index as usize)
            .ok_or(Error::NotFound)?;
        if chunk.index != index {
            return Err(Error::BadLength);
        }
        if object::content_hash(&chunk.data) != chunk.hash {
            return Err(Error::Integrity);
        }
        Ok(&chunk.data)
    }

    pub fn encode(&self) -> Result<Vec<u8>> {
        let mut entries = Vec::with_capacity(self.chunks.len());
        for chunk in &self.chunks {
            entries.push(pbe::map(vec![
                ("data", Value::Bytes(chunk.data.clone())),
                ("hash", Value::Bytes(chunk.hash.to_vec())),
                ("index", Value::Uint(u64::from(chunk.index))),
            ])?);
        }
        let value = pbe::map(vec![
            ("chunk_size", Value::Uint(u64::from(self.chunk_size))),
            ("chunks", Value::Array(entries)),
            ("total_len", Value::Uint(self.total_len)),
            ("v", Value::Uint(1)),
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
        let version = match get("v") {
            Some(Value::Uint(1)) => 1u64,
            Some(Value::Uint(_)) => return Err(Error::Unsupported("chunk manifest version")),
            _ => return Err(Error::BadLength),
        };
        let _ = version;
        let chunk_size = match get("chunk_size") {
            Some(Value::Uint(n)) if *n <= u64::from(u32::MAX) => *n as u32,
            _ => return Err(Error::BadLength),
        };
        validate_chunk_size(chunk_size as usize)?;
        let total_len = match get("total_len") {
            Some(Value::Uint(n)) => *n,
            _ => return Err(Error::BadLength),
        };
        let items = match get("chunks") {
            Some(Value::Array(items)) => items,
            _ => return Err(Error::BadLength),
        };
        if items.len() > pbe::MAX_ITEMS {
            return Err(Error::TooLarge);
        }
        let mut chunks = Vec::with_capacity(items.len());
        for item in items {
            let entries = match item {
                Value::Map(entries) => entries,
                _ => return Err(Error::BadLength),
            };
            let getc = |key: &str| entries.iter().find(|(k, _)| k == key).map(|(_, v)| v);
            let index = match getc("index") {
                Some(Value::Uint(n)) if *n <= u64::from(u32::MAX) => *n as u32,
                _ => return Err(Error::BadLength),
            };
            let hash = match getc("hash") {
                Some(Value::Bytes(b)) if b.len() == 32 => {
                    let mut a = [0u8; 32];
                    a.copy_from_slice(b);
                    a
                }
                _ => return Err(Error::BadLength),
            };
            let data = match getc("data") {
                Some(Value::Bytes(b)) => b.clone(),
                _ => return Err(Error::BadLength),
            };
            if data.len() > chunk_size as usize {
                return Err(Error::TooLarge);
            }
            chunks.push(Chunk { index, hash, data });
        }
        Ok(Self {
            chunk_size,
            total_len,
            chunks,
        })
    }
}

pub fn validate_chunk_size(size: usize) -> Result<()> {
    if (MIN_CHUNK_SIZE..=MAX_CHUNK_SIZE).contains(&size) {
        Ok(())
    } else {
        Err(Error::Unsupported("chunk size"))
    }
}

pub fn should_auto_chunk(len: usize) -> bool {
    len >= AUTO_CHUNK_THRESHOLD
}

/// Integrity tag over the logical payload. Never treat a manifest hash as the
/// object content hash.
pub fn payload_hash(payload: &[u8]) -> [u8; 32] {
    object::content_hash(payload)
}

/// Domain-separated fingerprint for derived public indexes. Do not use this as
/// Object ID, Revision ID, or the stored content hash of private partitions.
pub fn public_fingerprint(domain: &[u8], payload: &[u8]) -> [u8; 32] {
    let mut hasher = Sha256::new();
    hasher.update(b"prisma-corpus-fingerprint-v1\0");
    hasher.update(domain);
    hasher.update(payload);
    let dig = hasher.finalize();
    let mut out = [0u8; 32];
    out.copy_from_slice(&dig);
    out
}
