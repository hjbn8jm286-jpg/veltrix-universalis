//! Persona 0.0.4 (LUMEN SOVEREIGN Phase C).
//!
//! Four entity records can share one runtime process. File subjects bind to
//! Prisma containers through [`file_subject`] without a second runtime.
//! Possession checks use Ed25519. They do not grant rights by themselves.

#![no_std]

extern crate alloc;

pub mod address;
pub mod entity;
pub mod file_subject;
pub mod protocol;
pub mod runtime;
pub mod scenario;
pub mod vid;

pub use file_subject::{
    FileBinding, FileQuery, FileReply, FileSubjectService, PackageView, ReplyCode, STAGE,
    STAGE_VERSION,
};
pub use scenario::{run_loop, LoopReport};
