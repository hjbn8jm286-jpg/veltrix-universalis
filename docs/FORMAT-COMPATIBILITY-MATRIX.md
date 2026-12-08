# FORMAT-COMPATIBILITY-MATRIX

Date: 2026-12-08  
Branch: `prisma-maxima-immortalitas`  
Flags: `production_clearance=false` · `live_market=0`

Ecosystem formal pin: **`57c5aa9` unchanged** — no auto-repin of dependents.

## Wire / container formats

| Operation | v1 (`PRSM`) | v2 research (`PRV2`) | Policy |
|---|---|---|---|
| **Read (production)** | Required | Optional research tooling only | v1 is canonical for live containers |
| **Write (production)** | Required | **Forbidden** without explicit migrate | No silent emit of PRV2 |
| **Read v2 as v1** | **Reject** | N/A | `reject_v2_as_v1` |
| **Unknown version** | **Reject** | **Reject** | No repair |
| **Explicit migrate v1→v2** | Source | Target | Isolated tool; documents field mapping + new seals |
| **Export v2→v1** | Target | Source | **Loss report** mandatory (partitions, extensions, table rows) |
| **Silent migrate** | — | — | **Prohibited** |

## CAS packages

| Package | Read | Write | Missing chunk |
|---|---|---|---|
| Inline manifest (v1) | Production | Production | Integrity error |
| External CAS store | Production | Production | `NotFound` / integrity |
| PRCP portable (`PRCP`) | Research | Research | **Reject** open — see `CAS-PORTABLE-PACKAGE.md` |

## Auth / HWM sidecars

| Triple | Consistent rollback |
|---|---|
| `.prsm` + `.auth` + `.hwm` | **I-DUAL-LIMIT OPEN** — local files alone cannot prevent consistent older triple restore |

Migration tools must not imply rollback resistance without anchor upgrades.

## P1 vs P2 regression counts

- P1 historical total: **101** — see `FULL-REGRESSION-REPORT.md` (frozen on evidence `0c5a4e9`).
- P2 suites tracked separately (IMMORTALITAS placeholder section).

## Related

- `docs/WIRE-COMPATIBILITY-MATRIX.md` (AETERNITAS)
- `docs/ECOSYSTEM-COMPATIBILITY.md` (IMMORTALITAS)
- `docs/CANONICAL-ENCODING-SPEC.md`