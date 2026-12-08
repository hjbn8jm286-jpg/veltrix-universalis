# CAS-LIFECYCLE-SPEC

Date: 2026-12-08  
Branch: `prisma-maxima-immortalitas`  
Flags: `production_clearance=false` · `live_market=0`

Implementation: `prisma-core/src/cas_lifecycle.rs` (**isolation tests only**)

## Reference counts

`BlockRefCount` tracks sealed chunk hashes → `u32` refcount.

| Op | Behavior |
|---|---|
| `add_ref(hash)` | Increment (manifest links chunk) |
| `release(hash)` | Decrement; remove at zero |
| `orphans(live)` | Keys not in `live` manifest set |

## Garbage collection

`gc_isolated(namespace_ok, live)`:

- Runs **only** when `namespace_ok == true` (explicit isolation namespace flag)
- Drops refcount entries for hashes ∉ `live`
- Returns count removed

**Production default:** GC **off** unless operator enables for a dedicated test/store namespace. No implicit delete of chunks still referenced by another container’s external store without store-level policy.

## Commit boundaries

Orphan chunks after failed commit: P1 commit boundary rules (`CAS-REOPEN-INTEGRITY.md`) — P2 does not weaken.

## Cross-reference

- Incremental update may leave old chunks orphaned until GC
- Portable package export includes all live hashes — orphans excluded by validation