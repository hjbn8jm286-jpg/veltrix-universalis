# KNOWN-SECURITY-LIMITS

| ID | Limit | Status |
|---|---|---|
| I-DUAL-LIMIT | Consistent triple rollback of `.prsm`+`.auth`+`.hwm` | **Open** |
| HWM-OPTIONAL | Deleting HWM without `require_highwater` disables floor | By design |
| PORTABLE-HWM | `portable` byte API has no sidecar HWM | Documented |
| STREAM-EMITTED | Already-read plaintext not recallable | Fundamental |
| CAS-ORPHANS | Unreferenced `.cas` blobs may remain until GC (P2) | Accepted |
| TXN-TRIAD | No cross-file atomic commit | Open / P2 |
| HW-ANCHOR | No TPM/remote witness | Not implemented — do not claim |

`production_clearance=false` · `live_market=0`
