//! Host multi-file commit journal (TRANSITUS full-resolve).
//!
//! Closes crash windows between `.prsm` / `.auth` / `.hwm` by staging authenticated
//! sidecar payloads before publishing. Does **not** defeat intentional rollback of
//! the entire directory (see external witness / I-DUAL-LIMIT).

use alloc::vec::Vec;

use crate::error::{Error, Result};
use crate::seal;

pub const JOURNAL_MAGIC: &[u8; 4] = b"PRTJ";
pub const JOURNAL_VERSION: u16 = 1;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Stage {
    Prepared = 1,
    PrsmDone = 2,
    AuthDone = 3,
    Committed = 4,
}

impl Stage {
    fn from_u8(v: u8) -> Result<Self> {
        match v {
            1 => Ok(Self::Prepared),
            2 => Ok(Self::PrsmDone),
            3 => Ok(Self::AuthDone),
            4 => Ok(Self::Committed),
            _ => Err(Error::Integrity),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CommitJournal {
    pub container_id: [u8; 16],
    pub generation: u64,
    pub auth_generation: u64,
    pub container_mac: [u8; 32],
    pub auth_bytes: Vec<u8>,
    pub hwm_bytes: Vec<u8>,
    pub stage: Stage,
}

impl CommitJournal {
    pub fn encode(&self, master: &[u8; 32]) -> Result<Vec<u8>> {
        let mut key = seal::auth_key(master)?;
        let mut body = Vec::new();
        body.extend_from_slice(JOURNAL_MAGIC);
        body.extend_from_slice(&JOURNAL_VERSION.to_le_bytes());
        body.push(self.stage as u8);
        body.extend_from_slice(&self.container_id);
        body.extend_from_slice(&self.generation.to_le_bytes());
        body.extend_from_slice(&self.auth_generation.to_le_bytes());
        body.extend_from_slice(&self.container_mac);
        body.extend_from_slice(&(self.auth_bytes.len() as u32).to_le_bytes());
        body.extend_from_slice(&self.auth_bytes);
        body.extend_from_slice(&(self.hwm_bytes.len() as u32).to_le_bytes());
        body.extend_from_slice(&self.hwm_bytes);
        let tag = seal::mac_key(&key, &body)?;
        seal::wipe(&mut key);
        body.extend_from_slice(&tag);
        Ok(body)
    }

    pub fn decode(bytes: &[u8], master: &[u8; 32], container_id: &[u8; 16]) -> Result<Self> {
        if bytes.len() < 4 + 2 + 1 + 16 + 8 + 8 + 32 + 4 + 4 + 32 {
            return Err(Error::Truncated);
        }
        if &bytes[0..4] != JOURNAL_MAGIC {
            return Err(Error::Unsupported("commit journal magic"));
        }
        let version = u16::from_le_bytes([bytes[4], bytes[5]]);
        if version != JOURNAL_VERSION {
            return Err(Error::Unsupported("commit journal version"));
        }
        let (body, tag) = bytes.split_at(bytes.len() - 32);
        let mut key = seal::auth_key(master)?;
        let checked = seal::check_mac_key(&key, body, tag);
        seal::wipe(&mut key);
        checked?;
        let stage = Stage::from_u8(body[6])?;
        if &body[7..23] != container_id {
            return Err(Error::Identity);
        }
        let generation = u64::from_le_bytes(body[23..31].try_into().unwrap());
        let auth_generation = u64::from_le_bytes(body[31..39].try_into().unwrap());
        let mut container_mac = [0u8; 32];
        container_mac.copy_from_slice(&body[39..71]);
        let auth_len = u32::from_le_bytes(body[71..75].try_into().unwrap()) as usize;
        let auth_start: usize = 75;
        let auth_end = auth_start
            .checked_add(auth_len)
            .ok_or(Error::TooLarge)?;
        if auth_end + 4 > body.len() {
            return Err(Error::Truncated);
        }
        let auth_bytes = body[auth_start..auth_end].to_vec();
        let hwm_len = u32::from_le_bytes(body[auth_end..auth_end + 4].try_into().unwrap()) as usize;
        let hwm_start = auth_end + 4;
        let hwm_end = hwm_start.checked_add(hwm_len).ok_or(Error::TooLarge)?;
        if hwm_end != body.len() {
            return Err(Error::BadLength);
        }
        let hwm_bytes = body[hwm_start..hwm_end].to_vec();
        Ok(Self {
            container_id: *container_id,
            generation,
            auth_generation,
            container_mac,
            auth_bytes,
            hwm_bytes,
            stage,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn journal_round_trip() {
        let master = [9u8; 32];
        let j = CommitJournal {
            container_id: [1u8; 16],
            generation: 3,
            auth_generation: 4,
            container_mac: [2u8; 32],
            auth_bytes: b"auth".to_vec(),
            hwm_bytes: b"hwm".to_vec(),
            stage: Stage::Prepared,
        };
        let bytes = j.encode(&master).unwrap();
        let back = CommitJournal::decode(&bytes, &master, &[1u8; 16]).unwrap();
        assert_eq!(back, j);
    }
}
