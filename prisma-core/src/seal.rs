//! Partition sealing with RustCrypto primitives.
//!
//! XChaCha20-Poly1305 for data keys and payloads. HKDF-SHA256 splits the
//! Argon2id master key. HMAC-SHA256 covers the clear container body.
//! No cipher here is home-grown.

use alloc::vec::Vec;

use argon2::{Algorithm, Argon2, Params, Version};
use chacha20poly1305::aead::{Aead, KeyInit, Payload};
use chacha20poly1305::{XChaCha20Poly1305, XNonce};
use hmac::{Hmac, Mac};
use hkdf::Hkdf;
use sha2::Sha256;

use crate::error::{Error, Result};

pub const SALT_LEN: usize = 16;
pub const NONCE_LEN: usize = 24;
/// Prototype KDF: Argon2id, 64 KiB, 2 iterations, parallelism 1.
/// A multi-megabyte guest arena makes the kernel's contiguous stack allocation fail,
/// so host and guest share this smaller cost. It is not an audited deployment parameter.
pub const ARGON_M_KIB: u32 = 64;
pub const ARGON_T: u32 = 2;
pub const ARGON_P: u32 = 1;

type HmacSha256 = Hmac<Sha256>;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Class {
    Public,
    Private,
    Restricted,
}

impl Class {
    pub fn as_str(self) -> &'static str {
        match self {
            Class::Public => "public",
            Class::Private => "private",
            Class::Restricted => "restricted",
        }
    }

    pub fn parse(text: &str) -> Result<Self> {
        match text {
            "public" => Ok(Class::Public),
            "private" => Ok(Class::Private),
            "restricted" => Ok(Class::Restricted),
            "sovereign" => Err(Error::Unsupported("L3 Sovereign is not implemented")),
            "sealed" => Err(Error::Unsupported("L4 Sealed is not implemented")),
            _ => Err(Error::Unsupported("unknown seal class")),
        }
    }

    pub fn encrypted(self) -> bool {
        !matches!(self, Class::Public)
    }
}

pub fn derive_master(password: &[u8], salt: &[u8]) -> Result<[u8; 32]> {
    let params = Params::new(ARGON_M_KIB, ARGON_T, ARGON_P, Some(32)).map_err(|_| Error::Crypto)?;
    let argon = Argon2::new(Algorithm::Argon2id, Version::V0x13, params);
    let mut out = [0u8; 32];
    argon
        .hash_password_into(password, salt, &mut out)
        .map_err(|_| Error::Crypto)?;
    Ok(out)
}

fn expand(master: &[u8; 32], info: &[u8]) -> Result<[u8; 32]> {
    let hk = Hkdf::<Sha256>::new(None, master);
    let mut out = [0u8; 32];
    hk.expand(info, &mut out).map_err(|_| Error::Crypto)?;
    Ok(out)
}

pub fn random_from<const N: usize>(fill: &mut dyn FnMut(&mut [u8]) -> Result<()>) -> Result<[u8; N]> {
    let mut buf = [0u8; N];
    fill(&mut buf)?;
    Ok(buf)
}

#[cfg(feature = "std")]
pub fn random<const N: usize>() -> Result<[u8; N]> {
    random_from(&mut |buf| {
        getrandom::getrandom(buf).map_err(|_| Error::Random)?;
        Ok(())
    })
}

pub fn seal(key: &[u8; 32], nonce: &[u8; NONCE_LEN], aad: &[u8], plain: &[u8]) -> Result<Vec<u8>> {
    let cipher = XChaCha20Poly1305::new(key.into());
    let nonce = XNonce::from_slice(nonce);
    cipher
        .encrypt(nonce, Payload { msg: plain, aad })
        .map_err(|_| Error::Crypto)
}

pub fn open(key: &[u8; 32], nonce: &[u8; NONCE_LEN], aad: &[u8], cipher_text: &[u8]) -> Result<Vec<u8>> {
    let cipher = XChaCha20Poly1305::new(key.into());
    let nonce = XNonce::from_slice(nonce);
    cipher
        .decrypt(nonce, Payload { msg: cipher_text, aad })
        .map_err(|_| Error::Crypto)
}

pub fn wrap_key(master: &[u8; 32], partition: &str, nonce: &[u8; NONCE_LEN], data_key: &[u8; 32]) -> Result<Vec<u8>> {
    let kek = expand(master, b"prisma-wrap-v1")?;
    let mut aad = b"prisma-wrap-v1".to_vec();
    aad.extend_from_slice(partition.as_bytes());
    seal(&kek, nonce, &aad, data_key)
}

pub fn unwrap_key(master: &[u8; 32], partition: &str, nonce: &[u8; NONCE_LEN], wrapped: &[u8]) -> Result<[u8; 32]> {
    let kek = expand(master, b"prisma-wrap-v1")?;
    let mut aad = b"prisma-wrap-v1".to_vec();
    aad.extend_from_slice(partition.as_bytes());
    let plain = open(&kek, nonce, &aad, wrapped)?;
    if plain.len() != 32 {
        return Err(Error::Crypto);
    }
    let mut key = [0u8; 32];
    key.copy_from_slice(&plain);
    Ok(key)
}

pub fn mac(master: &[u8; 32], body: &[u8]) -> Result<[u8; 32]> {
    let key = expand(master, b"prisma-mac-v1")?;
    let mut hmac = <HmacSha256 as Mac>::new_from_slice(&key).map_err(|_| Error::Crypto)?;
    hmac.update(body);
    let bytes = hmac.finalize().into_bytes();
    let mut out = [0u8; 32];
    out.copy_from_slice(&bytes);
    Ok(out)
}

pub fn check_mac(master: &[u8; 32], body: &[u8], tag: &[u8]) -> Result<()> {
    let key = expand(master, b"prisma-mac-v1")?;
    let mut hmac = <HmacSha256 as Mac>::new_from_slice(&key).map_err(|_| Error::Crypto)?;
    hmac.update(body);
    hmac.verify_slice(tag).map_err(|_| Error::Integrity)?;
    Ok(())
}
