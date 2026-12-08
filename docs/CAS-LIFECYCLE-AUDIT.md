# CAS-LIFECYCLE-AUDIT

Date: 2026-12-08  
Branch: `prisma-maxima-concordia`  
Module: `prisma-core/src/cas_lifecycle.rs` (P2B `3504d92`)  
Flags: `production_clearance=false` · `live_market=0`

## Scope

Reference counting and garbage collection for external CAS chunk hashes — **audit of isolation-only GC policy**.

## Refcount model

`BlockRefCount`: sealed chunk hash → `u32`.

| Operation | Behavior |
|---|---|
| `add_ref` | Increment on manifest link |
| `release` | Decrement; remove at zero |
| `orphans(live)` | Keys not in live manifest set |

## GC policy — isolation only

`gc_isolated(namespace_ok, live)`:

- Runs **only** when `namespace_ok == true` (explicit isolation namespace)
- Removes refcount entries for hashes ∉ `live`
- Returns count removed

**Production default: GC OFF.** No implicit delete of chunks referenced by another container’s store. No cross-container sweep without operator policy.

## Security rationale

| Risk | Mitigation |
|---|---|
| Cross-container dedup oracle | Default deny cross-domain reuse (`cas_dedup`) |
| Premature delete of live data | GC gated on isolation flag + explicit `live` set |
| Orphan chunks after failed commit | Remain on disk until isolated GC — P1 reopen rules unchanged |

## Test evidence

`cas_lifecycle::tests::gc_requires_isolation_flag` — GC without isolation flag does not delete.

## Non-claims

- No automatic background GC thread in Host
- No secure erase / crypto-shred of chunk files
- Incremental `patch_cas` may leave orphans until operator runs isolated GC in test namespaces

## Related

`docs/CAS-LIFECYCLE-SPEC.md` · `docs/CAS-DEDUPLICATION-SECURITY.md` · `docs/PATCH-CAS-SECURITY.md`