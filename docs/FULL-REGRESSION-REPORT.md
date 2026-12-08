# FULL-REGRESSION-REPORT

Branch: `prisma-maxima-aeternitas` · SIGILLUM  
Log: `reports/aeternitas-sigillum-full-regression.txt`  
Mode: `CARGO_NET_OFFLINE=true`

## Exact counts (no duplicates)

### prisma-core integration tests

| Suite | Passed |
|---|---:|
| aeternitas_cas_api | 4 |
| aeternitas_rollback_matrix | 15 |
| aeternitas_authforward | 6 |
| aeternitas_cas_integrity | 12 |
| aeternitas_sigillum_security | 10 |
| maxima_pair_seal | 5 |
| maxima_zones_cas | 6 |
| custodia | 6 |
| corpus | 5 |
| genesis | 3 |
| adversarial | 5 |
| spectrum | 5 |
| vid | 2 |
| circulatio | 2 |
| **integration subtotal** | **86** |

### prisma-core lib unit tests

| Suite | Passed |
|---|---:|
| pbe (lib) | 3 |

### persona-core

| Suite | Passed |
|---|---:|
| autonomia | 4 |
| file_subject | 2 |
| loop_checks | 4 |
| meeting_file | 1 |
| sovereign_pilot | 1 |
| **persona subtotal** | **12** |

### Grand total measured this freeze run

**101** passed · **0** failed

## Notes

- Rollback matrix PASS ≠ all rollback combinations prevented (see I-DUAL-LIMIT / KNOWN-SECURITY-LIMITS).  
- Dev-side green ≠ VERITAS independent acceptance.
