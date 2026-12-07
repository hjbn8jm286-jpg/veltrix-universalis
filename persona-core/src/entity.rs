//! Entity records are not processes. A dormant entity holds no run budget.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Engineering = 1,
    PrismaFile = 2,
    Service = 3,
    Contract = 4,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Life {
    Dormant = 1,
    Awake = 2,
    Executing = 3,
    Sleeping = 4,
    Revoked = 5,
}

pub const CAP_DESCRIBE: u32 = 1;
pub const CAP_DISCOVER: u32 = 2;
pub const CAP_EXECUTE: u32 = 4;
pub const CAP_GRANT: u32 = 8;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entity {
    pub id: [u8; 16],
    pub kind: Kind,
    pub identity: [u8; 16],
    pub life: Life,
    pub authority_generation: u64,
    pub capabilities: u32,
    pub private_listing: bool,
    pub endpoint: u32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Grant {
    pub subject: [u8; 16],
    pub target: [u8; 16],
    pub partition: u8,
    pub action: u8,
    pub generation: u64,
    pub not_after: u64,
    pub revoked: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PersonaError {
    Denied,
    NotFound,
    Identity,
    Replay,
    Expired,
    Revoked,
    Conflict,
    BadState,
    Budget,
    Integrity,
}

pub fn allows(grants: &[Grant], subject: &[u8; 16], target: &[u8; 16], partition: u8, action: u8, now: u64) -> bool {
    grants.iter().any(|grant| {
        !grant.revoked
            && grant.subject == *subject
            && grant.target == *target
            && grant.partition == partition
            && grant.action == action
            && grant.not_after >= now
    })
}

pub fn revoke_matching(grants: &mut [Grant], subject: &[u8; 16], target: &[u8; 16], action: u8) -> usize {
    let mut count = 0;
    for grant in grants.iter_mut() {
        if grant.subject == *subject && grant.target == *target && grant.action == action && !grant.revoked {
            grant.revoked = true;
            count += 1;
        }
    }
    count
}
