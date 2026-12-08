use alloc::string::{String, ToString};
use alloc::vec::Vec;

use crate::error::{Error, Result};

pub const READ: u32 = 1;
pub const APPEND: u32 = 2;
pub const WRITE: u32 = 4;
pub const GRANT: u32 = 8;
pub const ADMIN: u32 = 16;
/// Create a new object in a partition. Distinct from WRITE on an existing id.
pub const CREATE: u32 = 32;
/// Delete / tombstone an object. Not implied by WRITE alone.
pub const DELETE: u32 = 64;
/// Revoke grants. Distinct from GRANT (which adds rights).
pub const REVOKE: u32 = 128;

/// Bits that may be delegated without ADMIN.
pub const DELEGABLE: u32 = READ | APPEND | WRITE | GRANT | CREATE | DELETE | REVOKE;

/// Default owner grant: management plus explicit plaintext READ.
/// SPECTRUM: ADMIN alone does not imply READ.
pub const OWNER_RIGHTS: u32 = DELEGABLE | ADMIN;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Grant {
    pub subject: String,
    pub partition: String,
    pub rights: u32,
}

pub fn normalize(rights: u32) -> u32 {
    if rights & ADMIN != 0 {
        // Preserve explicit READ; do not invent plaintext access from ADMIN alone.
        (rights & READ) | (DELEGABLE & !READ) | ADMIN
    } else {
        rights & (DELEGABLE | ADMIN)
    }
}

pub fn held_rights(grants: &[Grant], subject: &str, partition: &str) -> u32 {
    grants
        .iter()
        .find(|g| g.subject == subject && g.partition == partition)
        .map(|g| normalize(g.rights))
        .unwrap_or(0)
}

pub fn allows(rights: u32, need: u32) -> bool {
    let held = normalize(rights);
    held & need == need
}

pub fn require(grants: &[Grant], subject: &str, partition: &str, need: u32) -> Result<()> {
    let rights = grants
        .iter()
        .find(|g| g.subject == subject && g.partition == partition)
        .map(|g| g.rights)
        .unwrap_or(0);
    if allows(rights, need) {
        Ok(())
    } else {
        Err(Error::Denied)
    }
}

/// GRANT may add only rights the grantor already holds, and cannot invent ADMIN.
pub fn grant_to(
    grants: &mut Vec<Grant>,
    grantor: &str,
    subject: &str,
    partition: &str,
    add: u32,
) -> Result<()> {
    require(grants, grantor, partition, GRANT)?;
    let held = grants
        .iter()
        .find(|g| g.subject == grantor && g.partition == partition)
        .map(|g| normalize(g.rights))
        .unwrap_or(0);
    let add = add & DELEGABLE & !ADMIN;
    if held & add != add {
        return Err(Error::Denied);
    }
    if let Some(existing) = grants
        .iter_mut()
        .find(|g| g.subject == subject && g.partition == partition)
    {
        existing.rights = normalize(existing.rights | add);
    } else {
        grants.push(Grant {
            subject: subject.to_string(),
            partition: partition.to_string(),
            rights: add,
        });
    }
    Ok(())
}

pub fn revoke_from(grants: &mut [Grant], grantor: &str, subject: &str, partition: &str, remove: u32) -> Result<()> {
    require(grants, grantor, partition, GRANT)?;
    let Some(existing) = grants.iter_mut().find(|g| g.subject == subject && g.partition == partition) else {
        return Err(Error::NotFound);
    };
    if existing.rights & ADMIN != 0 {
        return Err(Error::Denied);
    }
    existing.rights &= !remove;
    Ok(())
}
