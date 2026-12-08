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

**P1 independent review must proceed in parallel** with P2/P3 research. P2/P3 progress does not defer or substitute P1 VERITAS.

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
- `docs/P1-P2-INDEPENDENT-REVIEW-PACKAGE.md` (Package A)  
- `docs/CAS-REOPEN-INTEGRITY.md` · `docs/CAS-INTEGRITY-MATRIX.md`  
- `docs/AUTHFORWARD-REGRANT-SECURITY.md` · `docs/HIGHWATER-ENFORCEMENT-REPORT.md`  
- `docs/KNOWN-SECURITY-LIMITS.md` · `docs/I-DUAL-LIMIT-BOUNDARY.md`  
- `docs/FULL-REGRESSION-REPORT.md` (P1 section — **101** tests)  
- `reports/aeternitas-sigillum-full-regression.txt`  

---

## Package B — IMMORTALITAS P2 (research, non-blocking for P1)

| Field | Value |
|---|---|
| Branch | `prisma-maxima-immortalitas` |
| Pins | P2A `e70bcdf` · P2B `3504d92` · P2C `dd53334` · P2D `89261ed` |
| Evidence | `201c779` |
| Hub prior | `#361` |
| Ecosystem pin | **`57c5aa9` unchanged** |

### P2 review stance

- Wire v2: **research — not completed standard**  
- Hardware anti-rollback: **MODEL_ONLY**  
- I-DUAL-LIMIT: **OPEN**  
- Regression: P2 **22** in `FULL-REGRESSION-REPORT.md`  

### P2 evidence pointers

- `docs/IMMORTALITAS-ARCHITECTURE.md`  
- `docs/WIRE-V2-CANDIDATES.md` · `docs/WIRE-V2-SPEC.md`  
- `docs/PATCH-CAS-SECURITY.md` · `docs/PORTABLE-PACKAGE-ACCEPTANCE.md`  
- `prisma-core/src/wire_v2/`  
- `reports/immortalitas-tip-reverify.txt`  

---

## Package C — CONCORDIA P3 (documentation acceptance, Hub #379)

| Field | Value |
|---|---|
| Branch | `prisma-maxima-concordia` |
| Hub | **#379** |
| Mission | Evidence-based audits, format hierarchy, Wire v2 selection report (no forced standard) |
| Ecosystem pin | **`57c5aa9` unchanged** — see `SECURITY-BASELINE-PROMOTION.md` |

### P3 review stance

- Wire v2: **CONDITIONAL** research preference for B documented — **not** production crowning (`WIRE-V2-SELECTION-REPORT.md`)  
- Formal crowning deferred: metadata side-channel + Native cost evidence  
- CLI `vista`: real (`VISTA-ACCEPTANCE.md`); GUI/Native pending  
- Persistence: Host call chain documented; Native **NOT_TESTED** (`PERSISTENCE-CALL-CHAIN.md`, `NATIVE-DURABILITY-DEPENDENCY.md`)  
- Hub #378 (V-Mail NATIVITAS class): related risk category only — not claimed identical defect  
- P3 regression: **`concordia_p3` 10 passed**; tip combined re-run **133** (`FULL-REGRESSION-REPORT.md`)  

### P3 evidence pointers

- `docs/CONCORDIA-ARCHITECTURE.md` (Ch.24 exit gate)  
- `docs/WIRE-V2-SELECTION-REPORT.md` · `docs/SECURITY-BASELINE-PROMOTION.md`  
- `docs/PRISMA-FORMAT-HIERARCHY.md` · `docs/FORMAT-COMPATIBILITY-MATRIX.md`  
- `docs/PARTITION-SECURITY-AUDIT.md` · `docs/READER-PRIVACY-AUDIT.md`  
- `docs/CAS-LIFECYCLE-AUDIT.md` · `docs/MULTI-FILE-COMMIT-MATRIX.md`  
- `docs/PERSISTENCE-CALL-CHAIN.md` · `docs/NATIVE-DURABILITY-DEPENDENCY.md`  
- `docs/TRUSTED-ANCHOR-EVIDENCE-MATRIX.md` · `docs/I-DUAL-LIMIT-BOUNDARY.md`  
- `docs/ECOSYSTEM-COMPATIBILITY-MATRIX.md` · `docs/VISTA-ACCEPTANCE.md`  
- `docs/P1-P2-INDEPENDENT-REVIEW-PACKAGE.md`  
- `prisma-core/tests/concordia_p3.rs` · `reports/concordia-full-regression.txt`  

---

**Development-side tests passing does not equal VERITAS pass.**