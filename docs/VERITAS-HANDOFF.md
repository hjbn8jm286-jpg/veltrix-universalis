# VERITAS-HANDOFF

## Package: AETERNITAS P1 SIGILLUM security candidate

| Field | Value |
|---|---|
| Branch | `prisma-maxima-aeternitas` |
| Candidate commit | `ec05d89f1c30ad819c8da4074496b3ecbc8e1495` |
| Prior Hub | `#345` |
| Dependents freeze | `57c5aa9` (unchanged) |
| Base | `b7fd29c` |
| Clearance | `production_clearance=false` |
| Market | `live_market=0` |

## Priority review for independent VERITAS

1. CAS Manifest vs payload hash semantics + chunk AEAD  
2. Re-grant / tombstone rules vs illegal revival  
3. Auth generation monotonicity under PairSeal  
4. `require_highwater` persisted enforcement  
5. I-DUAL-LIMIT (must stay open unless new evidence)  
6. Commit boundaries / orphan CAS chunks  
7. AuthForward content recovery vs auth recovery  

## Evidence pointers

- `docs/AETERNITAS-P1-FINALIZATION.md`  
- `docs/CAS-REOPEN-INTEGRITY.md`  
- `docs/CAS-INTEGRITY-MATRIX.md`  
- `docs/AUTHFORWARD-REGRANT-SECURITY.md`  
- `docs/HIGHWATER-ENFORCEMENT-REPORT.md`  
- `docs/KNOWN-SECURITY-LIMITS.md`  
- `docs/FULL-REGRESSION-REPORT.md`  
- `reports/aeternitas-sigillum-full-regression.txt`  
- `reports/AETERNITAS-SHA256SUMS.txt`  

**Development-side tests passing does not equal VERITAS pass.**
