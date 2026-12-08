# WIRE-V2-SELECTION-REPORT

Date: 2026-12-08  
Branch: `prisma-maxima-concordia`  
P2A pin: `e70bcdf`  
Status: **Research comparison — formal crowning deferred**  
Flags: `production_clearance=false` · `live_market=0`

## Policy

- Wire v2 is **not** a completed formal standard.
- **No forced freeze** on candidate A, B, or C.
- Formal crowning waits for: (1) metadata side-channel review against product leakage goals, and (2) Native encode/decode cost evidence on target platforms.
- Production containers remain Wire v1 (`PRSM`).

## Shared framing (all candidates)

`MAGIC=PRV2`, `VERSION=2`, `codec::frame` — `prisma-core/src/wire_v2/`. v1 loaders **reject** PRV2 (`reject_v2_as_v1`).

## Comparison table

| Dimension | A Fixed five (`candidate_a`) | B Extensible table (`candidate_b`) | C Layered envelope (`candidate_c`) |
|---|---|---|---|
| Partition model | Exactly 5 sealed slots (`alpha`…`epsilon`) | Table ≤64 rows: id, `key_id`, `policy_flags` | `inner_v1` + named `outer_layers` |
| Crypto isolation | Strong per fixed slot | Strong per row key | Mixed: inner shares v1 envelope trust |
| Extensibility | Weak — new domains need new architecture enum | Strong — additive rows + `table_version` | Strong outer layers; inner v1 frozen |
| Parse / attack surface | Low — fixed layout | Moderate — duplicate-id reject, bounds | Moderate — inner intentionally opaque |
| Metadata leakage | Five presence + sizes visible | ids, flags, sizes visible | Inner may mirror v1 leakage; outer names visible |
| v1 tooling coexistence | Migrate-only | Migrate-only | **Best** read path for legacy inner |
| Large objects | CAS path unchanged | Same | Same |
| Native cost (Host only tested) | Lower encode/decode | Variable table — moderate | Copy inner + layers — moderate |
| Fuzz / tests | `immortalitas_p2a_wire` | Same | Same |

## Conditional research preference (not a standard)

**IF** program accepts visible partition-table metadata and wants dynamic partition add/remove without re-architecting the five-slot enum, **B (Extensible Partition Table)** is the **preferred research direction** for the next integration experiments — **CONDITIONAL** label only.

**A** remains competitive where fixed five domains and minimal parser are prioritized.  
**C** remains competitive where v1 inner coexistence and additive outer policy matter more than table expressiveness.

## Deferred until evidence

| Gate | Blocks crowning |
|---|---|
| Metadata side-channel review | Leakage budget vs sovereign reader privacy |
| Native cost profile | Windows/Linux/Native **NOT_TESTED** for v2 codecs |
| Explicit migrate tool + loss report | v1→v2 and v2→v1 field mapping signed off |

## Non-decision record

IMMORTALITAS P2A (`e70bcdf`) intentionally shipped **three** codecs without a winner. CONCORDIA restates that stance; preference for B does **not** select B for production emit.

## Evidence

- Code: `prisma-core/src/wire_v2/candidate_{a,b,c}.rs`
- Tests: `prisma-core/tests/immortalitas_p2a_wire.rs`
- Fuzz: `prisma-core/src/wire_v2/fuzz.rs`
- Prior detail: `docs/WIRE-V2-CANDIDATES.md`