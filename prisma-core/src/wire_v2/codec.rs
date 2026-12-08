//! Shared framing for Wire v2 research candidates.

use alloc::string::String;
use alloc::vec::Vec;

use crate::error::{Error, Result};
use crate::pbe::Value;
use crate::wire_v2::{require_v2_magic, MAGIC_V2, VERSION_CANDIDATE};

/// `MAGIC(4) | VER(u16 LE) | LEN(u32 LE) | BODY |` — rejects overflow / overlap.
pub fn frame(magic: &[u8; 4], version: u16, body: &[u8]) -> Result<Vec<u8>> {
    if magic != MAGIC_V2 || version != VERSION_CANDIDATE {
        return Err(Error::Unsupported("wire v2 frame"));
    }
    if body.len() > u32::MAX as usize {
        return Err(Error::TooLarge);
    }
    let mut out = Vec::with_capacity(4 + 2 + 4 + body.len());
    out.extend_from_slice(magic);
    out.extend_from_slice(&version.to_le_bytes());
    out.extend_from_slice(&(body.len() as u32).to_le_bytes());
    out.extend_from_slice(body);
    Ok(out)
}

pub fn unframe(bytes: &[u8]) -> Result<Vec<u8>> {
    require_v2_magic(bytes)?;
    if bytes.len() < 10 {
        return Err(Error::Truncated);
    }
    let len = u32::from_le_bytes([bytes[6], bytes[7], bytes[8], bytes[9]]) as usize;
    let need = 10usize.checked_add(len).ok_or(Error::TooLarge)?;
    if bytes.len() != need {
        // Exact frame: reject trailing garbage and short bodies.
        return Err(Error::BadLength);
    }
    Ok(bytes[10..].to_vec())
}

pub fn field<'a>(value: &'a Value, key: &str) -> Result<&'a Value> {
    let Value::Map(entries) = value else {
        return Err(Error::BadLength);
    };
    entries
        .iter()
        .find(|(k, _)| k == key)
        .map(|(_, v)| v)
        .ok_or(Error::NotFound)
}

pub fn text(value: &Value, key: &str) -> Result<String> {
    match field(value, key)? {
        Value::Text(s) => Ok(s.clone()),
        _ => Err(Error::BadLength),
    }
}

pub fn uint(value: &Value, key: &str) -> Result<u64> {
    match field(value, key)? {
        Value::Uint(n) => Ok(*n),
        _ => Err(Error::BadLength),
    }
}

pub fn bytes(value: &Value, key: &str) -> Result<Vec<u8>> {
    match field(value, key)? {
        Value::Bytes(b) => Ok(b.clone()),
        _ => Err(Error::BadLength),
    }
}

pub fn bytes16(value: &Value, key: &str) -> Result<[u8; 16]> {
    let b = bytes(value, key)?;
    if b.len() != 16 {
        return Err(Error::BadLength);
    }
    let mut a = [0u8; 16];
    a.copy_from_slice(&b);
    Ok(a)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn length_mismatch_rejected() {
        let body = b"hello";
        let mut framed = frame(MAGIC_V2, VERSION_CANDIDATE, body).unwrap();
        framed.push(0xff);
        assert!(unframe(&framed).is_err());
    }
}
