//! Candidate B — Extensible Partition Table.

use alloc::string::String;
use alloc::vec::Vec;

use crate::error::{Error, Result};
use crate::pbe::{self, Value};
use crate::wire_v2::{codec, Architecture, MAGIC_V2, VERSION_CANDIDATE};

pub const MAX_PARTITIONS: usize = 64;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PartitionEntry {
    pub id: String,
    pub key_id: [u8; 16],
    pub policy_flags: u32,
    pub sealed: Vec<u8>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExtensibleHeader {
    pub architecture: Architecture,
    pub generation: u64,
    pub container_id: [u8; 16],
    pub table_version: u16,
    pub partitions: Vec<PartitionEntry>,
}

impl ExtensibleHeader {
    pub fn encode(&self) -> Result<Vec<u8>> {
        if self.partitions.is_empty() || self.partitions.len() > MAX_PARTITIONS {
            return Err(Error::BadLength);
        }
        let mut seen = Vec::new();
        let mut parts = Vec::new();
        for p in &self.partitions {
            if p.id.is_empty() || p.id.len() > 64 || p.id.contains('\0') {
                return Err(Error::BadLength);
            }
            if seen.iter().any(|s| s == &p.id) {
                return Err(Error::Conflict);
            }
            seen.push(p.id.clone());
            parts.push(pbe::map(vec![
                ("id", Value::Text(p.id.clone())),
                ("key_id", Value::Bytes(p.key_id.to_vec())),
                ("policy", Value::Uint(u64::from(p.policy_flags))),
                ("sealed", Value::Bytes(p.sealed.clone())),
            ])?);
        }
        let body = pbe::map(vec![
            ("arch", Value::Text(String::from(self.architecture.as_str()))),
            ("container_id", Value::Bytes(self.container_id.to_vec())),
            ("generation", Value::Uint(self.generation)),
            ("table_version", Value::Uint(u64::from(self.table_version))),
            ("partitions", Value::Array(parts)),
        ])?;
        codec::frame(MAGIC_V2, VERSION_CANDIDATE, &pbe::encode(&body)?)
    }

    pub fn decode(bytes: &[u8]) -> Result<Self> {
        let payload = codec::unframe(bytes)?;
        let value = pbe::decode_exact(&payload)?;
        let arch = match codec::text(&value, "arch")?.as_str() {
            "B-extensible-table" => Architecture::ExtensiblePartitionTable,
            _ => return Err(Error::Unsupported("candidate B arch")),
        };
        let Value::Array(items) = codec::field(&value, "partitions")? else {
            return Err(Error::BadLength);
        };
        if items.is_empty() || items.len() > MAX_PARTITIONS {
            return Err(Error::BadLength);
        }
        let mut partitions = Vec::new();
        let mut seen = Vec::new();
        for item in items {
            let id = codec::text(item, "id")?;
            if seen.iter().any(|s| s == &id) {
                return Err(Error::Conflict);
            }
            seen.push(id.clone());
            let key_id = codec::bytes16(item, "key_id")?;
            let policy_flags = codec::uint(item, "policy")? as u32;
            let sealed = codec::bytes(item, "sealed")?;
            partitions.push(PartitionEntry {
                id,
                key_id,
                policy_flags,
                sealed,
            });
        }
        Ok(Self {
            architecture: arch,
            generation: codec::uint(&value, "generation")?,
            container_id: codec::bytes16(&value, "container_id")?,
            table_version: codec::uint(&value, "table_version")? as u16,
            partitions,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip_extensible() {
        let h = ExtensibleHeader {
            architecture: Architecture::ExtensiblePartitionTable,
            generation: 2,
            container_id: [2u8; 16],
            table_version: 1,
            partitions: vec![
                PartitionEntry {
                    id: "public".into(),
                    key_id: [1u8; 16],
                    policy_flags: 1,
                    sealed: b"p".to_vec(),
                },
                PartitionEntry {
                    id: "private".into(),
                    key_id: [2u8; 16],
                    policy_flags: 2,
                    sealed: b"q".to_vec(),
                },
            ],
        };
        let bytes = h.encode().unwrap();
        assert_eq!(ExtensibleHeader::decode(&bytes).unwrap(), h);
    }

    #[test]
    fn duplicate_id_rejected() {
        let h = ExtensibleHeader {
            architecture: Architecture::ExtensiblePartitionTable,
            generation: 1,
            container_id: [0u8; 16],
            table_version: 1,
            partitions: vec![
                PartitionEntry {
                    id: "x".into(),
                    key_id: [0u8; 16],
                    policy_flags: 0,
                    sealed: vec![],
                },
                PartitionEntry {
                    id: "x".into(),
                    key_id: [1u8; 16],
                    policy_flags: 0,
                    sealed: vec![],
                },
            ],
        };
        assert_eq!(h.encode().err(), Some(Error::Conflict));
    }
}
