//! Executable partition permission algebra (IMMORTALITAS Ch.7).

use alloc::string::String;
use alloc::vec::Vec;

use crate::access::{self, Grant};
use crate::error::{Error, Result};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PartitionRights {
    pub partition: String,
    pub rights: u32,
}

#[derive(Clone, Debug, Default)]
pub struct World {
    pub grants: Vec<Grant>,
}

impl World {
    pub fn grant(
        &mut self,
        grantor: &str,
        subject: &str,
        partition: &str,
        rights: u32,
    ) -> Result<()> {
        access::grant_to(&mut self.grants, grantor, subject, partition, rights)
    }

    pub fn revoke(
        &mut self,
        grantor: &str,
        subject: &str,
        partition: &str,
        rights: u32,
    ) -> Result<()> {
        access::revoke_from(&mut self.grants, grantor, subject, partition, rights)
    }

    pub fn require(&self, subject: &str, partition: &str, need: u32) -> Result<()> {
        access::require(&self.grants, subject, partition, need)
    }

    /// Container-level ops must not enlarge other partitions.
    pub fn assert_no_cross_partition_leak(
        &self,
        subject: &str,
        acted_on: &str,
        before: &[Grant],
    ) -> Result<()> {
        for g in &self.grants {
            if g.subject == subject && g.partition != acted_on {
                let old = before
                    .iter()
                    .find(|b| b.subject == subject && b.partition == g.partition)
                    .map(|b| b.rights)
                    .unwrap_or(0);
                if g.rights & !old != 0 {
                    return Err(Error::Denied);
                }
            }
        }
        Ok(())
    }
}

pub fn seed_owner(world: &mut World, owner: &str, partitions: &[&str]) {
    for p in partitions {
        world.grants.push(Grant {
            subject: String::from(owner),
            partition: String::from(*p),
            rights: access::OWNER_RIGHTS,
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn grant_does_not_expand_sibling_partition() {
        let mut w = World::default();
        seed_owner(&mut w, "owner", &["public", "private"]);
        let before = w.grants.clone();
        w.grant("owner", "reader", "public", access::READ).unwrap();
        w.assert_no_cross_partition_leak("reader", "public", &before)
            .unwrap();
        assert!(w.require("reader", "private", access::READ).is_err());
    }
}
