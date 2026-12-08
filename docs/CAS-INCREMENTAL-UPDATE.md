# CAS-INCREMENTAL-UPDATE

Date: 2026-12-08  
Branch: `prisma-maxima-immortalitas`  
Flags: `production_clearance=false` · `live_market=0`

## API

| Symbol | Location | Role |
|---|---|---|
| `plan_incremental_update` | `prisma-core/src/cas_incremental.rs` | Diff chunk windows; reuse sealed hashes when plaintext unchanged |
| `Container::patch_cas` | `prisma-core/src/container.rs` | Apply plan + commit manifest update |

## Algorithm (summary)

1. Verify `previous` manifest matches `previous_plain` (`content_hash`, `total_len`).
2. Walk `new_bytes` in `chunk_size` windows aligned with prior plaintext.
3. If window bytes equal prior window → reuse `previous.sealed_chunk_hashes[i]` (no store write).
4. Else → `seal_cas_chunk`, `store.put`, count rewrite.
5. Emit `IncrementalPlan { previous, next, rewritten_chunks, reused_chunks, bytes_rewritten }`.

Does **not** claim optimal binary diff or content-defined chunking — fixed window only.

## Write amplification measurement

Use plan counters (not wall clock alone):

| Metric | Field | Interpretation |
|---|---|---|
| Chunks reused | `reused_chunks` | Avoided seal + store put |
| Chunks rewritten | `rewritten_chunks` | New AEAD + IO |
| Plain bytes touched | `bytes_rewritten` | Upper bound payload work |

**Write amplification (research definition):**

```
WA_chunk = (rewritten_chunks + reused_chunks) / max(1, rewritten_chunks)
```

(or compare `bytes_rewritten` vs `|new_bytes - previous_plain|` delta for byte-oriented WA)

Tests: `prisma-core/tests/immortalitas_p2b_cas.rs::patch_cas_reuses_unchanged_chunks`.

## Security inheritance

Chunk crypto unchanged from P1: partition-bound CAS key, manifest self-bind. Incremental path must not reuse a sealed hash when plaintext window differs (integrity error on mismatch).

## Status

Research on `prisma-maxima-immortalitas`. Not a production clearance item.