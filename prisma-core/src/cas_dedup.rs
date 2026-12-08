//! CAS deduplication security boundaries (IMMORTALITAS Ch.14).

use alloc::collections::BTreeSet;

use crate::error::{Error, Result};

/// Security domain for dedup eligibility — cross-domain sharing is forbidden
/// by default.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct DedupDomain {
    pub container_id: [u8; 16],
    pub partition: alloc::string::String,
}

#[derive(Clone, Debug, Default)]
pub struct DedupPolicy {
    /// Allowed same-domain hash reuse only.
    pub allow_intra_domain: bool,
}

impl DedupPolicy {
    pub fn default_sovereign() -> Self {
        Self {
            allow_intra_domain: true,
        }
    }

    pub fn may_reuse(
        &self,
        query_domain: &DedupDomain,
        existing_domain: &DedupDomain,
        _content_hash: &[u8; 32],
    ) -> Result<()> {
        if query_domain == existing_domain {
            if self.allow_intra_domain {
                return Ok(());
            }
            return Err(Error::Denied);
        }
        // Cross-domain: deny even existence confirmation via shared store.
        Err(Error::Denied)
    }
}

#[derive(Default)]
pub struct DomainIndex {
    pub owned: BTreeSet<(DedupDomain, [u8; 32])>,
}

impl DomainIndex {
    pub fn insert(&mut self, domain: DedupDomain, hash: [u8; 32]) {
        self.owned.insert((domain, hash));
    }

    pub fn domains_for_hash(&self, hash: &[u8; 32]) -> BTreeSet<DedupDomain> {
        self.owned
            .iter()
            .filter(|(_, h)| h == hash)
            .map(|(d, _)| d.clone())
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cross_domain_reuse_denied() {
        let policy = DedupPolicy::default_sovereign();
        let a = DedupDomain {
            container_id: [1u8; 16],
            partition: "private".into(),
        };
        let b = DedupDomain {
            container_id: [2u8; 16],
            partition: "private".into(),
        };
        assert_eq!(
            policy.may_reuse(&a, &b, &[0u8; 32]).err(),
            Some(Error::Denied)
        );
        assert!(policy.may_reuse(&a, &a, &[0u8; 32]).is_ok());
    }
}
