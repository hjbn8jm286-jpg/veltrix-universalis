# PRISMA-FORMAT-HIERARCHY

Date: 2026-12-08  
Branch: `prisma-maxima-concordia`  
Ecosystem pin: `57c5aa9` (unchanged)

Layers are **distinct artifacts** — do not conflate version numbers across layers.

## Stack (bottom → top)

```
┌─────────────────────────────────────────┐
│ Persona / Autonomia (application files) │
├─────────────────────────────────────────┤
│ Portable Package PRCP (object handoff)  │
├─────────────────────────────────────────┤
│ External CAS chunk store (dir by hash)  │
├─────────────────────────────────────────┤
│ Cryptographic partitions (per-container) │
├─────────────────────────────────────────┤
│ Logical Zones (authorization grouping)   │
├─────────────────────────────────────────┤
│ Wire body: PRSM v1 OR PRV2 research     │
├─────────────────────────────────────────┤
│ PRAU v2 / PairSeal (auth sidecar)        │
├─────────────────────────────────────────┤
│ HighWater (.hwm) + Custodia L0–L4 policy │
└─────────────────────────────────────────┘
```

## Wire formats

| ID | MAGIC | Production | Notes |
|---|---|---|---|
| **Wire v1** | `PRSM` | **Yes** | Format version `u16=1` in header — see `PRISMA-FORMAT.md` |
| **Wire v2 research** | `PRV2` | **No** | `VERSION=2` in v2 header — candidates A/B/C only; not interchangeable with v1 version field |

PRV2 `VERSION=2` ≠ PRSM container `u16=1`. Tools must gate on **MAGIC** first.

## PRAU / PairSeal

Auth sidecar `.auth` encodes generation, revocations, optional container MAC binding — orthogonal to wire magic. Key schedule ≥2 paths use PairSeal witness encoding (`witness::encode_pair`). Not a wire layer version bump.

## Logical Zones

Named authorization groupings over partitions and grants (P1). Zones do not change on-disk wire magic; they affect policy evaluation and CAS domain boundaries.

## Cryptographic partitions

Container body partitions (`public` / `private` / `restricted` in v1; research tables or fixed five in PRV2 candidates). Each encrypted partition has distinct data keys and AAD — see `CRYPTOGRAPHIC-PARTITION-MODEL.md`, `PARTITION-KEY-ISOLATION.md`.

Wire v2 **partition count/layout** is a research choice (A/B/C), not merged into PRSM v1 semantics.

## External CAS

Chunk store beside container path (`DirChunkStore`). Manifest record **inside** container references chunk hashes; chunks are separate files. Manifest hash ≠ payload content hash semantics (P1 SIGILLUM).

## Portable Package (PRCP)

Self-contained export: `MAGIC=PRCP`, `VERSION=1` — **package** format, not container wire. See `CAS-PORTABLE-PACKAGE.md`. Distinct from PRV2 and PRSM.

## Custodia L0–L4

Policy ladder for KDF, TEST_ONLY rejection, and operational custody review scope (`CUSTODIA-AUTH.md`, `CUSTODIA-REVIEW-SCOPE.md`). Custodia level is **deployment policy**, not a wire version.

| Level | Typical meaning (summary) |
|---|---|
| L0 | Genesis / format literacy |
| L1 | Host test adversarial suites |
| L2 | Sidecar + generation checks |
| L3 | require_highwater enforcement |
| L4 | Independent review / production_clearance gate (not granted) |

## Persona

`persona-core` sovereign files and meeting subjects sit above Container API. Persona format revisions are tracked separately (e.g. Autonomia 0.0.5) — not PRSM `u16` version.

## Read order for implementers

1. Gate MAGIC (`PRSM` vs `PRV2` vs `PRCP`)
2. Parse layer-specific version field for that artifact only
3. Never assume one global “Prisma version” integer