# AETERNITAS-P1-FINALIZATION

Date: 2026-12-08  
Branch: `prisma-maxima-aeternitas`  
Hub: `#345` (dev) → SIGILLUM freeze handoff  
Formal freeze (dependents): `57c5aa9`  
Base: `b7fd29c`  
Flags: `production_clearance=false` · `live_market=0`

## Acceptance of P1 development side

Accepted for **security closure and candidate freeze**. Scope not expanded into P2 (Wire v2 / portable packs / remote anchors).

## Candidate coordinates

| Item | Value |
|---|---|
| Branch | `prisma-maxima-aeternitas` |
| Feature / freeze commit | `ec05d89f1c30ad819c8da4074496b3ecbc8e1495` |
| Parent / MAXIMA base | `b7fd29c85ccd78e64bd93e381c4f9fd21bf0376a` |
| Re-verify log | `reports/aeternitas-sigillum-reverify.txt` (on fixed tip) |
| Dependency pin for others | remain on `57c5aa9` |

## P1 security closures

1. CAS/chunked `decode_records` — Manifest ≠ payload; Manifest parse + CAS hash self-bind retained  
2. CAS integrity matrix (12) — open vs read semantics separated  
3. Stream/CAS API authorization  
4. AuthForward re-grant vs illegal revival  
5. `require_highwater` persisted binding  
6. I-DUAL-LIMIT **remains open**

## Test command (reproducible)

```bash
export CARGO_NET_OFFLINE=true
cargo test -p prisma-core --offline \
  --test aeternitas_cas_api --test aeternitas_rollback_matrix \
  --test aeternitas_authforward --test aeternitas_cas_integrity \
  --test aeternitas_sigillum_security --test maxima_pair_seal \
  --test maxima_zones_cas --test custodia --test corpus \
  --test genesis --test adversarial --test spectrum \
  --test vid --test circulatio
cargo test -p prisma-core --offline --lib
cargo test -p persona-core --offline
```

Log: `reports/aeternitas-sigillum-full-regression.txt`  
Sums: `reports/AETERNITAS-SHA256SUMS.txt`

## Non-claims

- Not VERITAS independent acceptance  
- Not hardware / remote anti-rollback  
- Triple-file consistent rollback still possible (I-DUAL-LIMIT)  
- P2 capabilities not delivered  
