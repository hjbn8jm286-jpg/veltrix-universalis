# FULL-REGRESSION-REPORT

## P1 — AETERNITAS SIGILLUM (historical, frozen)

Branch: `prisma-maxima-aeternitas` · SIGILLUM  
Evidence pin: **`0c5a4e9`**  
Log: `reports/aeternitas-sigillum-full-regression.txt`  
Mode: `CARGO_NET_OFFLINE=true`

### Exact counts (no duplicates) — **do not revise**

#### prisma-core integration tests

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

#### prisma-core lib unit tests

| Suite | Passed |
|---|---:|
| pbe (lib) | 3 |

#### persona-core

| Suite | Passed |
|---|---:|
| autonomia | 4 |
| file_subject | 2 |
| loop_checks | 4 |
| meeting_file | 1 |
| sovereign_pilot | 1 |
| **persona subtotal** | **12** |

#### Grand total measured P1 freeze run

**101** passed · **0** failed

### P1 notes

- Rollback matrix PASS ≠ all rollback combinations prevented (see I-DUAL-LIMIT).  
- Dev-side green ≠ VERITAS independent acceptance.

---

## P2 — IMMORTALITAS (separate counts; do not inherit P1 PASS)

Branch: `prisma-maxima-immortalitas`  
Log: `reports/immortalitas-full-regression.txt`  
Flags: `production_clearance=false` · `live_market=0`

### P2-only new tests (this tip)

| Suite | Passed |
|---|---:|
| immortalitas_p2a_wire | 3 |
| immortalitas_p2b_cas | 2 |
| immortalitas_p2cd | 2 |
| lib units beyond historical pbe (wire_v2/cas_*/partition/trusted_anchor/…) | 15 |
| **P2 new subtotal** | **22** |

### Tip combined re-run (P1 suites + P2 + persona)

| Bucket | Passed |
|---|---:|
| P1 historical integration suites (re-run) | 86 |
| prisma-core `--lib` (includes P2 units) | 18 |
| persona-core | 12 |
| P2 integration extras (p2a+p2b+p2cd) | 7 |
| **Tip combined (no double-count of lib)** | **86+18+12+7 = 123** |

P1 **101** remains the frozen SIGILLUM figure on `0c5a4e9` (lib was 3 then). Tip lib grew by 15 IMMORTALITAS units.

### P2 notes

- Windows/Linux/Native: **NOT_TESTED**  
- Hardware anti-rollback: **MODEL_ONLY**  
- I-DUAL-LIMIT: **OPEN**

---

## P3 — CONCORDIA (separate counts)

Branch: `prisma-maxima-concordia`  
Hub prior: **#379**  
Log: `reports/concordia-full-regression.txt`  
Flags: `production_clearance=false` · `live_market=0`  
Inherits P2 code pins: P2A `e70bcdf` · P2B `3504d92` · P2C `dd53334` · P2D `89261ed` · evidence `201c779`

### Frozen inherited figures (do not revise)

| Track | Passed |
|---|---:|
| P1 SIGILLUM | **101** |
| P2 IMMORTALITAS new | **22** |
| P2 tip combined (historical) | **123** |

### P3-only new tests

| Suite | Passed |
|---|---:|
| concordia_p3 | 10 |
| **P3 delta subtotal** | **10** |

### Tip combined re-run (P1 suites + P2 + P3 + persona)

| Bucket | Passed |
|---|---:|
| P1 historical integration | 86 |
| prisma-core `--lib` | 18 |
| persona-core | 12 |
| P2 integration extras | 7 |
| P3 `concordia_p3` | 10 |
| **Tip combined** | **133** |

### P3 notes

- Wire v2: CONDITIONAL preference for B — **not crowned**.  
- Ecosystem pin **`57c5aa9` unchanged**.  
- I-DUAL-LIMIT **OPEN** · hardware **MODEL_ONLY** · Native durability **NOT_TESTED/BLOCKED**.
