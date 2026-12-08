# CONCORDIA Architecture (AETERNITAS P3)

Date: 2026-12-08  
Branch: `prisma-maxima-concordia`  
Hub: **#379**  
Flags: `production_clearance=false` · `live_market=0`

## Mission

Consolidate IMMORTALITAS P2 research into an evidence-based **documentation and acceptance layer** for format evolution (Wire v1/v2), CAS incremental/portable surfaces, sovereign reader maturity, partition security, persistence honesty, and ecosystem compatibility — **without** crowning Wire v2, repinning dependents, or claiming production clearance.

CONCORDIA is **not** a sovereign cloud disk and does not allocate Native ABI durability contracts (see `NATIVE-DURABILITY-DEPENDENCY.md`).

## Fixed pins (do not alter)

| Layer | Pin | Role |
|---|---|---|
| P1 feature | `ec05d89` | SIGILLUM security candidate |
| P1 evidence | `0c5a4e9` | Frozen regression + SHA256SUMS |
| P2A Wire v2 codecs | `e70bcdf` | Competitive A/B/C — no winner |
| P2B CAS patch/portable | `3504d92` | `patch_cas`, PRCP, lifecycle hooks |
| P2C limits/anchors | `dd53334` | I-DUAL-LIMIT + anchor labels |
| P2D reader CLI | `89261ed` | `vista` and evidence pack |
| P2 evidence reverify | `201c779` | Tip reverify after P2A–P2D |
| Ecosystem formal | `57c5aa9` | Dependents unchanged |

## Inheritance

P1: PairSeal (PRAU v2) · HighWater · AuthForward · Zones · Custodia · Persona  
P2: `wire_v2/` · `patch_cas` / portable · `trusted_anchor` maturity · CLI `vista`  
P3 (this branch): cross-cutting audits, matrices, VERITAS handoff, optional Wire v2 **conditional** research preference — formal standard deferred.

## Open obligations (unchanged)

| Item | Status |
|---|---|
| I-DUAL-LIMIT | **OPEN** |
| Hardware anti-rollback | **MODEL_ONLY** |
| Wire v2 production standard | **Not declared** |
| P1 independent VERITAS | **Parallel** — must not wait on P3 docs |

## Workstreams (P3)

1. Wire v2 selection report (comparison only; see `WIRE-V2-SELECTION-REPORT.md`)
2. Format hierarchy without version conflation (`PRISMA-FORMAT-HIERARCHY.md`)
3. Security audits: partitions, patch CAS, portable package, reader privacy
4. Persistence call chain honesty + multi-file commit matrix
5. Ecosystem + security baseline matrices (no invented live integrations)
6. VISTA acceptance (CLI real; GUI/Native pending)
7. VERITAS handoff + parallel P1 review package

## Exit criteria — Ch.24–26 (sovereign reader & format closure docs)

Ch.24–26 in program terms: sovereign reader UX, format evolution documentation, VERITAS-ready evidence. **CONCORDIA P3 exit** means all of:

| # | Criterion | Evidence |
|---|---|---|
| E1 | CLI `vista` lists granted partitions/objects only | `89261ed` · `VISTA-ACCEPTANCE.md` |
| E2 | Wire v2 documented; **no** forced standard | `WIRE-V2-SELECTION-REPORT.md` |
| E3 | v1/v2/CAS compatibility matrix current | `FORMAT-COMPATIBILITY-MATRIX.md` |
| E4 | Partition + patch + portable security audits published | `PARTITION-*`, `PATCH-CAS-*`, `PORTABLE-*` |
| E5 | Persistence chain documented; Native durability not claimed | `PERSISTENCE-CALL-CHAIN.md` |
| E6 | I-DUAL-LIMIT boundary restated **OPEN** | `I-DUAL-LIMIT-BOUNDARY.md` |
| E7 | Trusted anchor maturity matrix | `TRUSTED-ANCHOR-EVIDENCE-MATRIX.md` |
| E8 | Ecosystem pin stays `57c5aa9` unless founder + VERITAS | `ECOSYSTEM-COMPATIBILITY-MATRIX.md` |
| E9 | P1 **101** / P2 **22** regression figures preserved | `FULL-REGRESSION-REPORT.md` |
| E10 | `production_clearance=false` · `live_market=0` | Flags unchanged |

**Not required for P3 doc exit:** GUI reader, Native reader, Wire v2 crowning, production_clearance promotion, ecosystem auto-repin.

## Related

`IMMORTALITAS-ARCHITECTURE.md` · `VERITAS-HANDOFF.md` · `CLI-READER-SPEC.md`