//! Candidate A — Fixed Sovereign Partitions (exactly five crypto partitions).

use alloc::string::String;
use alloc::vec::Vec;

use crate::error::{Error, Result};
use crate::pbe::{self, Value};
use crate::wire_v2::{codec, Architecture, MAGIC_V2, VERSION_CANDIDATE};

pub const PARTITION_COUNT: usize = 5;
pub const PARTITION_IDS: [&str; 5] = ["alpha", "beta", "gamma", "delta", "epsilon"];

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FixedHeader {
    pub architecture: Architecture,
    pub generation: u64,
    pub container_id: [u8; 16],
    /// One sealed blob per fixed partition (opaque to this codec layer).
    pub sealed_partitions: [Vec<u8>; 5],
}

impl FixedHeader {
    pub fn encode(&self) -> Result<Vec<u8>> {
        let mut parts = Vec::new();
        for (i, blob) in self.sealed_partitions.iter().enumerate() {
            parts.push(pbe::map(vec![
                ("id", Value::Text(String::from(PARTITION_IDS[i]))),
                ("sealed", Value::Bytes(blob.clone())),
            ])?);
        }
        let body = pbe::map(vec![
            ("arch", Value::Text(String::from(self.architecture.as_str()))),
            ("container_id", Value::Bytes(self.container_id.to_vec())),
            ("generation", Value::Uint(self.generation)),
            ("partitions", Value::Array(parts)),
        ])?;
        let encoded = pbe::encode(&body)?;
        codec::frame(MAGIC_V2, VERSION_CANDIDATE, &encoded)
    }

    pub fn decode(bytes: &[u8]) -> Result<Self> {
        let payload = codec::unframe(bytes)?;
        let value = pbe::decode_exact(&payload)?;
        let arch = match codec::text(&value, "arch")?.as_str() {
            "A-fixed-five" => Architecture::FixedSovereignPartitions,
            _ => return Err(Error::Unsupported("candidate A arch")),
        };
        let generation = codec::uint(&value, "generation")?;
        let container_id = codec::bytes16(&value, "container_id")?;
        let Value::Array(items) = codec::field(&value, "partitions")? else {
            return Err(Error::BadLength);
        };
        if items.len() != PARTITION_COUNT {
            return Err(Error::BadLength);
        }
        let mut sealed_partitions: [Vec<u8>; 5] = Default::default();
        for (i, item) in items.iter().enumerate() {
            let id = codec::text(item, "id")?;
            if id != PARTITION_IDS[i] {
                return Err(Error::Identity);
            }
            sealed_partitions[i] = codec::bytes(item, "sealed")?;
        }
        Ok(Self {
            architecture: arch,
            generation,
            container_id,
            sealed_partitions,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip_fixed_five() {
        let h = FixedHeader {
            architecture: Architecture::FixedSovereignPartitions,
            generation: 3,
            container_id: [9u8; 16],
            sealed_partitions: [
                b"a".to_vec(),
                b"b".to_vec(),
                b"c".to_vec(),
                b"d".to_vec(),
                b"e".to_vec(),
            ],
        };
        let bytes = h.encode().unwrap();
        let back = FixedHeader::decode(&bytes).unwrap();
        assert_eq!(back, h);
    }

    #[test]
    fn rejects_wrong_count() {
        let h = FixedHeader {
            architecture: Architecture::FixedSovereignPartitions,
            generation: 1,
            container_id: [1u8; 16],
            sealed_partitions: Default::default(),
        };
        let mut bytes = h.encode().unwrap();
        // corrupt by truncating — decode should fail
        bytes.truncate(10);
        assert!(FixedHeader::decode(&bytes).is_err());
        let _ = h;
    }
}
