//! CAS lifecycle reference counting (IMMORTALITAS Ch.15) — isolation tests only.

use alloc::collections::BTreeMap;
use alloc::vec::Vec;

use crate::error::{Error, Result};

#[derive(Clone, Debug, Default)]
pub struct BlockRefCount {
    map: BTreeMap<[u8; 32], u32>,
}

impl BlockRefCount {
    pub fn add_ref(&mut self, hash: [u8; 32]) {
        *self.map.entry(hash).or_insert(0) += 1;
    }

    pub fn release(&mut self, hash: &[u8; 32]) -> Result<u32> {
        let Some(v) = self.map.get_mut(hash) else {
            return Err(Error::NotFound);
        };
        *v = v.saturating_sub(1);
        let left = *v;
        if left == 0 {
            self.map.remove(hash);
        }
        Ok(left)
    }

    pub fn orphans(&self, live: &[[u8; 32]]) -> Vec<[u8; 32]> {
        self.map
            .keys()
            .filter(|h| !live.iter().any(|l| l == *h))
            .copied()
            .collect()
    }

    /// GC only when explicitly enabled for an isolation namespace.
    pub fn gc_isolated(&mut self, namespace_ok: bool, live: &[[u8; 32]]) -> Result<usize> {
        if !namespace_ok {
            return Err(Error::Denied);
        }
        let drop: Vec<_> = self.orphans(live);
        let n = drop.len();
        for h in drop {
            self.map.remove(&h);
        }
        Ok(n)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gc_requires_isolation_flag() {
        let mut rc = BlockRefCount::default();
        rc.add_ref([1u8; 32]);
        rc.add_ref([2u8; 32]);
        assert_eq!(rc.gc_isolated(false, &[[1u8; 32]]).err(), Some(Error::Denied));
        assert_eq!(rc.gc_isolated(true, &[[1u8; 32]]).unwrap(), 1);
    }
}
