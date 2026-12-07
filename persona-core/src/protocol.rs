//! Persona message names. Transport stays on the existing IPC path.

use alloc::vec::Vec;

pub const VERSION: u8 = 1;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Op {
    Describe = 1,
    Discover = 2,
    Request = 3,
    Invite = 4,
    Accept = 5,
    Decline = 6,
    Grant = 7,
    Revoke = 8,
    Execute = 9,
    Report = 10,
    Verify = 11,
    Terminate = 12,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Message {
    pub version: u8,
    pub id: [u8; 16],
    pub from: [u8; 16],
    pub to: [u8; 16],
    pub op: Op,
    pub payload: Vec<u8>,
    pub auth_generation: u64,
    pub session: [u8; 16],
    pub not_after: u64,
}

impl Message {
    pub fn new(id: [u8; 16], from: [u8; 16], to: [u8; 16], op: Op, payload: Vec<u8>, generation: u64, not_after: u64) -> Self {
        Self {
            version: VERSION,
            id,
            from,
            to,
            op,
            payload,
            auth_generation: generation,
            session: [0u8; 16],
            not_after,
        }
    }
}
