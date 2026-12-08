//! CAS incremental update planning (IMMORTALITAS P2B).
//!
//! Reuses sealed chunks that still match; only rewrites changed windows.
//! Does not claim infinite compression or capacity.

use alloc::vec::Vec;

use crate::chunk_store::{seal_cas_chunk, ChunkStore, SealedCasManifest};
use crate::error::{Error, Result};
use crate::object;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IncrementalPlan {
    pub previous: SealedCasManifest,
    pub next: SealedCasManifest,
    pub rewritten_chunks: usize,
    pub reused_chunks: usize,
    pub bytes_rewritten: usize,
}

/// Build a new sealed manifest for `new_bytes`, reusing sealed hashes from
/// `previous` when the plaintext chunk window is unchanged.
pub fn plan_incremental_update<S: ChunkStore>(
    store: &mut S,
    key: &[u8; 32],
    partition: &str,
    previous: &SealedCasManifest,
    previous_plain: &[u8],
    new_bytes: &[u8],
    chunk_size: usize,
) -> Result<IncrementalPlan> {
    if previous.content_hash != object::content_hash(previous_plain)
        || previous.total_len != previous_plain.len() as u64
    {
        return Err(Error::Integrity);
    }
    crate::chunk::validate_chunk_size(chunk_size)?;
    if new_bytes.is_empty() {
        return Err(Error::BadLength);
    }
    let mut sealed_hashes = Vec::new();
    let mut rewritten = 0usize;
    let mut reused = 0usize;
    let mut bytes_rewritten = 0usize;
    let mut offset = 0usize;
    let mut old_offset = 0usize;
    let mut old_idx = 0usize;
    while offset < new_bytes.len() {
        let end = core::cmp::min(offset + chunk_size, new_bytes.len());
        let slice = &new_bytes[offset..end];
        let reuse = if old_idx < previous.sealed_chunk_hashes.len() {
            let old_end = core::cmp::min(old_offset + chunk_size, previous_plain.len());
            let old_slice = &previous_plain[old_offset..old_end];
            old_slice == slice
        } else {
            false
        };
        if reuse {
            sealed_hashes.push(previous.sealed_chunk_hashes[old_idx]);
            reused += 1;
        } else {
            let (hash, sealed) = seal_cas_chunk(key, partition, slice)?;
            store.put(&hash, &sealed)?;
            sealed_hashes.push(hash);
            rewritten += 1;
            bytes_rewritten += slice.len();
        }
        offset = end;
        if old_idx < previous.sealed_chunk_hashes.len() {
            old_offset = core::cmp::min(old_offset + chunk_size, previous_plain.len());
            old_idx += 1;
        }
    }
    let next = SealedCasManifest {
        chunk_size: chunk_size as u32,
        total_len: new_bytes.len() as u64,
        content_hash: object::content_hash(new_bytes),
        sealed_chunk_hashes: sealed_hashes,
        aead: previous.aead.clone(),
    };
    Ok(IncrementalPlan {
        previous: previous.clone(),
        next,
        rewritten_chunks: rewritten,
        reused_chunks: reused,
        bytes_rewritten,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::chunk_store::{seal_cas_chunk, MemoryChunkStore, SealedCasManifest};

    fn seal_all(key: &[u8; 32], part: &str, plain: &[u8], cs: usize) -> (SealedCasManifest, MemoryChunkStore) {
        let mut store = MemoryChunkStore::default();
        let mut hashes = Vec::new();
        let mut off = 0;
        while off < plain.len() {
            let end = core::cmp::min(off + cs, plain.len());
            let (h, sealed) = seal_cas_chunk(key, part, &plain[off..end]).unwrap();
            store.put(&h, &sealed).unwrap();
            hashes.push(h);
            off = end;
        }
        (
            SealedCasManifest {
                chunk_size: cs as u32,
                total_len: plain.len() as u64,
                content_hash: object::content_hash(plain),
                sealed_chunk_hashes: hashes,
                aead: "xchacha20poly1305".into(),
            },
            store,
        )
    }

    #[test]
    fn reuses_unchanged_prefix_chunks() {
        let key = [3u8; 32];
        let cs = 4096;
        let mut plain = vec![1u8; cs * 3];
        let (prev, mut store) = seal_all(&key, "private", &plain, cs);
        // Modify only the last chunk.
        for b in &mut plain[cs * 2..] {
            *b = 9;
        }
        let plan = plan_incremental_update(&mut store, &key, "private", &prev, &vec![1u8; cs * 3], &plain, cs)
            .unwrap();
        assert_eq!(plan.reused_chunks, 2);
        assert_eq!(plan.rewritten_chunks, 1);
        assert!(plan.bytes_rewritten <= cs);
    }
}
