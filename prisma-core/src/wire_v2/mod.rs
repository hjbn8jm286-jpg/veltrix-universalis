//! Wire v2 research candidates (IMMORTALITAS P2A).
//!
//! Isolated from production Wire v1 (`PRSM` / `WIRE_VERSION=1`). Nothing here
//! replaces Genesis containers. Unknown versions must reject.

#![allow(dead_code)]

pub mod candidate_a;
pub mod candidate_b;
pub mod candidate_c;
pub mod codec;
pub mod fuzz;

use crate::error::{Error, Result};

pub const STAGE: &str = "IMMORTALITAS-WIRE-V2";
pub const STAGE_VERSION: &str = "0.1.0-research";

/// Research magic — distinct from production `PRSM`.
pub const MAGIC_V2: &[u8; 4] = b"PRV2";
pub const VERSION_CANDIDATE: u16 = 2;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Architecture {
    /// Fixed five cryptographic partitions.
    FixedSovereignPartitions,
    /// Versioned extensible partition table.
    ExtensiblePartitionTable,
    /// Layered sovereign envelope over v1-compatible core.
    LayeredSovereignEnvelope,
}

/// CONDITIONAL research default (CONCORDIA/TRANSITUS). Not a production crowning.
/// Production remains Wire v1 until VERITAS + founder promote a standard.
pub const SELECTED_RESEARCH_DEFAULT: Architecture = Architecture::ExtensiblePartitionTable;

impl Architecture {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::FixedSovereignPartitions => "A-fixed-five",
            Self::ExtensiblePartitionTable => "B-extensible-table",
            Self::LayeredSovereignEnvelope => "C-layered-envelope",
        }
    }
}

/// Reject production and unknown magics for v2 research parsers.
pub fn require_v2_magic(bytes: &[u8]) -> Result<()> {
    if bytes.len() < 6 {
        return Err(Error::Truncated);
    }
    if &bytes[0..4] != MAGIC_V2 {
        return Err(Error::Unsupported("wire v2 magic"));
    }
    let ver = u16::from_le_bytes([bytes[4], bytes[5]]);
    if ver != VERSION_CANDIDATE {
        return Err(Error::Unsupported("wire v2 version"));
    }
    Ok(())
}

/// Production v1 readers must not accept research magic.
pub fn reject_v2_as_v1(bytes: &[u8]) -> Result<()> {
    if bytes.len() >= 4 && &bytes[0..4] == MAGIC_V2 {
        return Err(Error::Unsupported("research wire v2 not production"));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn magic_gate() {
        let mut buf = Vec::from(&MAGIC_V2[..]);
        buf.extend_from_slice(&VERSION_CANDIDATE.to_le_bytes());
        buf.extend_from_slice(&[0u8; 8]);
        require_v2_magic(&buf).unwrap();
        assert!(require_v2_magic(b"PRSM\x01\x00").is_err());
        reject_v2_as_v1(&buf).unwrap_err();
    }
}
