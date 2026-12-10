//! Prisma CIRCULATIO tip (LUMEN SOVEREIGN Phase E) with SPECTRUM/CORPUS retained.
//!
//! Wire format remains Genesis container version 1 (`PRSM`). Older containers
//! must open unchanged. The byte format is available without std so a VOS EL0
//! program can use it. File helpers stay behind the `std` feature.

#![cfg_attr(not(feature = "std"), no_std)]

extern crate alloc;

pub mod access;
pub mod blind;
pub mod cas_dedup;
pub mod cas_incremental;
pub mod cas_lifecycle;
pub mod cas_portable;
pub mod chunk;
pub mod chunk_store;
pub mod circulatio;
pub mod commit_journal;
pub mod corpus;
#[cfg(feature = "std")]
pub mod container;
#[cfg(feature = "std")]
pub mod durable;
pub mod error;
#[cfg(feature = "std")]
pub mod external_witness;
pub mod highwater;
pub mod identity;
pub mod index;
pub mod partition_model;
pub mod proposal;
pub mod spectrum;
pub mod trusted_anchor;
pub mod vid;
pub mod object;
pub mod pbe;
pub mod portable;
pub mod seal;
#[cfg(feature = "std")]
pub mod universalis;
pub mod wire_v2;
pub mod witness;
pub mod zone;

pub use access::{
    Grant, ADMIN, APPEND, CREATE, DELETE, GRANT, OWNER_RIGHTS, READ, REVOKE, WRITE,
};
pub use blind::{BlindReceipt, MAX_BLIND_BODY};
pub use chunk::{ChunkManifest, DEFAULT_CHUNK_SIZE};
pub use circulatio::{TransferManifest, STAGE as CIRCULATIO_STAGE, STAGE_VERSION as CIRCULATIO_VERSION};
pub use corpus::{PRODUCT, PRODUCT_VERSION, STAGE, STAGE_VERSION, WIRE_VERSION};
#[cfg(feature = "std")]
pub use container::{recover, recover_policy, write_atomic, Container, Inspection};
pub use error::{Error, Result};
pub use identity::{TestSubject, ADAPTER};
pub use object::{ContentHash, IdentityTriple, ObjectId, RevisionId};
pub use proposal::{Proposal, STATUS_PENDING};
pub use spectrum::{Projection, ProjectedObject, ProjectedPartition};
pub use vid::{VidKey, VidRegistry, NATIVE_ADAPTER};
pub use pbe::Value;
