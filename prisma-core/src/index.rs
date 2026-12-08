//! Logical object and partition indexes for CORPUS 0.0.2.
//!
//! These are views over existing partition records. They do not introduce a new
//! on-disk container version. Sensitive content hashes from encrypted partitions
//! must not be copied into public projections.

use alloc::string::String;
use alloc::vec::Vec;

use crate::object::Record;
use crate::seal::Class;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PartitionIndexEntry {
    pub partition_id: String,
    pub class: Class,
    pub object_count: u64,
    pub encrypted: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ObjectIndexEntry {
    pub partition_id: String,
    pub object_id: [u8; 16],
    pub revision_id: [u8; 32],
    pub content_hash: [u8; 32],
    pub name: String,
    pub kind: String,
    pub object_type: String,
    pub body_len: u64,
    /// True when content_hash may be shown outside the partition trust boundary.
    pub content_hash_exportable: bool,
}

pub fn partition_index(
    partitions: &[(String, Class, usize)],
) -> Vec<PartitionIndexEntry> {
    partitions
        .iter()
        .map(|(id, class, count)| PartitionIndexEntry {
            partition_id: id.clone(),
            class: *class,
            object_count: *count as u64,
            encrypted: class.encrypted(),
        })
        .collect()
}

pub fn object_index(
    partition_id: &str,
    class: Class,
    records: &[Record],
) -> Vec<ObjectIndexEntry> {
    let exportable = !class.encrypted();
    let mut latest: Vec<ObjectIndexEntry> = Vec::new();
    for record in records {
        if let Some(existing) = latest.iter_mut().find(|e| e.object_id == record.id) {
            *existing = entry_from(partition_id, class, record, exportable);
        } else {
            latest.push(entry_from(partition_id, class, record, exportable));
        }
    }
    latest
}

fn entry_from(
    partition_id: &str,
    class: Class,
    record: &Record,
    exportable: bool,
) -> ObjectIndexEntry {
    let _ = class;
    ObjectIndexEntry {
        partition_id: String::from(partition_id),
        object_id: record.id,
        revision_id: record.revision,
        content_hash: record.content_hash,
        name: record.name.clone(),
        kind: record.kind.clone(),
        object_type: record.object_type.clone(),
        body_len: record.body.len() as u64,
        content_hash_exportable: exportable,
    }
}

/// Redact content hashes that must not leave an encrypted partition.
pub fn project_public(entries: &[ObjectIndexEntry]) -> Vec<ObjectIndexEntry> {
    entries
        .iter()
        .map(|e| {
            let mut out = e.clone();
            if !e.content_hash_exportable {
                out.content_hash = [0u8; 32];
            }
            out
        })
        .collect()
}
