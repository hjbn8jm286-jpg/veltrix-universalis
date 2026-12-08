# VERITAS-HANDOFF

Date: 2026-12-08  
Flags: `production_clearance=false` · `live_market=0`

## Package A — AETERNITAS P1 SIGILLUM (priority, parallel)

| Field | Value |
|---|---|
| Branch | `prisma-maxima-aeternitas` |
| Candidate commit | `ec05d89f1c30ad819c8da4074496b3ecbc8e1495` |
| Evidence pin | `0c5a4e936ded54b6b6c07530e13a7f36719e0f0b` |
| Prior Hub | `#345` |
| Dependents freeze | `57c5aa9` (unchanged) |
| Base | `b7fd29c` |

**P1 independent review must proceed in parallel** with IMMORTALITAS P2 research. P2 progress does not defer or substitute P1 VERITAS.

### Priority review for independent VERITAS (P1)

1. CAS Manifest vs payload hash semantics + chunk AEAD  
2. Re-grant / tombstone rules vs illegal revival  
3. Auth generation monotonicity under PairSeal  
4. `require_highwater` persisted enforcement  
5. I-DUAL-LIMIT (must stay **open** unless new evidence)  
6. Commit boundaries / orphan CAS chunks  
7. AuthForward content recovery vs auth recovery  

### P1 evidence pointers

- `docs/AETERNITAS-P1-FINALIZATION.md`  
- `docs/P1-INDEPENDENT-ACCEPTANCE-PACKAGE.md`  
- `docs/CAS-REOPEN-INTEGRITY.md`  
- `docs/CAS-INTEGRITY-MATRIX.md`  
- `docs/AUTHFORWARD-REGRANT-SECURITY.md`  
- `docs/HIGHWATER-ENFORCEMENT-REPORT.md`  
- `docs/KNOWN-SECURITY-LIMITS.md`  
- `docs/FULL-REGRESSION-REPORT.md` (P1 section — **101** tests)  
- `reports/aeternitas-sigillum-full-regression.txt`  
- `reports/AETERNITAS-SHA256SUMS.txt`  

---

## Package B — IMMORTALITAS P2 (research, non-blocking for P1)

| Field | Value |
|---|---|
| Branch | `prisma-maxima-immortalitas` |
| Hub prior | `#361` |
| Scope | Wire v2 candidates, CAS incremental/portable, anchors DESIGN/MODEL_ONLY, sovereign reader prototype |
| Ecosystem pin | **`57c5aa9` unchanged** — no auto-repin |

### P2 review stance (when scheduled)

- Wire v2: **research candidate — not completed standard**  
- Hardware anti-rollback: **MODEL_ONLY** without live evidence  
- I-DUAL-LIMIT: remains **OPEN**  
- Regression: separate P2 counts in `FULL-REGRESSION-REPORT.md`  

### P2 evidence pointers

- `docs/IMMORTALITAS-ARCHITECTURE.md`  
- `docs/WIRE-V2-CANDIDATES.md` · `docs/WIRE-V2-SPEC.md`  
- `docs/I-DUAL-LIMIT-FORMAL-BOUNDARY.md` · `docs/COUNTEREXAMPLE-LEDGER.md`  
- `prisma-core/src/wire_v2/`  
- `reports/immortalitas-p2ab-tests.txt` (when green)

---

**Development-side tests passing does not equal VERITAS pass.**