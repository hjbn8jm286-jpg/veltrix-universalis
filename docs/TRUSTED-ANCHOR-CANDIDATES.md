# TRUSTED-ANCHOR-CANDIDATES

Date: 2026-12-08  
Branch: `prisma-maxima-immortalitas`  
Flags: `production_clearance=false` · `live_market=0`

Implementation: `prisma-core/src/trusted_anchor.rs` (`STAGE=IMMORTALITAS-ANCHOR`)

## Maturity legend

| Label | Meaning |
|---|---|
| **Implemented** | Shipped code path with tests in-tree |
| **DESIGN** | Types + docs; no live service |
| **MODEL_ONLY** | Interface stub; **no live platform evidence** |

## Candidates

| ID | Kind | Maturity | Role |
|---|---|---|---|
| **A** | `LocalHighWater` | **Implemented** | `LocalHighWaterAnchor` adapts persisted `HighWater` floor |
| **B** | `IndependentMonotonicWitness` | **DESIGN** | Remote witness admits monotonic `auth_generation` + digest (`WitnessUpdate`) |
| **C** | `HardwareBackedMonotonic` | **MODEL_ONLY** | Secure counter / SE — **not claimed working** |

## AnchorState

`{ container_id, generation, auth_generation, digest }` — admitted if anchor policy ratchets forward.

## Non-claims

- Ordinary **Keychain** or encrypted keystore ≠ hardware anti-rollback (`HARDWARE-ANCHOR-FEASIBILITY.md`).
- Witness **B** does not include public deploy, fee market, or blockchain requirement — minimal fields only (`INDEPENDENT-WITNESS-PROTOCOL.md`).
- None of A/B/C alone closes **I-DUAL-LIMIT** without consistent triple-file rollback analysis (`I-DUAL-LIMIT-FORMAL-BOUNDARY.md`).

## P1 relation

`require_highwater` on `ec05d89` is candidate **A** surface. B/C are forward research.