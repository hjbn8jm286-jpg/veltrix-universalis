//! User-space possession service. Not `test-not-vid` and not kernel `sysinfo`.

use alloc::vec::Vec;

use ed25519_dalek::{Signature, Signer, SigningKey, Verifier, VerifyingKey};

use crate::entity::PersonaError;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct VidId(pub [u8; 16]);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SessionToken(pub [u8; 16]);

pub struct VidKey {
    secret: [u8; 32],
}

impl Drop for VidKey {
    fn drop(&mut self) {
        prisma_core::seal::wipe(&mut self.secret);
    }
}

impl VidKey {
    pub fn from_seed(secret: [u8; 32]) -> Self {
        Self { secret }
    }

    pub fn public_key(&self) -> [u8; 32] {
        SigningKey::from_bytes(&self.secret).verifying_key().to_bytes()
    }

    pub fn sign(&self, message: &[u8]) -> [u8; 64] {
        SigningKey::from_bytes(&self.secret).sign(message).to_bytes()
    }
}

#[derive(Clone)]
struct KeyRecord {
    id: VidId,
    public_key: [u8; 32],
    generation: u64,
    revoked: bool,
}

#[derive(Clone)]
struct Session {
    token: SessionToken,
    key_id: VidId,
    pid: u32,
    not_after: u64,
    revoked: bool,
}

#[derive(Clone)]
pub struct VidService {
    keys: Vec<KeyRecord>,
    sessions: Vec<Session>,
    challenges: Vec<[u8; 16]>,
    epoch: u64,
}

impl Default for VidService {
    fn default() -> Self {
        Self { keys: Vec::new(), sessions: Vec::new(), challenges: Vec::new(), epoch: 1 }
    }
}

impl VidService {
    pub fn epoch(&self) -> u64 {
        self.epoch
    }

    pub fn register(&mut self, public_key: &[u8; 32]) -> Result<VidId, PersonaError> {
        let id = VidId(identity_id(public_key));
        if self.keys.iter().any(|key| key.id == id) {
            return Err(PersonaError::Conflict);
        }
        self.keys.push(KeyRecord { id, public_key: *public_key, generation: 1, revoked: false });
        Ok(id)
    }

    pub fn issue_challenge(&mut self, nonce: [u8; 16]) -> [u8; 16] {
        self.challenges.push(nonce);
        nonce
    }

    pub fn prove(
        &mut self,
        id: VidId,
        signature: &[u8; 64],
        nonce: &[u8; 16],
        pid: u32,
        not_after: u64,
    ) -> Result<SessionToken, PersonaError> {
        if not_after < self.epoch {
            return Err(PersonaError::Expired);
        }
        let Some(pos) = self.challenges.iter().position(|item| item == nonce) else {
            return Err(PersonaError::Replay);
        };
        self.challenges.remove(pos);
        let key = self.keys.iter().find(|key| key.id == id).ok_or(PersonaError::NotFound)?;
        if key.revoked {
            return Err(PersonaError::Revoked);
        }
        let message = proof_message(id, nonce, pid, self.epoch, not_after);
        let verifying = VerifyingKey::from_bytes(&key.public_key).map_err(|_| PersonaError::Identity)?;
        verifying
            .verify(&message, &Signature::from_bytes(signature))
            .map_err(|_| PersonaError::Identity)?;
        let mut token_bytes = [0u8; 16];
        token_bytes.copy_from_slice(&sha256(&message)[..16]);
        let token = SessionToken(token_bytes);
        self.sessions.push(Session { token, key_id: id, pid, not_after, revoked: false });
        Ok(token)
    }

    pub fn session_ok(&self, token: SessionToken, pid: u32) -> Result<VidId, PersonaError> {
        let session = self.sessions.iter().find(|session| session.token == token).ok_or(PersonaError::NotFound)?;
        if session.revoked {
            return Err(PersonaError::Revoked);
        }
        if session.not_after < self.epoch {
            return Err(PersonaError::Expired);
        }
        if session.pid != pid {
            return Err(PersonaError::Identity);
        }
        Ok(session.key_id)
    }

    pub fn revoke_session(&mut self, token: SessionToken) -> Result<(), PersonaError> {
        let session = self.sessions.iter_mut().find(|session| session.token == token).ok_or(PersonaError::NotFound)?;
        session.revoked = true;
        self.epoch = self.epoch.saturating_add(1);
        Ok(())
    }

    pub fn revoke_key(&mut self, id: VidId) -> Result<(), PersonaError> {
        let key = self.keys.iter_mut().find(|key| key.id == id).ok_or(PersonaError::NotFound)?;
        key.revoked = true;
        for session in &mut self.sessions {
            if session.key_id == id {
                session.revoked = true;
            }
        }
        self.epoch = self.epoch.saturating_add(1);
        Ok(())
    }

    pub fn rotate(&mut self, id: VidId, new_public: &[u8; 32], signature: &[u8; 64]) -> Result<(), PersonaError> {
        let key = self.keys.iter().find(|key| key.id == id).ok_or(PersonaError::NotFound)?;
        if key.revoked {
            return Err(PersonaError::Revoked);
        }
        let mut message = Vec::new();
        message.extend_from_slice(b"VELTRIX-PERSONA-ROTATE-V1");
        message.extend_from_slice(&id.0);
        message.extend_from_slice(new_public);
        let verifying = VerifyingKey::from_bytes(&key.public_key).map_err(|_| PersonaError::Identity)?;
        verifying
            .verify(&message, &Signature::from_bytes(signature))
            .map_err(|_| PersonaError::Identity)?;
        let key = self.keys.iter_mut().find(|key| key.id == id).unwrap();
        key.public_key = *new_public;
        key.generation = key.generation.saturating_add(1);
        for session in &mut self.sessions {
            if session.key_id == id {
                session.revoked = true;
            }
        }
        Ok(())
    }
}

pub fn proof_message(id: VidId, nonce: &[u8; 16], pid: u32, epoch: u64, not_after: u64) -> Vec<u8> {
    let mut message = Vec::new();
    message.extend_from_slice(b"VELTRIX-PERSONA-POP-V1");
    message.extend_from_slice(&id.0);
    message.extend_from_slice(nonce);
    message.extend_from_slice(&pid.to_le_bytes());
    message.extend_from_slice(&epoch.to_le_bytes());
    message.extend_from_slice(&not_after.to_le_bytes());
    message
}

fn identity_id(public_key: &[u8; 32]) -> [u8; 16] {
    let mut id = [0u8; 16];
    id.copy_from_slice(&sha256(public_key)[..16]);
    id
}

fn sha256(bytes: &[u8]) -> [u8; 32] {
    use sha2::{Digest, Sha256};
    let digest = Sha256::digest(bytes);
    let mut out = [0u8; 32];
    out.copy_from_slice(&digest);
    out
}
