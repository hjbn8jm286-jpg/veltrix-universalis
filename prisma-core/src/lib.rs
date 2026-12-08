//! Prisma CORPUS 0.0.2 (LUMEN SOVEREIGN Phase A).
//!
//! Wire format remains Genesis container version 1 (`PRSM`). Existing 0.0.1
//! containers must open unchanged. The byte format is available without std so
//! a VOS EL0 program can use it. File helpers stay behind the `std` feature.
//! `test-not-vid` remains the container adapter. `native-vid` only checks an
//! Ed25519 possession proof.

#![cfg_attr(not(feature = "std"), no_std)]

extern crate alloc;

pub mod access;
pub mod chunk;
pub mod corpus;
#[cfg(feature = "std")]
pub mod container;
pub mod error;
pub mod identity;
pub mod index;
pub mod vid;
pub mod object;
pub mod pbe;
pub mod portable;
pub mod seal;
pub mod witness;

pub use access::{
    Grant, ADMIN, APPEND, CREATE, DELETE, GRANT, READ, REVOKE, WRITE,
};
pub use chunk::{ChunkManifest, DEFAULT_CHUNK_SIZE};
pub use corpus::{PRODUCT, PRODUCT_VERSION, WIRE_VERSION};
#[cfg(feature = "std")]
pub use container::{recover, recover_policy, write_atomic, Container, Inspection};
pub use error::{Error, Result};
pub use identity::{TestSubject, ADAPTER};
pub use object::{ContentHash, IdentityTriple, ObjectId, RevisionId};
pub use vid::{VidKey, VidRegistry, NATIVE_ADAPTER};
pub use pbe::Value;
