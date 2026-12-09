//! Trusted state anchor candidates (IMMORTALITAS P2C).
//!
//! Hardware paths are MODEL_ONLY until live platform evidence exists.
//! Ordinary keychain / encrypted key storage is **not** hardware anti-rollback.

use alloc::vec::Vec;

use crate::error::{Error, Result};
use crate::highwater::HighWater;

pub const STAGE: &str = "IMMORTALITAS-ANCHOR";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AnchorKind {
    LocalHighWater,
    IndependentMonotonicWitness,
    HardwareBackedMonotonic,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Maturity {
    Implemented,
    Design,
    ModelOnly,
}

impl AnchorKind {
    pub fn maturity(self) -> Maturity {
        match self {
            Self::LocalHighWater => Maturity::Implemented,
            // FileWitness (external path) is Host-Implemented; hardware remains MODEL_ONLY.
            Self::IndependentMonotonicWitness => Maturity::Implemented,
            Self::HardwareBackedMonotonic => Maturity::ModelOnly,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AnchorState {
    pub container_id: [u8; 16],
    pub generation: u64,
    pub auth_generation: u64,
    pub digest: [u8; 32],
}

/// Minimal independent witness request — no private body disclosure.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WitnessUpdate {
    pub container_id: [u8; 16],
    pub auth_generation: u64,
    pub state_digest: [u8; 32],
    pub previous_auth_generation: u64,
}

pub trait TrustedAnchor {
    fn kind(&self) -> AnchorKind;
    fn admits(&self, observed: &AnchorState) -> bool;
    fn ratchet(&mut self, observed: &AnchorState) -> Result<()>;
}

/// Adapter over existing local HighWater (Implemented).
pub struct LocalHighWaterAnchor {
    pub mark: HighWater,
}

impl TrustedAnchor for LocalHighWaterAnchor {
    fn kind(&self) -> AnchorKind {
        AnchorKind::LocalHighWater
    }
    fn admits(&self, observed: &AnchorState) -> bool {
        self.mark
            .admits(observed.generation, observed.auth_generation, &observed.digest)
    }
    fn ratchet(&mut self, observed: &AnchorState) -> Result<()> {
        self.mark = self.mark.ratchet(
            observed.generation,
            observed.auth_generation,
            observed.digest,
        );
        Ok(())
    }
}

/// DESIGN-only remote witness stub — does not network.
pub struct DesignWitnessAnchor {
    pub last: Option<WitnessUpdate>,
}

impl DesignWitnessAnchor {
    pub fn conditional_update(&mut self, req: WitnessUpdate) -> Result<()> {
        if let Some(prev) = &self.last {
            if req.container_id != prev.container_id {
                return Err(Error::Identity);
            }
            if req.previous_auth_generation != prev.auth_generation {
                return Err(Error::Conflict);
            }
            if req.auth_generation < prev.auth_generation {
                return Err(Error::Denied);
            }
        }
        self.last = Some(req);
        Ok(())
    }
}

/// MODEL_ONLY hardware counter — no TPM calls.
pub struct ModelHardwareAnchor {
    pub counter: u64,
    pub bound_device: [u8; 16],
}

impl ModelHardwareAnchor {
    pub fn bump(&mut self, device: &[u8; 16]) -> Result<u64> {
        if device != &self.bound_device {
            return Err(Error::Identity);
        }
        self.counter = self.counter.saturating_add(1);
        Ok(self.counter)
    }
}

pub fn encode_witness_update(req: &WitnessUpdate) -> Vec<u8> {
    let mut out = Vec::with_capacity(16 + 8 + 32 + 8);
    out.extend_from_slice(&req.container_id);
    out.extend_from_slice(&req.auth_generation.to_le_bytes());
    out.extend_from_slice(&req.state_digest);
    out.extend_from_slice(&req.previous_auth_generation.to_le_bytes());
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maturity_labels() {
        assert_eq!(
            AnchorKind::HardwareBackedMonotonic.maturity(),
            Maturity::ModelOnly
        );
        assert_eq!(
            AnchorKind::IndependentMonotonicWitness.maturity(),
            Maturity::Implemented
        );
        assert_eq!(AnchorKind::LocalHighWater.maturity(), Maturity::Implemented);
    }

    #[test]
    fn design_witness_monotonic() {
        let mut w = DesignWitnessAnchor { last: None };
        let id = [1u8; 16];
        w.conditional_update(WitnessUpdate {
            container_id: id,
            auth_generation: 2,
            state_digest: [9u8; 32],
            previous_auth_generation: 0,
        })
        .unwrap();
        assert!(w
            .conditional_update(WitnessUpdate {
                container_id: id,
                auth_generation: 1,
                state_digest: [8u8; 32],
                previous_auth_generation: 2,
            })
            .is_err());
    }
}
