//! In-memory container builder shared by the host and a VOS EL0 program.
//!
//! The bytes are the same `PRSM` version-1 layout `Container::open` accepts.

use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use ed25519_dalek::{Signature, Signer, SigningKey, Verifier, VerifyingKey};
use sha2::{Digest, Sha256};

use crate::access::{self, Grant, OWNER_RIGHTS};
use crate::corpus;
use crate::error::{Error, Result};
use crate::identity::ADAPTER;
use crate::object::{self, Record};
use crate::pbe::{self, Value};
use crate::seal::{self, Class, NONCE_LEN};

const MAGIC: &[u8; 4] = corpus::MAGIC;
const VERSION: u16 = corpus::WIRE_VERSION;

pub struct Input<'a> {
    pub partition: &'a str,
    pub name: &'a str,
    pub bytes: &'a [u8],
}

pub struct Built {
    pub container: Vec<u8>,
    pub auth: Vec<u8>,
}

pub fn create<'a>(
    password: &[u8],
    files: &[Input<'a>],
    kdf_id: u16,
    policy: seal::OpenPolicy,
    fill: &mut dyn FnMut(&mut [u8]) -> Result<()>,
) -> Result<Built> {
    let salt = seal::random_from::<16>(fill)?;
    let mut master = seal::derive_master(password, &salt, kdf_id, policy)?;
    let mut seed = [0u8; 32];
    fill(&mut seed)?;
    let signing = SigningKey::from_bytes(&seed);
    let mut records: [Vec<Record>; 3] = [Vec::new(), Vec::new(), Vec::new()];
    let classes = [Class::Public, Class::Private, Class::Restricted];
    let names = ["public", "private", "restricted"];
    for file in files {
        let index = names.iter().position(|n| *n == file.partition).ok_or(Error::NotFound)?;
        if file.bytes.len() > pbe::MAX_BYTES || file.name.is_empty() || file.name.len() > 256 {
            return Err(Error::TooLarge);
        }
        let mut id = [0u8; 16];
        fill(&mut id)?;
        let hash = object::content_hash(file.bytes);
        let revision = object::revision_id(&id, None, &hash, 0);
        records[index].push(Record {
            id,
            revision,
            parent: None,
            object_type: String::from("file.raw"),
            content_hash: hash,
            name: String::from(file.name),
            kind: String::from("raw"),
            body: file.bytes.to_vec(),
        });
    }
    let mut keys = [None, None, None];
    let mut wrap_nonces = [[0u8; NONCE_LEN]; 3];
    for i in 0..3 {
        if classes[i].encrypted() {
            let mut key = [0u8; 32];
            fill(&mut key)?;
            keys[i] = Some(key);
            wrap_nonces[i] = seal::random_from(fill)?;
        }
    }
    let generation = 1u64;
    let mut container_id = [0u8; 16];
    fill(&mut container_id)?;
    let body = encode_body(
        generation,
        &container_id,
        &classes,
        &names,
        &records,
        &keys,
        &wrap_nonces,
        &master,
        &signing,
        fill,
    )?;
    let digest = signed_message(kdf_id, &salt, &body);
    let sig = signing.sign(&digest).to_bytes();
    let mut frame = Vec::new();
    frame.extend_from_slice(MAGIC);
    frame.extend_from_slice(&VERSION.to_le_bytes());
    frame.extend_from_slice(&kdf_id.to_le_bytes());
    frame.extend_from_slice(&salt);
    frame.extend_from_slice(&(body.len() as u32).to_le_bytes());
    frame.extend_from_slice(&body);
    frame.extend_from_slice(&sig);
    let tag = seal::mac(&master, &frame)?;
    frame.extend_from_slice(&tag);
    let mut container_mac = [0u8; 32];
    if frame.len() >= 32 {
        container_mac.copy_from_slice(&frame[frame.len() - 32..]);
    }
    let auth = crate::witness::encode_pair(
        &master,
        &container_id,
        1,
        &[],
        Some(&container_mac),
        1,
    )?;
    seal::wipe(&mut master);
    seal::wipe(&mut seed);
    Ok(Built { container: frame, auth })
}

pub fn header_kdf(bytes: &[u8]) -> Result<u16> {
    if bytes.len() < 8 || &bytes[0..4] != MAGIC {
        return Err(Error::BadLength);
    }
    let version = u16::from_le_bytes([bytes[4], bytes[5]]);
    if version != VERSION {
        return Err(Error::Unsupported("container version"));
    }
    Ok(u16::from_le_bytes([bytes[6], bytes[7]]))
}

pub fn read_named(
    bytes: &[u8],
    password: &[u8],
    subject: &str,
    partition: &str,
    name: &str,
    policy: seal::OpenPolicy,
    auth: &[u8],
) -> Result<Vec<u8>> {
    let (mut master, body) = authenticate(bytes, password, policy)?;
    let value = pbe::decode_exact(body)?;
    let generation = uint_field(&value, "generation")?;
    let mut grants = grants_of(&value)?;
    let schedule = optional_uint(&value, "key_schedule")?.unwrap_or(1);
    if schedule >= 2 {
        let container_id = bytes_n::<16>(&bytes_field(&value, "container_id")?)?;
        if auth.is_empty() {
            seal::wipe(&mut master);
            return Err(Error::Denied);
        }
        let decoded = crate::witness::decode_full(auth, &master, &container_id)?;
        let body_generation = optional_uint(&value, "auth_generation")?.unwrap_or(generation);
        if decoded.generation < body_generation {
            seal::wipe(&mut master);
            return Err(Error::Denied);
        }
        let mut container_mac = [0u8; 32];
        if bytes.len() >= 32 {
            container_mac.copy_from_slice(&bytes[bytes.len() - 32..]);
        }
        match crate::witness::pair_check(&decoded, &container_mac, generation) {
            crate::witness::PairCheck::BoundOk | crate::witness::PairCheck::AuthForward => {}
            crate::witness::PairCheck::StaleAuth => {
                seal::wipe(&mut master);
                return Err(Error::Integrity);
            }
        }
        crate::witness::restrict(&mut grants, &decoded.revocations);
    }
    access::require(&grants, subject, partition, access::READ)?;
    let Value::Array(parts) = field(&value, "partitions")? else {
        return Err(Error::BadLength);
    };
    for part in parts {
        if text_field(part, "id")? != partition {
            continue;
        }
        let class = Class::parse(&text_field(part, "class")?)?;
        let payload = bytes_field(part, "payload")?;
        let plain = if class.encrypted() {
            let wrap_nonce = bytes_n::<NONCE_LEN>(&bytes_field(part, "wrap_nonce")?)?;
            let data_nonce = bytes_n::<NONCE_LEN>(&bytes_field(part, "data_nonce")?)?;
            let key = seal::unwrap_key(&master, partition, &wrap_nonce, &bytes_field(part, "wrapped_key")?)?;
            seal::open(&key, &data_nonce, &data_aad(partition, class, generation), &payload)?
        } else {
            payload
        };
        let records = decode_records(&plain)?;
        let found = records.into_iter().rev().find(|r| r.name == name).ok_or(Error::NotFound)?;
        if object::content_hash(&found.body) != found.content_hash {
            return Err(Error::Integrity);
        }
        seal::wipe(&mut master);
        return Ok(found.body);
    }
    seal::wipe(&mut master);
    Err(Error::NotFound)
}

fn encode_body(
    generation: u64,
    container_id: &[u8; 16],
    classes: &[Class; 3],
    names: &[&str; 3],
    records: &[Vec<Record>; 3],
    keys: &[Option<[u8; 32]>; 3],
    wrap_nonces: &[[u8; NONCE_LEN]; 3],
    master: &[u8; 32],
    signing: &SigningKey,
    fill: &mut dyn FnMut(&mut [u8]) -> Result<()>,
) -> Result<Vec<u8>> {
    let mut parts = Vec::new();
    for i in 0..3 {
        let encoded = encode_records(&records[i])?;
        let (wrap_nonce, wrapped, data_nonce, payload) = if classes[i].encrypted() {
            let key = keys[i].ok_or(Error::Crypto)?;
            let data_nonce = seal::random_from::<NONCE_LEN>(fill)?;
            let payload = seal::seal(&key, &data_nonce, &data_aad(names[i], classes[i], generation), &encoded)?;
            let wrapped = seal::wrap_key(master, names[i], &wrap_nonces[i], &key)?;
            (wrap_nonces[i].to_vec(), wrapped, data_nonce.to_vec(), payload)
        } else {
            (Vec::new(), Vec::new(), Vec::new(), encoded)
        };
        parts.push(pbe::map(vec![
            ("class", Value::Text(String::from(classes[i].as_str()))),
            ("data_nonce", Value::Bytes(data_nonce)),
            ("id", Value::Text(String::from(names[i]))),
            ("payload", Value::Bytes(payload)),
            ("wrap_nonce", Value::Bytes(wrap_nonce)),
            ("wrapped_key", Value::Bytes(wrapped)),
        ])?);
    }
    let mut grants = Vec::new();
    for name in names {
        grants.push(pbe::map(vec![
            ("partition", Value::Text(String::from(*name))),
            ("rights", Value::Uint(u64::from(OWNER_RIGHTS))),
            ("subject", Value::Text(String::from("owner"))),
        ])?);
    }
    let sign_nonce = seal::random_from::<NONCE_LEN>(fill)?;
    let mut wrapping = seal::sign_wrap_key(master)?;
    let sign_wrapped = seal::seal(&wrapping, &sign_nonce, b"prisma-sign-v1", &signing.to_bytes())?;
    seal::wipe(&mut wrapping);
    let value = pbe::map(vec![
        ("adapter", Value::Text(String::from(ADAPTER))),
        ("auth_generation", Value::Uint(1)),
        ("container_id", Value::Bytes(container_id.to_vec())),
        ("generation", Value::Uint(generation)),
        ("grants", Value::Array(grants)),
        ("key_schedule", Value::Uint(2)),
        ("partitions", Value::Array(parts)),
        ("revocations", Value::Array(Vec::new())),
        ("sign_nonce", Value::Bytes(sign_nonce.to_vec())),
        ("sign_pub", Value::Bytes(signing.verifying_key().to_bytes().to_vec())),
        ("sign_wrap", Value::Text(String::from("purpose-v1"))),
        ("sign_wrapped", Value::Bytes(sign_wrapped)),
    ])?;
    pbe::encode(&value)
}

fn authenticate<'a>(
    bytes: &'a [u8],
    password: &[u8],
    policy: seal::OpenPolicy,
) -> Result<([u8; 32], &'a [u8])> {
    if bytes.len() < 4 + 2 + 2 + 16 + 4 + 64 + 32 || &bytes[0..4] != MAGIC {
        return Err(Error::BadLength);
    }
    let version = u16::from_le_bytes([bytes[4], bytes[5]]);
    if version != VERSION {
        return Err(Error::Unsupported("container version"));
    }
    let kdf_id = u16::from_le_bytes([bytes[6], bytes[7]]);
    let mut salt = [0u8; 16];
    salt.copy_from_slice(&bytes[8..24]);
    let body_len = u32::from_le_bytes(bytes[24..28].try_into().unwrap()) as usize;
    let body_end = 28 + body_len;
    let sig_end = body_end + 64;
    if sig_end + 32 != bytes.len() {
        return Err(Error::BadLength);
    }
    let master = seal::derive_master(password, &salt, kdf_id, policy)?;
    seal::check_mac(&master, &bytes[..sig_end], &bytes[sig_end..])?;
    let body = &bytes[28..body_end];
    let value = pbe::decode_exact(body)?;
    let mut pub_bytes = [0u8; 32];
    let raw = bytes_field(&value, "sign_pub")?;
    if raw.len() != 32 {
        return Err(Error::BadLength);
    }
    pub_bytes.copy_from_slice(&raw);
    let key = VerifyingKey::from_bytes(&pub_bytes).map_err(|_| Error::Integrity)?;
    let mut sig = [0u8; 64];
    sig.copy_from_slice(&bytes[body_end..sig_end]);
    let digest = signed_message(kdf_id, &salt, body);
    key.verify(&digest, &Signature::from_bytes(&sig)).map_err(|_| Error::Integrity)?;
    Ok((master, body))
}

fn signed_message(kdf_id: u16, salt: &[u8; 16], body: &[u8]) -> [u8; 32] {
    let mut hasher = Sha256::new();
    hasher.update(MAGIC);
    hasher.update(VERSION.to_le_bytes());
    hasher.update(kdf_id.to_le_bytes());
    hasher.update(salt);
    hasher.update(body);
    let dig = hasher.finalize();
    let mut out = [0u8; 32];
    out.copy_from_slice(&dig);
    out
}

fn data_aad(partition: &str, class: Class, generation: u64) -> Vec<u8> {
    let mut out = b"prisma-data-v1".to_vec();
    out.extend_from_slice(partition.as_bytes());
    out.push(0);
    out.extend_from_slice(class.as_str().as_bytes());
    out.extend_from_slice(&generation.to_le_bytes());
    out
}

fn encode_records(records: &[Record]) -> Result<Vec<u8>> {
    let mut values = Vec::new();
    for record in records {
        values.push(record.to_value()?);
    }
    pbe::encode(&Value::Array(values))
}

fn decode_records(bytes: &[u8]) -> Result<Vec<Record>> {
    let Value::Array(items) = pbe::decode_exact(bytes)? else {
        return Err(Error::BadLength);
    };
    let mut records = Vec::new();
    for item in &items {
        records.push(Record::from_value(item)?);
    }
    Ok(records)
}

fn grants_of(value: &Value) -> Result<Vec<Grant>> {
    let Value::Array(items) = field(value, "grants")? else {
        return Err(Error::BadLength);
    };
    let mut grants = Vec::new();
    for item in items {
        grants.push(Grant {
            subject: text_field(item, "subject")?,
            partition: text_field(item, "partition")?,
            rights: u32::try_from(uint_field(item, "rights")?).map_err(|_| Error::Overflow)?,
        });
    }
    Ok(grants)
}

fn field<'a>(value: &'a Value, key: &str) -> Result<&'a Value> {
    let Value::Map(entries) = value else {
        return Err(Error::BadLength);
    };
    entries.iter().find(|(k, _)| k == key).map(|(_, v)| v).ok_or(Error::NotFound)
}

fn text_field(value: &Value, key: &str) -> Result<String> {
    match field(value, key)? {
        Value::Text(s) => Ok(s.clone()),
        _ => Err(Error::BadLength),
    }
}

fn uint_field(value: &Value, key: &str) -> Result<u64> {
    match field(value, key)? {
        Value::Uint(n) => Ok(*n),
        _ => Err(Error::BadLength),
    }
}

fn optional_uint(value: &Value, key: &str) -> Result<Option<u64>> {
    let Value::Map(entries) = value else {
        return Err(Error::BadLength);
    };
    match entries.iter().find(|(k, _)| k == key).map(|(_, v)| v) {
        None => Ok(None),
        Some(Value::Uint(n)) => Ok(Some(*n)),
        Some(_) => Err(Error::BadLength),
    }
}

fn bytes_field(value: &Value, key: &str) -> Result<Vec<u8>> {
    match field(value, key)? {
        Value::Bytes(b) => Ok(b.clone()),
        _ => Err(Error::BadLength),
    }
}

fn bytes_n<const N: usize>(bytes: &[u8]) -> Result<[u8; N]> {
    if bytes.len() != N {
        return Err(Error::BadLength);
    }
    let mut out = [0u8; N];
    out.copy_from_slice(bytes);
    Ok(out)
}
