//! Prisma Genesis 0.0.1, host core.
//!
//! This crate is an independent prototype. It is not linked into the VOS
//! kernel or the Puritas image. The identity adapter is `test-not-vid`.

pub mod access;
pub mod container;
pub mod error;
pub mod identity;
pub mod object;
pub mod pbe;
pub mod seal;

pub use access::{Grant, ADMIN, APPEND, GRANT, READ, WRITE};
pub use container::{recover, write_atomic, Container, Inspection};
pub use error::{Error, Result};
pub use identity::{TestSubject, ADAPTER};
pub use pbe::Value;
