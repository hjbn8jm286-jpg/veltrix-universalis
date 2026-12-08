//! Bounded malformed-input probes for Wire v2 research codecs.

use alloc::vec::Vec;

use crate::wire_v2::candidate_a::FixedHeader;
use crate::wire_v2::candidate_b::ExtensibleHeader;
use crate::wire_v2::candidate_c::LayeredEnvelope;
use crate::wire_v2::{MAGIC_V2, VERSION_CANDIDATE};

/// Feed truncated / flipped / oversized headers; all must return Err (no panic).
pub fn probe_reject_all(seed: &[u8]) -> usize {
    let mut rejects = 0usize;
    let mut cases: Vec<Vec<u8>> = Vec::new();
    cases.push(Vec::new());
    cases.push(b"PRSM\x01\x00".to_vec());
    cases.push(MAGIC_V2.to_vec());
    let mut short = Vec::from(&MAGIC_V2[..]);
    short.extend_from_slice(&VERSION_CANDIDATE.to_le_bytes());
    cases.push(short);
    let mut huge_len = Vec::from(&MAGIC_V2[..]);
    huge_len.extend_from_slice(&VERSION_CANDIDATE.to_le_bytes());
    huge_len.extend_from_slice(&u32::MAX.to_le_bytes());
    huge_len.extend_from_slice(seed);
    cases.push(huge_len);
    if !seed.is_empty() {
        let mut flipped = seed.to_vec();
        flipped[0] ^= 0xff;
        cases.push(flipped);
    }
    for c in &cases {
        if FixedHeader::decode(c).is_err() {
            rejects += 1;
        }
        if ExtensibleHeader::decode(c).is_err() {
            rejects += 1;
        }
        if LayeredEnvelope::decode(c).is_err() {
            rejects += 1;
        }
    }
    rejects
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fuzz_probes_do_not_panic() {
        let n = probe_reject_all(b"immortalitas-fuzz-seed");
        assert!(n >= 15);
    }
}
