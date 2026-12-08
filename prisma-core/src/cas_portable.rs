//! Self-contained CAS portable package (IMMORTALITAS P2B).
//!
//! External CAS dependency must remain explicit: package includes required
//! sealed chunks + manifest + container/auth materials supplied by caller.

use alloc::string::String;
use alloc::vec::Vec;

use crate::chunk_store::SealedCasManifest;
use crate::error::{Error, Result};
use crate::object;
use crate::pbe::{self, Value};

pub const PACKAGE_MAGIC: &[u8; 4] = b"PRCP";
pub const PACKAGE_VERSION: u16 = 1;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PortableChunk {
    pub hash: [u8; 32],
    pub sealed: Vec<u8>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PortablePackage {
    pub container_id: [u8; 16],
    pub partition: String,
    pub object_name: String,
    pub manifest: SealedCasManifest,
    pub chunks: Vec<PortableChunk>,
}

impl PortablePackage {
    pub fn encode(&self) -> Result<Vec<u8>> {
        self.validate()?;
        let mut chunk_vals = Vec::new();
        for c in &self.chunks {
            chunk_vals.push(pbe::map(vec![
                ("hash", Value::Bytes(c.hash.to_vec())),
                ("sealed", Value::Bytes(c.sealed.clone())),
            ])?);
        }
        let man = self.manifest.encode()?;
        let body = pbe::map(vec![
            ("chunks", Value::Array(chunk_vals)),
            ("container_id", Value::Bytes(self.container_id.to_vec())),
            ("manifest", Value::Bytes(man)),
            ("object_name", Value::Text(self.object_name.clone())),
            ("partition", Value::Text(self.partition.clone())),
            ("v", Value::Uint(u64::from(PACKAGE_VERSION))),
        ])?;
        let encoded = pbe::encode(&body)?;
        let mut out = Vec::with_capacity(6 + encoded.len());
        out.extend_from_slice(PACKAGE_MAGIC);
        out.extend_from_slice(&PACKAGE_VERSION.to_le_bytes());
        out.extend_from_slice(&encoded);
        Ok(out)
    }

    pub fn decode(bytes: &[u8]) -> Result<Self> {
        if bytes.len() < 6 || &bytes[0..4] != PACKAGE_MAGIC {
            return Err(Error::Unsupported("portable package magic"));
        }
        let ver = u16::from_le_bytes([bytes[4], bytes[5]]);
        if ver != PACKAGE_VERSION {
            return Err(Error::Unsupported("portable package version"));
        }
        let value = pbe::decode_exact(&bytes[6..])?;
        match field_uint(&value, "v")? {
            n if n == u64::from(PACKAGE_VERSION) => {}
            _ => return Err(Error::Unsupported("portable package body version")),
        }
        let manifest = SealedCasManifest::decode(&field_bytes(&value, "manifest")?)?;
        let Value::Array(items) = field(&value, "chunks")? else {
            return Err(Error::BadLength);
        };
        let mut chunks = Vec::new();
        for item in items {
            let hash = field_bytes32(item, "hash")?;
            let sealed = field_bytes(item, "sealed")?;
            if object::content_hash(&sealed) != hash {
                return Err(Error::Integrity);
            }
            chunks.push(PortableChunk { hash, sealed });
        }
        let pkg = Self {
            container_id: field_bytes16(&value, "container_id")?,
            partition: field_text(&value, "partition")?,
            object_name: field_text(&value, "object_name")?,
            manifest,
            chunks,
        };
        pkg.validate()?;
        Ok(pkg)
    }

    pub fn validate(&self) -> Result<()> {
        if self.partition.is_empty() || self.object_name.is_empty() {
            return Err(Error::BadLength);
        }
        if self.chunks.len() != self.manifest.sealed_chunk_hashes.len() {
            return Err(Error::Integrity);
        }
        for (i, h) in self.manifest.sealed_chunk_hashes.iter().enumerate() {
            if &self.chunks[i].hash != h {
                return Err(Error::Integrity);
            }
            if object::content_hash(&self.chunks[i].sealed) != *h {
                return Err(Error::Integrity);
            }
        }
        Ok(())
    }

    /// Missing referenced chunk → reject (no silent complete file).
    pub fn require_complete(&self) -> Result<()> {
        self.validate()
    }
}

fn field<'a>(value: &'a Value, key: &str) -> Result<&'a Value> {
    let Value::Map(entries) = value else {
        return Err(Error::BadLength);
    };
    entries
        .iter()
        .find(|(k, _)| k == key)
        .map(|(_, v)| v)
        .ok_or(Error::NotFound)
}
fn field_text(value: &Value, key: &str) -> Result<String> {
    match field(value, key)? {
        Value::Text(s) => Ok(s.clone()),
        _ => Err(Error::BadLength),
    }
}
fn field_uint(value: &Value, key: &str) -> Result<u64> {
    match field(value, key)? {
        Value::Uint(n) => Ok(*n),
        _ => Err(Error::BadLength),
    }
}
fn field_bytes(value: &Value, key: &str) -> Result<Vec<u8>> {
    match field(value, key)? {
        Value::Bytes(b) => Ok(b.clone()),
        _ => Err(Error::BadLength),
    }
}
fn field_bytes16(value: &Value, key: &str) -> Result<[u8; 16]> {
    let b = field_bytes(value, key)?;
    if b.len() != 16 {
        return Err(Error::BadLength);
    }
    let mut a = [0u8; 16];
    a.copy_from_slice(&b);
    Ok(a)
}
fn field_bytes32(value: &Value, key: &str) -> Result<[u8; 32]> {
    let b = field_bytes(value, key)?;
    if b.len() != 32 {
        return Err(Error::BadLength);
    }
    let mut a = [0u8; 32];
    a.copy_from_slice(&b);
    Ok(a)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::chunk_store::SealedCasManifest;

    #[test]
    fn package_round_trip_and_missing_chunk() {
        let man = SealedCasManifest {
            chunk_size: 64,
            total_len: 3,
            content_hash: object::content_hash(b"abc"),
            sealed_chunk_hashes: vec![[1u8; 32]],
            aead: "xchacha20poly1305".into(),
        };
        let sealed = {
            let s = vec![0u8; 40];
            // Make content hash match declared hash for test: compute real hash.
            let h = object::content_hash(&s);
            let mut man = man.clone();
            man.sealed_chunk_hashes = vec![h];
            let pkg = PortablePackage {
                container_id: [9u8; 16],
                partition: "private".into(),
                object_name: "x.bin".into(),
                manifest: man,
                chunks: vec![PortableChunk {
                    hash: h,
                    sealed: s.clone(),
                }],
            };
            let bytes = pkg.encode().unwrap();
            let back = PortablePackage::decode(&bytes).unwrap();
            assert_eq!(back.object_name, "x.bin");
            // Drop chunk → integrity
            let mut bad = back.clone();
            bad.chunks.clear();
            assert!(bad.validate().is_err());
            s
        };
        let _ = sealed;
    }
}
