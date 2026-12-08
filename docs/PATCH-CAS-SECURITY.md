# PATCH-CAS-SECURITY

Date: 2026-12-08  
Branch: `prisma-maxima-concordia`  
Implementation pin: **P2B `3504d92`** (`Container::patch_cas`)  
Flags: `production_clearance=false` · `live_market=0`

## API surface

`Container::patch_cas(subject, partition, id, new_bytes, chunk_size)` — incremental rewrite of CAS object chunk windows; returns `IncrementalPlan` with reuse stats.

CLI: `prisma patch-cas` (`prisma-cli/src/main.rs`).

## Security properties (claimed)

| Property | Mechanism |
|---|---|
| AuthZ | `require_current_auth`, `WRITE` on partition |
| Object kind | Rejects non-`cas.external` records |
| Chunk integrity | Sealed chunks + manifest `content_hash`; tamper fails read |
| Reuse policy | Unchanged windows may reuse prior sealed chunks (`plan_incremental_update`) |
| Cross-domain dedup | **Denied** by default (`cas_dedup` — intra-domain only) |
| Manifest advance | New revision appended; parent links prior revision |

## Adversarial scenarios

| Attack | Expected outcome |
|---|---|
| Patch without WRITE grant | `Denied` |
| Chunk window mismatch / wrong hash | No silent reuse; integrity error |
| Replay old manifest without matching chunks | Ignored on read (P1 i10) |
| Cross-partition chunk swap | Fails AAD (i09) |

## Commit ordering hazard

`patch_cas` may persist new chunks **before** `write_file` updates container manifest (same class as `import_cas`). Orphan chunks possible on crash — GC **isolation-only** (`CAS-LIFECYCLE-AUDIT.md`). Not claimed ACID across chunk dir + `.prsm` + sidecars.

## Non-claims

- No rollback of logical history beyond new revision chain
- No automatic GC in production namespaces
- Windows/Linux/Native: **NOT_TESTED**

## Evidence

- `prisma-core/src/container.rs` (`patch_cas`)
- `prisma-core/src/cas_incremental.rs`
- `prisma-core/tests/immortalitas_p2b_cas.rs::patch_cas_reuses_unchanged_chunks`
- `docs/CAS-INCREMENTAL-UPDATE.md`