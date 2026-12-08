//! Persona 0.0.5 workspace tip (LUMEN SOVEREIGN Phase D AUTONOMIA).
//!
//! Four entity records can share one runtime process. File subjects bind to
//! Prisma containers through [`file_subject`] without a second runtime.
//! [`autonomia`] enforces owner-delegated dynamic grants. Possession checks use
//! Ed25519. They do not grant rights by themselves.

#![no_std]

extern crate alloc;

pub mod address;
pub mod autonomia;
pub mod entity;
pub mod file_subject;
pub mod meeting_file;
pub mod protocol;
pub mod runtime;
pub mod scenario;
pub mod vid;

pub use autonomia::{
    AutonomiaEngine, AuthRequest, Decision, GrantKind, OwnerDelegation, STAGE as AUTONOMIA_STAGE,
    STAGE_VERSION as AUTONOMIA_VERSION,
};
pub use file_subject::{
    FileBinding, FileQuery, FileReply, FileSubjectService, PackageView, ReplyCode, STAGE,
    STAGE_VERSION,
};
pub use scenario::{run_loop, LoopReport};
