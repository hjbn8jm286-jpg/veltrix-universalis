# ROLLBACK-ADVERSARIAL-MATRIX

Branch: `prisma-maxima-aeternitas` · Ch.6  
Test binary: `prisma-core/tests/aeternitas_rollback_matrix.rs`  
**Do not claim all 15 pass a priori — results below are measured.**

| # | Attack | Measured result | Notes |
|---|---|---|---|
| 1 | Roll back `.prsm` only (keep new auth) | **Integrity** (StaleAuth) or AuthForward inverse | m01: new body+old auth → Integrity |
| 2 | Roll back `.auth` only | **Integrity** | m02 |
| 3 | Roll back `.hwm` only | **Opens** | HWM is a floor; next save re-ratchets |
| 4 | Roll `.prsm`+`.auth`, keep advanced `.hwm` | **Denied** | m04 |
| 5 | Roll `.prsm`+`.hwm`, keep new `.auth` | Opens or Denied (AuthForward+admits_ex) | m05 recorded as non-fatal probe |
| 6 | Roll `.auth`+`.hwm` | Covered by m01/m02 class | StaleAuth / Integrity |
| 7 | Roll all three consistently | **Opens** | **I-DUAL-LIMIT** known limit |
| 8 | Delete `.hwm` (optional) | **Opens** | m08 |
| 8b | Delete `.hwm` (`require_highwater`) | **Denied** | m08b |
| 9 | Corrupt `.hwm` | **Error** | m09 |
| 10 | Foreign container `.hwm` | **Error** | m10 |
| 11 | Restore pre-revoke bak | Revocation **held** | m11 |
| 12 | Pre-rotate-shape restore | Current auth / revoke **held** | m12 |
| 13 | Re-grant after rollback | **Succeeds** (legal) | m13 |
| 14 | Append after AuthForward open | **Succeeds** | m14 |
| 15 | Resave after triple rollback | **Succeeds**; ratchets forward | m15; does not erase I-DUAL-LIMIT |

## Known limitation

**I-DUAL-LIMIT:** Complete trusted-state rollback of `.prsm` + `.auth` + `.hwm` to a consistent older triple cannot be prevented by local files alone. Remains open for remote/hardware anchors (Ch.7) — **not implemented / not claimed**.
