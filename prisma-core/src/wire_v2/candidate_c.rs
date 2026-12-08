//! Candidate C — Layered Sovereign Envelope (v1-compatible core + outer layer).

use alloc::string::String;
use alloc::vec::Vec;

use crate::error::{Error, Result};
use crate::pbe::{self, Value};
use crate::wire_v2::{codec, Architecture, MAGIC_V2, VERSION_CANDIDATE};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LayeredEnvelope {
    pub architecture: Architecture,
    pub generation: u64,
    pub container_id: [u8; 16],
    /// Opaque production-v1-shaped inner bytes (not parsed here).
    pub inner_v1: Vec<u8>,
    /// Additional sealed layers (partition extensions).
    pub outer_layers: Vec<(String, Vec<u8>)>,
}

impl LayeredEnvelope {
    pub fn encode(&self) -> Result<Vec<u8>> {
        if self.inner_v1.is_empty() {
            return Err(Error::BadLength);
        }
        let mut layers = Vec::new();
        for (name, blob) in &self.outer_layers {
            if name.is_empty() || name.len() > 64 {
                return Err(Error::BadLength);
            }
            layers.push(pbe::map(vec![
                ("name", Value::Text(name.clone())),
                ("sealed", Value::Bytes(blob.clone())),
            ])?);
        }
        let body = pbe::map(vec![
            ("arch", Value::Text(String::from(self.architecture.as_str()))),
            ("container_id", Value::Bytes(self.container_id.to_vec())),
            ("generation", Value::Uint(self.generation)),
            ("inner_v1", Value::Bytes(self.inner_v1.clone())),
            ("layers", Value::Array(layers)),
        ])?;
        codec::frame(MAGIC_V2, VERSION_CANDIDATE, &pbe::encode(&body)?)
    }

    pub fn decode(bytes: &[u8]) -> Result<Self> {
        let payload = codec::unframe(bytes)?;
        let value = pbe::decode_exact(&payload)?;
        let arch = match codec::text(&value, "arch")?.as_str() {
            "C-layered-envelope" => Architecture::LayeredSovereignEnvelope,
            _ => return Err(Error::Unsupported("candidate C arch")),
        };
        let Value::Array(items) = codec::field(&value, "layers")? else {
            return Err(Error::BadLength);
        };
        let mut outer_layers = Vec::new();
        for item in items {
            outer_layers.push((codec::text(item, "name")?, codec::bytes(item, "sealed")?));
        }
        let inner_v1 = codec::bytes(&value, "inner_v1")?;
        if inner_v1.is_empty() {
            return Err(Error::BadLength);
        }
        Ok(Self {
            architecture: arch,
            generation: codec::uint(&value, "generation")?,
            container_id: codec::bytes16(&value, "container_id")?,
            inner_v1,
            outer_layers,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip_layered() {
        let e = LayeredEnvelope {
            architecture: Architecture::LayeredSovereignEnvelope,
            generation: 4,
            container_id: [4u8; 16],
            inner_v1: b"PRSM-inner-placeholder".to_vec(),
            outer_layers: vec![("ext1".into(), b"L1".to_vec())],
        };
        let bytes = e.encode().unwrap();
        assert_eq!(LayeredEnvelope::decode(&bytes).unwrap(), e);
    }
}
