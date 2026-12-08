# ECOSYSTEM-COMPATIBILITY

Date: 2026-12-08  
Branch: `prisma-maxima-immortalitas` (P2 research)  
P1 candidate: `ec05d89` · evidence: `0c5a4e9`  
Formal ecosystem pin: **`57c5aa9` unchanged**  
Flags: `production_clearance=false` · `live_market=0`

## For CONVERGENTIA / dependents

| Deliverable | Notes |
|---|---|
| CAS Container API | `import_cas`, `read_cas_range`, kind `cas.external` (P1) |
| Manifest integrity | Parse + hash self-bind + chunk AEAD + logical hash (P1) |
| HighWater required | Persisted `require_highwater` (P1) |
| AuthForward re-grant | Tombstone clear by GRANT holder only (P1) |
| PRAU | v2 PairSeal unchanged for BoundOk/AuthForward/StaleAuth |
| CLI | P1: `ls` `stream` `import-cas` `revoke` `require-hwm` |
| IMMORTALITAS P2 | Wire v2 **research**, PRCP package, incremental CAS — **not** repin signal |

## IMMORTALITAS vs AETERNITAS

| Aspect | AETERNITAS (`prisma-maxima-aeternitas`) | IMMORTALITAS (`prisma-maxima-immortalitas`) |
|---|---|---|
| Role | P1 SIGILLUM security candidate | P2 format/reader research |
| Dependents | Must stay on `57c5aa9` | **Still** must stay on `57c5aa9` |
| Auto-repin | **Do not** | **Do not** |
| Wire v2 | Draft only | Candidate codecs in `wire_v2/` — **not standard** |

## Diff vs `57c5aa9`

IMMORTALITAS adds isolated modules and docs. **No** automatic upgrade path for Evolutio / Fabric / FORGE / V-Lens / AURUM without founder + VERITAS + explicit pin change.

Native ABI: no unilateral change from P2 research branch.