//! Authorization witness shared by `Container` and `portable`.
//!
//! PRAU v1: HMAC over container id, generation, and revocations.
//! PRAU v2 (MAXIMA S3-A PairSeal): also binds the container file HMAC so
//! asymmetric rollback (replace only `.prsm` or only `.auth`) fails open.
//!
//! Replacing **both** files with an older consistent pair is still not detected
//! by PairSeal alone — see [`crate::highwater`] (S3-B) and
//! `docs/MAXIMA-SHORTFALL-UPGRADE.md`.

use alloc::string::String;
use alloc::vec::Vec;

use crate::access::Grant;
use crate::error::{Error, Result};
use crate::seal;

pub const STAGE: &str = "MAXIMA-PAIR-SEAL";
pub const WITNESS_V1: u16 = 1;
pub const WITNESS_V2: u16 = 2;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Revocation {
    pub subject: String,
    pub partition: String,
    pub rights: u32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DecodedAuth {
    pub version: u16,
    pub generation: u64,
    pub revocations: Vec<Revocation>,
    /// Present for v2. All-zero means unbound (legacy portable / transitional).
    pub container_mac: [u8; 32],
    /// Container `generation` observed when this auth was written (v2).
    pub bound_generation: u64,
}

pub fn encode(
    master: &[u8; 32],
    container_id: &[u8; 16],
    generation: u64,
    revocations: &[Revocation],
) -> Result<Vec<u8>> {
    encode_pair(master, container_id, generation, revocations, None, 0)
}

/// PairSeal encode. When `container_mac` is `Some`, writes PRAU v2.
pub fn encode_pair(
    master: &[u8; 32],
    container_id: &[u8; 16],
    generation: u64,
    revocations: &[Revocation],
    container_mac: Option<&[u8; 32]>,
    bound_generation: u64,
) -> Result<Vec<u8>> {
    let mut key = seal::auth_key(master)?;
    let mut body = Vec::new();
    body.extend_from_slice(b"PRAU");
    let version = if container_mac.is_some() {
        WITNESS_V2
    } else {
        WITNESS_V1
    };
    body.extend_from_slice(&version.to_le_bytes());
    body.extend_from_slice(container_id);
    body.extend_from_slice(&generation.to_le_bytes());
    if let Some(mac) = container_mac {
        body.extend_from_slice(mac);
        body.extend_from_slice(&bound_generation.to_le_bytes());
    }
    body.extend_from_slice(&(revocations.len() as u32).to_le_bytes());
    for rev in revocations {
        push_str(&mut body, &rev.subject)?;
        push_str(&mut body, &rev.partition)?;
        body.extend_from_slice(&rev.rights.to_le_bytes());
    }
    let tag = seal::mac_key(&key, &body)?;
    seal::wipe(&mut key);
    body.extend_from_slice(&tag);
    Ok(body)
}

pub fn decode(bytes: &[u8], master: &[u8; 32], container_id: &[u8; 16]) -> Result<(u64, Vec<Revocation>)> {
    let decoded = decode_full(bytes, master, container_id)?;
    Ok((decoded.generation, decoded.revocations))
}

pub fn decode_full(bytes: &[u8], master: &[u8; 32], container_id: &[u8; 16]) -> Result<DecodedAuth> {
    if bytes.len() < 4 + 2 + 16 + 8 + 4 + 32 || &bytes[0..4] != b"PRAU" {
        return Err(Error::Integrity);
    }
    let version = u16::from_le_bytes([bytes[4], bytes[5]]);
    if version != WITNESS_V1 && version != WITNESS_V2 {
        return Err(Error::Unsupported("auth witness version"));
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
    let (container_mac, bound_generation, mut cursor) = if version == WITNESS_V2 {
        if body.len() < 30 + 32 + 8 + 4 {
            return Err(Error::Truncated);
        }
        let mut mac = [0u8; 32];
        mac.copy_from_slice(&body[30..62]);
        let bound = u64::from_le_bytes(body[62..70].try_into().unwrap());
        (mac, bound, 70usize)
    } else {
        ([0u8; 32], 0u64, 30usize)
    };
    if cursor + 4 > body.len() {
        return Err(Error::Truncated);
    }
    let count = u32::from_le_bytes(body[cursor..cursor + 4].try_into().unwrap()) as usize;
    cursor += 4;
    let mut revocations = Vec::new();
    for _ in 0..count {
        let (subject, next) = take_str(body, cursor)?;
        let (partition, next) = take_str(body, next)?;
        if next + 4 > body.len() {
            return Err(Error::Truncated);
        }
        let rights = u32::from_le_bytes(body[next..next + 4].try_into().unwrap());
        cursor = next + 4;
        revocations.push(Revocation {
            subject,
            partition,
            rights,
        });
    }
    Ok(DecodedAuth {
        version,
        generation,
        revocations,
        container_mac,
        bound_generation,
    })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PairCheck {
    /// MAC binds or witness unbound (v1 / zero mac).
    BoundOk,
    /// Container bytes older than auth (bak recovery). Apply auth; rebind on save.
    AuthForward,
    /// Fresh container with stale auth — must deny (revocations would be lost).
    StaleAuth,
}

/// I-PAIR / I-ASYM with auth-forward recovery exception (MAXIMA S3-A refined).
///
/// - BoundOk: mac matches (or unbound compat)
/// - AuthForward: mac mismatch and container `generation` < auth.bound_generation
/// - StaleAuth: mac mismatch and container generation > auth.bound_generation
pub fn pair_check(
    decoded: &DecodedAuth,
    container_mac: &[u8; 32],
    container_generation: u64,
) -> PairCheck {
    if decoded.version < WITNESS_V2 || decoded.container_mac == [0u8; 32] {
        return PairCheck::BoundOk;
    }
    if &decoded.container_mac == container_mac {
        return PairCheck::BoundOk;
    }
    if container_generation < decoded.bound_generation {
        PairCheck::AuthForward
    } else if container_generation > decoded.bound_generation {
        PairCheck::StaleAuth
    } else {
        // Same generation, different mac — treat as integrity failure.
        PairCheck::StaleAuth
    }
}

/// I-PAIR / I-ASYM check. Unbound v1 or zero mac skips (compat).
pub fn pair_matches(decoded: &DecodedAuth, container_mac: &[u8; 32]) -> bool {
    matches!(
        pair_check(decoded, container_mac, decoded.bound_generation),
        PairCheck::BoundOk
    )
}

pub fn restrict(grants: &mut [Grant], revocations: &[Revocation]) {
    for rev in revocations {
        if let Some(grant) = grants
            .iter_mut()
            .find(|grant| grant.subject == rev.subject && grant.partition == rev.partition)
        {
            if grant.rights & crate::access::ADMIN == 0 {
                grant.rights &= !rev.rights;
            }
        }
    }
}

fn push_str(out: &mut Vec<u8>, value: &str) -> Result<()> {
    if value.len() > 64 {
        return Err(Error::BadLength);
    }
    out.push(value.len() as u8);
    out.extend_from_slice(value.as_bytes());
    Ok(())
}

fn take_str(bytes: &[u8], at: usize) -> Result<(String, usize)> {
    if at >= bytes.len() {
        return Err(Error::Truncated);
    }
    let len = bytes[at] as usize;
    let start = at + 1;
    let end = start + len;
    if end > bytes.len() {
        return Err(Error::Truncated);
    }
    let text = core::str::from_utf8(&bytes[start..end]).map_err(|_| Error::BadUtf8)?;
    Ok((String::from(text), end))
}
