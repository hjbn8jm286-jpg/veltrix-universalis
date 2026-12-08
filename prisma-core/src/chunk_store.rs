//! External content-addressed chunk store (MAXIMA S2-A).
//!
//! Competes with inline PBE-embedded chunk manifests. Logical object size may
//! exceed `pbe::MAX_BYTES` while each stored chunk stays ≤ that limit.
//! Partition isolation: callers must not reuse ciphertext across partitions;
//! this module stores **plaintext chunk bytes** keyed by content hash under a
//! host directory — sealing remains the container's responsibility when used
//! with encrypted partitions (host encrypts before put, or keeps CAS inside
//! an encrypted volume). For the candidate API we hash plaintext payloads and
//! leave partition sealing to the integration layer.

use alloc::string::String;
use alloc::vec::Vec;

use sha2::{Digest, Sha256};

use crate::error::{Error, Result};
use crate::object;
use crate::pbe;

pub const STAGE: &str = "AETERNITAS-CAS";
pub const STAGE_VERSION: &str = "0.1.0-candidate";
pub const KIND_CAS: &str = "cas.external";
pub const TYPE_CAS: &str = "file.cas";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CasManifest {
    pub chunk_size: u32,
    pub total_len: u64,
    pub content_hash: [u8; 32],
    pub chunk_hashes: Vec<[u8; 32]>,
}

impl CasManifest {
    pub fn plan(payload: &[u8], chunk_size: usize) -> Result<(Self, Vec<Vec<u8>>)> {
        crate::chunk::validate_chunk_size(chunk_size)?;
        if payload.is_empty() {
            return Err(Error::BadLength);
        }
        // Logical size may exceed single PBE object; each chunk must fit PBE.
        if chunk_size > pbe::MAX_BYTES {
            return Err(Error::TooLarge);
        }
        let mut chunks = Vec::new();
        let mut hashes = Vec::new();
        let mut offset = 0usize;
        while offset < payload.len() {
            let end = core::cmp::min(offset + chunk_size, payload.len());
            let slice = &payload[offset..end];
            if slice.len() > pbe::MAX_BYTES {
                return Err(Error::TooLarge);
            }
            let hash = object::content_hash(slice);
            hashes.push(hash);
            chunks.push(slice.to_vec());
            offset = end;
            if hashes.len() > pbe::MAX_ITEMS {
                return Err(Error::TooLarge);
            }
        }
        Ok((
            Self {
                chunk_size: chunk_size as u32,
                total_len: payload.len() as u64,
                content_hash: object::content_hash(payload),
                chunk_hashes: hashes,
            },
            chunks,
        ))
    }

    pub fn verify_assembled(&self, payload: &[u8]) -> Result<()> {
        if payload.len() as u64 != self.total_len {
            return Err(Error::BadLength);
        }
        if object::content_hash(payload) != self.content_hash {
            return Err(Error::Integrity);
        }
        Ok(())
    }
}

pub trait ChunkStore {
    fn put(&mut self, hash: &[u8; 32], data: &[u8]) -> Result<()>;
    fn get(&self, hash: &[u8; 32]) -> Result<Vec<u8>>;
    fn contains(&self, hash: &[u8; 32]) -> bool;
}

/// In-memory CAS for property tests and no_std-friendly checks.
#[derive(Clone, Debug, Default)]
pub struct MemoryChunkStore {
    pub entries: Vec<([u8; 32], Vec<u8>)>,
}

impl ChunkStore for MemoryChunkStore {
    fn put(&mut self, hash: &[u8; 32], data: &[u8]) -> Result<()> {
        if object::content_hash(data) != *hash {
            return Err(Error::Integrity);
        }
        if let Some((_, existing)) = self.entries.iter().find(|(h, _)| h == hash) {
            if existing.as_slice() != data {
                return Err(Error::Conflict);
            }
            return Ok(());
        }
        self.entries.push((*hash, data.to_vec()));
        Ok(())
    }

    fn get(&self, hash: &[u8; 32]) -> Result<Vec<u8>> {
        self.entries
            .iter()
            .find(|(h, _)| h == hash)
            .map(|(_, d)| d.clone())
            .ok_or(Error::NotFound)
    }

    fn contains(&self, hash: &[u8; 32]) -> bool {
        self.entries.iter().any(|(h, _)| h == hash)
    }
}

pub fn put_payload<S: ChunkStore>(store: &mut S, payload: &[u8], chunk_size: usize) -> Result<CasManifest> {
    let (manifest, chunks) = CasManifest::plan(payload, chunk_size)?;
    for (hash, data) in manifest.chunk_hashes.iter().zip(chunks.iter()) {
        store.put(hash, data)?;
    }
    Ok(manifest)
}

pub fn get_payload<S: ChunkStore>(store: &S, manifest: &CasManifest) -> Result<Vec<u8>> {
    let mut out = Vec::with_capacity(manifest.total_len as usize);
    for hash in &manifest.chunk_hashes {
        let chunk = store.get(hash)?;
        if object::content_hash(&chunk) != *hash {
            return Err(Error::Integrity);
        }
        out.extend_from_slice(&chunk);
    }
    manifest.verify_assembled(&out)?;
    Ok(out)
}

pub fn hex32(hash: &[u8; 32]) -> String {
    let mut s = String::with_capacity(64);
    for b in hash {
        s.push(core::char::from_digit((b >> 4) as u32, 16).unwrap());
        s.push(core::char::from_digit((b & 0xf) as u32, 16).unwrap());
    }
    s
}

pub fn parse_hex32(text: &str) -> Result<[u8; 32]> {
    if text.len() != 64 {
        return Err(Error::BadLength);
    }
    let mut out = [0u8; 32];
    for i in 0..32 {
        let hi = nibble(text.as_bytes()[i * 2])?;
        let lo = nibble(text.as_bytes()[i * 2 + 1])?;
        out[i] = (hi << 4) | lo;
    }
    Ok(out)
}

fn nibble(b: u8) -> Result<u8> {
    match b {
        b'0'..=b'9' => Ok(b - b'0'),
        b'a'..=b'f' => Ok(b - b'a' + 10),
        b'A'..=b'F' => Ok(b - b'A' + 10),
        _ => Err(Error::BadLength),
    }
}

/// Directory CAS: files named by lowercase hex hash. std only.
#[cfg(feature = "std")]
pub mod dir {
    use super::*;
    use std::fs;
    use std::path::{Path, PathBuf};

    #[derive(Clone, Debug)]
    pub struct DirChunkStore {
        root: PathBuf,
    }

    impl DirChunkStore {
        pub fn open(root: impl Into<PathBuf>) -> Result<Self> {
            let root = root.into();
            fs::create_dir_all(&root).map_err(|e| Error::Io(e.to_string()))?;
            Ok(Self { root })
        }

        fn path_for(&self, hash: &[u8; 32]) -> PathBuf {
            self.root.join(hex32(hash))
        }
    }

    impl ChunkStore for DirChunkStore {
        fn put(&mut self, hash: &[u8; 32], data: &[u8]) -> Result<()> {
            if object::content_hash(data) != *hash {
                return Err(Error::Integrity);
            }
            let path = self.path_for(hash);
            if path.exists() {
                let existing = fs::read(&path).map_err(|e| Error::Io(e.to_string()))?;
                if existing.as_slice() != data {
                    return Err(Error::Conflict);
                }
                return Ok(());
            }
            // TRANSITUS Host: sync chunk tmp before rename; parent sync best-effort.
            // Not a multi-file transaction with Manifest / container.
            use std::fs::File;
            use std::io::Write;
            let tmp = path.with_extension("tmp");
            {
                let mut file = File::create(&tmp).map_err(|e| Error::Io(e.to_string()))?;
                file.write_all(data).map_err(|e| Error::Io(e.to_string()))?;
                file.sync_all().map_err(|e| Error::Io(e.to_string()))?;
            }
            fs::rename(&tmp, &path).map_err(|e| Error::Io(e.to_string()))?;
            if let Some(parent) = path.parent() {
                if let Ok(dir) = File::open(parent) {
                    let _ = dir.sync_all();
                }
            }
            Ok(())
        }

        fn get(&self, hash: &[u8; 32]) -> Result<Vec<u8>> {
            fs::read(self.path_for(hash)).map_err(|_| Error::NotFound)
        }

        fn contains(&self, hash: &[u8; 32]) -> bool {
            self.path_for(hash).exists()
        }
    }

    pub fn cas_root_for_container(container: &Path) -> PathBuf {
        let mut os = container.as_os_str().to_os_string();
        os.push(".cas");
        PathBuf::from(os)
    }
}

/// Hostile / fuzzy helpers for tests: mutate one byte of a hash name.
pub fn corrupt_hash(hash: &[u8; 32]) -> [u8; 32] {
    let mut out = *hash;
    out[0] ^= 0x01;
    out
}

pub fn digest_label(payload: &[u8]) -> [u8; 32] {
    Sha256::digest(payload).into()
}

/// Authenticated CAS manifest stored inside the container record body.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SealedCasManifest {
    pub chunk_size: u32,
    pub total_len: u64,
    pub content_hash: [u8; 32],
    pub sealed_chunk_hashes: Vec<[u8; 32]>,
    pub aead: String,
}

impl SealedCasManifest {
    pub fn encode(&self) -> Result<Vec<u8>> {
        use crate::pbe::{self, Value};
        let mut hashes = Vec::new();
        for h in &self.sealed_chunk_hashes {
            hashes.push(Value::Bytes(h.to_vec()));
        }
        let value = pbe::map(vec![
            ("aead", Value::Text(self.aead.clone())),
            ("chunk_size", Value::Uint(u64::from(self.chunk_size))),
            ("content_hash", Value::Bytes(self.content_hash.to_vec())),
            ("sealed_chunk_hashes", Value::Array(hashes)),
            ("total_len", Value::Uint(self.total_len)),
            ("v", Value::Uint(1)),
        ])?;
        pbe::encode(&value)
    }

    pub fn decode(bytes: &[u8]) -> Result<Self> {
        use crate::pbe::{self, Value};
        let value = pbe::decode_exact(bytes)?;
        let Value::Map(entries) = value else {
            return Err(Error::BadLength);
        };
        let get = |key: &str| entries.iter().find(|(k, _)| k == key).map(|(_, v)| v);
        match get("v") {
            Some(Value::Uint(1)) => {}
            _ => return Err(Error::Unsupported("cas manifest version")),
        }
        let chunk_size = match get("chunk_size") {
            Some(Value::Uint(n)) if *n <= u64::from(u32::MAX) => *n as u32,
            _ => return Err(Error::BadLength),
        };
        let total_len = match get("total_len") {
            Some(Value::Uint(n)) => *n,
            _ => return Err(Error::BadLength),
        };
        let content_hash = match get("content_hash") {
            Some(Value::Bytes(b)) if b.len() == 32 => {
                let mut h = [0u8; 32];
                h.copy_from_slice(b);
                h
            }
            _ => return Err(Error::BadLength),
        };
        let aead = match get("aead") {
            Some(Value::Text(t)) => t.clone(),
            _ => return Err(Error::BadLength),
        };
        let sealed_chunk_hashes = match get("sealed_chunk_hashes") {
            Some(Value::Array(items)) => {
                let mut out = Vec::new();
                for item in items {
                    let Value::Bytes(b) = item else {
                        return Err(Error::BadLength);
                    };
                    if b.len() != 32 {
                        return Err(Error::BadLength);
                    }
                    let mut h = [0u8; 32];
                    h.copy_from_slice(b);
                    out.push(h);
                }
                out
            }
            _ => return Err(Error::BadLength),
        };
        Ok(Self {
            chunk_size,
            total_len,
            content_hash,
            sealed_chunk_hashes,
            aead,
        })
    }
}

/// Seal one plaintext chunk: returns (cas_hash, sealed_bytes=nonce||ciphertext).
pub fn seal_cas_chunk(
    key: &[u8; 32],
    partition: &str,
    plain: &[u8],
) -> Result<([u8; 32], Vec<u8>)> {
    let nonce = crate::seal::random::<{ crate::seal::NONCE_LEN }>()?;
    let mut aad = Vec::from(&b"prisma-cas-chunk-v1:"[..]);
    aad.extend_from_slice(partition.as_bytes());
    let ct = crate::seal::seal(key, &nonce, &aad, plain)?;
    let mut sealed = Vec::with_capacity(nonce.len() + ct.len());
    sealed.extend_from_slice(&nonce);
    sealed.extend_from_slice(&ct);
    let hash = object::content_hash(&sealed);
    Ok((hash, sealed))
}

pub fn open_cas_chunk(
    key: &[u8; 32],
    partition: &str,
    expected_hash: &[u8; 32],
    sealed: &[u8],
) -> Result<Vec<u8>> {
    if object::content_hash(sealed) != *expected_hash {
        return Err(Error::Integrity);
    }
    if sealed.len() < crate::seal::NONCE_LEN {
        return Err(Error::Truncated);
    }
    let (nonce, ct) = sealed.split_at(crate::seal::NONCE_LEN);
    let mut nonce_arr = [0u8; crate::seal::NONCE_LEN];
    nonce_arr.copy_from_slice(nonce);
    let mut aad = Vec::from(&b"prisma-cas-chunk-v1:"[..]);
    aad.extend_from_slice(partition.as_bytes());
    crate::seal::open(key, &nonce_arr, &aad, ct)
}
