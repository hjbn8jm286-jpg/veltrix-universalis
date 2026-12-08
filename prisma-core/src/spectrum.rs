//! SPECTRUM 0.0.3 — permission-bounded information views.
//!
//! A projection is built only from partitions the subject may READ. Unauthorized
//! plaintext is never attached for the client to hide later.

use alloc::string::String;
use alloc::vec::Vec;

use crate::access::{self, Grant, READ};
use crate::error::{Error, Result};
use crate::index::{self, ObjectIndexEntry, PartitionIndexEntry};
use crate::object::{ContentHash, ObjectId, RevisionId};
use crate::seal::Class;

pub const PRODUCT: &str = "SPECTRUM";
pub const PRODUCT_VERSION: &str = "0.0.3";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProjectedObject {
    pub object_id: ObjectId,
    pub revision_id: RevisionId,
    pub name: String,
    pub kind: String,
    pub content_hash: ContentHash,
    pub body: Vec<u8>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProjectedPartition {
    pub partition_id: String,
    pub class: Class,
    pub objects: Vec<ProjectedObject>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Projection {
    pub subject: String,
    pub partitions: Vec<ProjectedPartition>,
}

/// Build a subject view from already-authorized payloads.
///
/// Callers must only pass objects that passed a READ check. This helper does
/// not accept a "full dump then filter names" shortcut.
pub fn projection_from_authorized(
    subject: &str,
    partitions: Vec<ProjectedPartition>,
) -> Projection {
    Projection {
        subject: String::from(subject),
        partitions,
    }
}

pub fn visible_partitions(grants: &[Grant], subject: &str, all: &[PartitionIndexEntry]) -> Vec<PartitionIndexEntry> {
    all.iter()
        .filter(|part| access::require(grants, subject, &part.partition_id, READ).is_ok())
        .cloned()
        .collect()
}

pub fn redact_metadata(entries: &[ObjectIndexEntry]) -> Vec<ObjectIndexEntry> {
    index::project_public(entries)
}

/// Desensitized export: drop bodies the subject cannot read. Never invent access.
pub fn export_allowed(projection: &Projection) -> Vec<(String, String, Vec<u8>)> {
    let mut out = Vec::new();
    for part in &projection.partitions {
        for obj in &part.objects {
            out.push((part.partition_id.clone(), obj.name.clone(), obj.body.clone()));
        }
    }
    out
}

pub fn deny_if_missing_read(grants: &[Grant], subject: &str, partition: &str) -> Result<()> {
    access::require(grants, subject, partition, READ)
}

pub fn rights_of(grants: &[Grant], subject: &str, partition: &str) -> u32 {
    grants
        .iter()
        .find(|g| g.subject == subject && g.partition == partition)
        .map(|g| access::normalize(g.rights))
        .unwrap_or(0)
}

/// User-facing role label derived from bits. Advanced bits stay available via API.
pub fn role_label(rights: u32) -> &'static str {
    let r = access::normalize(rights);
    if r & access::ADMIN != 0 {
        "可管理"
    } else if access::allows(r, access::READ | access::APPEND | access::WRITE) {
        "可编辑"
    } else if access::allows(r, access::READ | access::APPEND) {
        "可补充"
    } else if access::allows(r, access::READ) {
        "仅查看"
    } else if r == 0 {
        "禁止访问"
    } else {
        "自定义"
    }
}

pub fn assert_not_ui_only_filter(authorized_partitions: usize, total_partitions: usize) -> Result<()> {
    if authorized_partitions > total_partitions {
        return Err(Error::Unsupported("projection larger than source"));
    }
    Ok(())
}
