//! CORPUS 0.0.2 product constants and compatibility policy.
//!
//! Wire format remains Prisma container version 1 (`PRSM`). Existing Genesis
//! 0.0.1 containers must open unchanged. This module records the product stage,
//! not a new incompatible file version.

/// Last frozen CORPUS stage label (Phase A). SPECTRUM keeps the same wire version.
pub const PRODUCT: &str = "CORPUS";
pub const PRODUCT_VERSION: &str = "0.0.2";

/// Current LUMEN SOVEREIGN product stage (workspace tip).
pub const STAGE: &str = "CIRCULATIO";
pub const STAGE_VERSION: &str = "0.0.6";

/// On-disk container major version. Unchanged from Genesis 0.0.1.
pub const WIRE_VERSION: u16 = 1;

/// Canonical file suffix. Writes must use this.
pub const SUFFIX_CANONICAL: &str = "prsm";

/// Historical candidate suffix. Not written. Not accepted as a distinct format.
/// A future authorized alias may accept `.prisma` only when the file magic is
/// still `PRSM` and `WIRE_VERSION` matches; until then open paths reject it.
pub const SUFFIX_CANDIDATE: &str = "prisma";

/// Magic bytes. Little-endian layout elsewhere.
pub const MAGIC: &[u8; 4] = b"PRSM";

/// Returns true when `path` uses the canonical `.prsm` suffix (case-sensitive).
pub fn is_canonical_suffix(path: &str) -> bool {
    path.ends_with(".prsm")
}

/// Candidate `.prisma` suffix is recognized for policy discussion only.
pub fn is_candidate_suffix(path: &str) -> bool {
    path.ends_with(".prisma")
}

/// Open-path suffix policy for CORPUS 0.0.2: only `.prsm`.
pub fn accept_open_suffix(path: &str) -> bool {
    is_canonical_suffix(path)
}
