# TRUSTED-ANCHOR-EVIDENCE-MATRIX

Date: 2026-12-08  
Branch: `prisma-maxima-concordia`  
P2C pin: `dd53334` · Module: `prisma-core/src/trusted_anchor.rs`  
Flags: `production_clearance=false` · `live_market=0`

## Maturity legend

| Label | Meaning |
|---|---|
| **Local Implemented** | In-tree code + unit tests |
| **Witness DESIGN** | Types/protocol documented; no live service |
| **HW MODEL_ONLY** | Interface only; no platform evidence |

## Matrix

| Anchor | Kind | Maturity | Closes I-DUAL-LIMIT? | Evidence |
|---|---|---|---|---|
| **A** Local HighWater | Persisted `.hwm` floor + `require_highwater` | **Local Implemented** | **No** — same rollbackable file class | P1 `aeternitas_sigillum_security`; `trusted_anchor::LocalHighWaterAnchor` |
| **B** Independent monotonic witness | Remote `WitnessUpdate` ratchet | **Witness DESIGN** | **Not claimed** — needs online verify + trust model | `INDEPENDENT-WITNESS-PROTOCOL.md`; `design_witness_monotonic` test |
| **C** Hardware-backed counter | SE / TPM monotonic | **HW MODEL_ONLY** | **Not claimed** | `immortalitas_p2cd::hardware_anchor_is_model_only` |

## Anti-rollback hardware

Program flag: **hardware anti-rollback = MODEL_ONLY** — candidate C must not be described as deployed or measured.

## P1 vs P2

- P1 VERITAS on `ec05d89` covers anchor **A** enforcement surfaces (`require_hwm_*` tests).
- B/C are forward research; P3 docs do not upgrade B/C maturity without new evidence.

## Related

`TRUSTED-ANCHOR-CANDIDATES.md` · `HARDWARE-ANCHOR-FEASIBILITY.md` · `I-DUAL-LIMIT-BOUNDARY.md`