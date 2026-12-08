//! Local high-water mark (MAXIMA S3-B) against paired container+.auth rollback.
//!
//! File: `<container>.prsm.hwm` (or `<path>.hwm` beside the container path).
//! Deleting the hwm file **disables** this layer — PairSeal alone remains.
//! This is not a TPM/Hub ledger (S3-C); see docs/MAXIMA-SHORTFALL-UPGRADE.md.

use alloc::vec::Vec;

use crate::error::{Error, Result};
use crate::seal;

pub const STAGE: &str = "MAXIMA-HIGHWATER";
pub const HWM_VERSION: u16 = 1;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HighWater {
    pub container_id: [u8; 16],
    pub generation: u64,
    pub auth_generation: u64,
    pub container_mac: [u8; 32],
}

impl HighWater {
    pub fn encode(&self, master: &[u8; 32]) -> Result<Vec<u8>> {
        let mut key = seal::auth_key(master)?;
        let mut body = Vec::new();
        body.extend_from_slice(b"PRHW");
        body.extend_from_slice(&HWM_VERSION.to_le_bytes());
        body.extend_from_slice(&self.container_id);
        body.extend_from_slice(&self.generation.to_le_bytes());
        body.extend_from_slice(&self.auth_generation.to_le_bytes());
        body.extend_from_slice(&self.container_mac);
        let tag = seal::mac_key(&key, &body)?;
        seal::wipe(&mut key);
        body.extend_from_slice(&tag);
        Ok(body)
    }

    pub fn decode(bytes: &[u8], master: &[u8; 32], container_id: &[u8; 16]) -> Result<Self> {
        if bytes.len() < 4 + 2 + 16 + 8 + 8 + 32 + 32 || &bytes[0..4] != b"PRHW" {
            return Err(Error::Integrity);
        }
        let version = u16::from_le_bytes([bytes[4], bytes[5]]);
        if version != HWM_VERSION {
            return Err(Error::Unsupported("highwater version"));
        }
        let mut key = seal::auth_key(master)?;
        let (body, tag) = bytes.split_at(bytes.len() - 32);
        let checked = seal::check_mac_key(&key, body, tag);
        seal::wipe(&mut key);
        checked?;
        if &body[6..22] != container_id {
            return Err(Error::Integrity);
        }
        let generation = u64::from_le_bytes(body[22..30].try_into().unwrap());
        let auth_generation = u64::from_le_bytes(body[30..38].try_into().unwrap());
        let mut container_mac = [0u8; 32];
        container_mac.copy_from_slice(&body[38..70]);
        Ok(Self {
            container_id: *container_id,
            generation,
            auth_generation,
            container_mac,
        })
    }

    /// I-HWM: observed state must not be strictly behind a trusted mark.
    pub fn admits(&self, generation: u64, auth_generation: u64, container_mac: &[u8; 32]) -> bool {
        self.admits_ex(generation, auth_generation, container_mac, false)
    }

    /// When `auth_forward`, an older container body under a current auth is allowed
    /// (Custodia bak recovery). Paired old container+auth still fails because
    /// `auth_generation` lags the mark.
    pub fn admits_ex(
        &self,
        generation: u64,
        auth_generation: u64,
        container_mac: &[u8; 32],
        auth_forward: bool,
    ) -> bool {
        if auth_forward && auth_generation >= self.auth_generation {
            return true;
        }
        if generation < self.generation {
            return false;
        }
        if generation == self.generation && auth_generation < self.auth_generation {
            return false;
        }
        if generation == self.generation
            && auth_generation == self.auth_generation
            && container_mac != &self.container_mac
        {
            return false;
        }
        true
    }

    pub fn ratchet(
        &self,
        generation: u64,
        auth_generation: u64,
        container_mac: [u8; 32],
    ) -> Self {
        if generation > self.generation
            || (generation == self.generation && auth_generation > self.auth_generation)
            || (generation == self.generation
                && auth_generation == self.auth_generation
                && container_mac != self.container_mac)
        {
            Self {
                container_id: self.container_id,
                generation,
                auth_generation,
                container_mac,
            }
        } else {
            *self
        }
    }
}
