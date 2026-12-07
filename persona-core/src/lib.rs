//! Persona 0.0.2. Four entity records can share one runtime process.
//! Possession checks use Ed25519. They do not grant rights by themselves.

#![no_std]

extern crate alloc;

pub mod address;
pub mod entity;
pub mod protocol;
pub mod runtime;
pub mod scenario;
pub mod vid;

pub use scenario::{run_loop, LoopReport};
