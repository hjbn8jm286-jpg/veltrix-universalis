# FORMAT-COMPATIBILITY-MATRIX

Date: 2026-12-08  
Branch: `prisma-maxima-concordia`  
Flags: `production_clearance=false` · `live_market=0`  
Ecosystem formal pin: **`57c5aa9` unchanged**

## Wire / container formats

| Operation | v1 (`PRSM`) | v2 research (`PRV2`) | Policy |
|---|---|---|---|
| **Read (production)** | Required | Research tooling only | v1 canonical for live containers |
| **Write (production)** | Required | **Forbidden** without explicit migrate | No silent PRV2 emit |
| **v1 reads PRV2 bytes** | **Reject** | N/A | `reject_v2_as_v1` / magic gate |
| **v2 tooling reads PRSM** | Via v1 path only | N/A | PRV2 codecs do not parse PRSM as PRV2 frame |
| **Unknown MAGIC / version** | **Reject** | **Reject** | No repair |
| **Explicit migrate v1→v2** | Source | Target | Isolated tool; mapping + new seals documented |
| **Export v2→v1** | Target | Source | **Mandatory loss report** (partitions, extensions, table rows) |
| **Silent migrate** | — | — | **Prohibited** |

### Research behaviors (CONCORDIA)

| Case | Behavior | Test pointer |
|---|---|---|
| PRV2 presented to v1 `Container::open` | **Reject** (magic / integrity) | `immortalitas_p2a_wire::production_v1_path_rejects_research_magic` |
| PRV2 candidate round-trip | Isolated encode/decode per architecture enum | `three_candidates_round_trip_isolated` |
| Malformed PRV2 frame | Reject; fuzz probes must not panic | `wire_v2/fuzz.rs` |
| Production write emits PRV2 | **Not implemented** — policy forbidden | Code review + format matrix |

## CAS packages

| Package | Read | Write | Missing chunk |
|---|---|---|---|
| Inline CAS manifest (v1 container) | Production | Production | Integrity / `NotFound` |
| External CAS store | Production | Production | `NotFound` / integrity |
| PRCP portable | Research | Research | **Reject** — no silent cross-domain fetch |

## Auth / HWM sidecars

| Triple | Rollback note |
|---|---|
| `.prsm` + `.auth` + `.hwm` | **I-DUAL-LIMIT OPEN** — consistent older triple restore locally undetectable without anchor/witness |

## Regression accounting (frozen figures)

| Track | Count | Pin |
|---|---:|---|
| P1 SIGILLUM | **101** | `0c5a4e9` |
| P2 IMMORTALITAS new | **22** | P2 tip / `201c779` evidence |
| P3 CONCORDIA | Placeholder in `FULL-REGRESSION-REPORT.md` | This branch |

Dev-side green ≠ VERITAS pass.

## Related

`WIRE-V2-SELECTION-REPORT.md` · `PRISMA-FORMAT-HIERARCHY.md` · `ECOSYSTEM-COMPATIBILITY-MATRIX.md`