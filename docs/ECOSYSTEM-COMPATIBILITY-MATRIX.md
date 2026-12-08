# ECOSYSTEM-COMPATIBILITY-MATRIX

Date: 2026-12-08  
Branch: `prisma-maxima-concordia`  
Formal ecosystem pin: **`57c5aa9`** — no auto-repin  
Flags: `production_clearance=false` · `live_market=0`

## Consumers (documentation stance only — no invented live integrations)

| Consumer | Pin / mode | CONCORDIA / Prisma action |
|---|---|---|
| **Evolutio** Core | `57c5aa9` | Isolate compat tests; do not mutate dependent workspace |
| **Application Fabric** | Live sovereign combo (external) | Host ≠ Native; checklist only |
| **FORGE** | LIVE_PARTIAL (external) | Preserve seal/verify/grant/read/revoke/deny bounds |
| **V-Lens** | Meeting vistas (external) | No auto full-file load of containers |
| **AURUM** | Legal interfaces (external) | No CAS path/key leakage across trust domains |
| **V-Mail** | Guest/legal path (external) | Durability gaps tracked separately (Hub #378 class); not closed by CONCORDIA docs |
| **VHub** | Coordination (Hub **#379**) | CONCORDIA evidence handoff; pins unchanged |
| **CONVERGENTIA** | Native runtime (external) | Required for Native durability ABI — see `NATIVE-DURABILITY-DEPENDENCY.md` |

## Format features vs ecosystem

| Feature | Ecosystem impact |
|---|---|
| Wire v1 `PRSM` | **Only** production wire for pinned consumers |
| Wire v2 `PRV2` | Research — consumers on `57c5aa9` must not require PRV2 |
| `patch_cas` / PRCP | Opt-in research APIs; not part of freeze contract |
| CLI `vista` | Host tooling; no mandatory GUI/Native coupling |

## Do not

- Force dependents off `57c5aa9`
- Claim cross-repo integration tests passed unless cited in pinned consumer repos
- Imply `live_market=0` consumers now accept PRV2 or portable packages

## Related

`ECOSYSTEM-COMPATIBILITY.md` · `SECURITY-BASELINE-PROMOTION.md` · `FORMAT-COMPATIBILITY-MATRIX.md`