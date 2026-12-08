//! Logical five-zone overlay on PRSM v1 three partitions (MAXIMA S1-B).
//!
//! Does **not** change wire version. Charter zones are object-name prefixes
//! inside existing sealed partitions. Wire v2 five-partition design remains a
//! competing candidate in docs/MAXIMA-SHORTFALL-UPGRADE.md (S1-A).

use alloc::string::String;
use alloc::vec::Vec;

use crate::error::{Error, Result};

pub const STAGE: &str = "MAXIMA-LOGICAL-ZONES";
pub const STAGE_VERSION: &str = "0.1.0-candidate";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Zone {
    PublicInfo,
    Engineering,
    Tasks,
    PrivateTest,
    Audit,
}

impl Zone {
    pub fn as_str(self) -> &'static str {
        match self {
            Zone::PublicInfo => "public-info",
            Zone::Engineering => "engineering",
            Zone::Tasks => "tasks",
            Zone::PrivateTest => "private-test",
            Zone::Audit => "audit",
        }
    }

    pub fn parse(text: &str) -> Result<Self> {
        match text {
            "public-info" | "public" => Ok(Zone::PublicInfo),
            "engineering" => Ok(Zone::Engineering),
            "tasks" => Ok(Zone::Tasks),
            "private-test" => Ok(Zone::PrivateTest),
            "audit" => Ok(Zone::Audit),
            _ => Err(Error::Unsupported("unknown zone")),
        }
    }

    /// Storage partition under PRSM v1.
    pub fn storage_partition(self) -> &'static str {
        match self {
            Zone::PublicInfo => "public",
            Zone::Engineering | Zone::Tasks | Zone::PrivateTest => "private",
            Zone::Audit => "restricted",
        }
    }

    pub fn object_prefix(self) -> &'static str {
        match self {
            Zone::PublicInfo => "zone/public/",
            Zone::Engineering => "zone/engineering/",
            Zone::Tasks => "zone/tasks/",
            Zone::PrivateTest => "zone/private-test/",
            Zone::Audit => "zone/audit/",
        }
    }

    pub fn object_name(self, leaf: &str) -> Result<String> {
        if leaf.is_empty() || leaf.contains('/') || leaf.contains('\0') {
            return Err(Error::BadLength);
        }
        let mut name = String::from(self.object_prefix());
        name.push_str(leaf);
        Ok(name)
    }

    pub fn from_object_name(name: &str) -> Option<Self> {
        for zone in [
            Zone::PublicInfo,
            Zone::Engineering,
            Zone::Tasks,
            Zone::PrivateTest,
            Zone::Audit,
        ] {
            if name.starts_with(zone.object_prefix()) {
                return Some(zone);
            }
        }
        None
    }
}

/// I-ZONE-ISO helper: which zones are visible given storage-partition READ rights.
pub fn visible_zones(can_read_public: bool, can_read_private: bool, can_read_restricted: bool) -> Vec<Zone> {
    let mut out = Vec::new();
    if can_read_public {
        out.push(Zone::PublicInfo);
    }
    if can_read_private {
        out.push(Zone::Engineering);
        out.push(Zone::Tasks);
        out.push(Zone::PrivateTest);
    }
    if can_read_restricted {
        out.push(Zone::Audit);
    }
    out
}

pub fn filter_names_for_zone<'a>(names: &'a [String], zone: Zone) -> Vec<&'a str> {
    let prefix = zone.object_prefix();
    names
        .iter()
        .filter(|n| n.starts_with(prefix))
        .map(|n| n.as_str())
        .collect()
}
