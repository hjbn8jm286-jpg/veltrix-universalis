//! Independent file witness store (Host Implemented).
//!
//! Place the witness file on a path **outside** the container directory (ideally
//! another volume). Rolling back `.prsm`+`.auth`+`.hwm` together no longer
//! silently succeeds when this mark is ahead.
//!
//! This is **not** hardware anti-rollback. Same-volume co-rollback still loses.

use alloc::vec::Vec;

#[cfg(feature = "std")]
use std::fs;
#[cfg(feature = "std")]
use std::path::{Path, PathBuf};

use crate::error::{Error, Result};
use crate::highwater::HighWater;
use crate::seal;
use crate::trusted_anchor::{AnchorKind, AnchorState, Maturity, TrustedAnchor};

pub const STAGE: &str = "TRANSITUS-EXTERNAL-WITNESS";

/// File-backed independent monotonic witness.
pub struct FileWitness {
    pub path: alloc::string::String,
    pub mark: HighWater,
}

impl FileWitness {
    pub fn maturity() -> Maturity {
        Maturity::Implemented
    }

    pub fn kind() -> AnchorKind {
        AnchorKind::IndependentMonotonicWitness
    }

    #[cfg(feature = "std")]
    pub fn load(path: &Path, master: &[u8; 32], container_id: &[u8; 16]) -> Result<Self> {
        let bytes = fs::read(path).map_err(|_| Error::NotFound)?;
        let mark = HighWater::decode(&bytes, master, container_id)?;
        Ok(Self {
            path: path.display().to_string(),
            mark,
        })
    }

    #[cfg(feature = "std")]
    pub fn store(&self, master: &[u8; 32]) -> Result<()> {
        let bytes = self.mark.encode(master)?;
        let path = PathBuf::from(&self.path);
        crate::durable::write_durable(&path, &bytes, None)
    }
}

impl TrustedAnchor for FileWitness {
    fn kind(&self) -> AnchorKind {
        AnchorKind::IndependentMonotonicWitness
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

/// Probe platform hardware monotonic counter — honest MODEL_ONLY / unavailable.
pub fn probe_hardware_monotonic() -> Result<&'static str> {
    // No forged TPM claims on Darwin without live device acceptance.
    Err(Error::Unsupported("hardware monotonic MODEL_ONLY / unavailable"))
}

/// Encode a privacy-preserving witness digest (no plaintext body).
pub fn state_digest(container_mac: &[u8; 32], auth_generation: u64) -> Result<[u8; 32]> {
    let mut body = Vec::with_capacity(40);
    body.extend_from_slice(b"prisma-witness-v1");
    body.extend_from_slice(container_mac);
    body.extend_from_slice(&auth_generation.to_le_bytes());
    let mut key = [0u8; 32];
    // Domain-separated hash via HMAC with zero key material label — integrity of
    // public digest only; binding uses HighWater MAC with master when stored.
    let digest = seal::mac_key(&key, &body)?;
    seal::wipe(&mut key);
    Ok(digest)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hardware_probe_is_unavailable() {
        assert!(probe_hardware_monotonic().is_err());
    }

    #[test]
    fn independent_witness_maturity_is_implemented() {
        assert_eq!(FileWitness::maturity(), Maturity::Implemented);
        assert_eq!(FileWitness::kind(), AnchorKind::IndependentMonotonicWitness);
    }
}
