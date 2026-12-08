# COUNTEREXAMPLE-LEDGER

Date: 2026-12-08  
Branch: `prisma-maxima-immortalitas`  
Flags: `production_clearance=false` · `live_market=0`

Ledger of known counterexamples to over-strong claims. **Standing entries stay until disproven with evidence.**

## Ledger

| ID | Claim contradicted | Counterexample | Status |
|---|---|---|---|
| **CX-001** | “Local triad rollback solved” | Consistent restore of `.prsm` + `.auth` + `.hwm` older triple accepted as coherent local state | **OPEN** — **I-DUAL-LIMIT** |
| **CX-002** | “Revoke erases past reads” | User exported/streamed plaintext before revoke; offline copy remains decryptable | **OPEN** — by design |
| **CX-003** | “Keychain = hardware anchor” | Backup restore replays old key material / HWM | **OPEN** — MODEL_ONLY hardware |
| **CX-004** | “Cross-partition dedup is safe default” | Equal hash reveals cross-tenant content equality | Mitigated by default **deny** — policy counterexample if enabled |
| **CX-005** | “Wire v2 chosen” | Three incompatible research codecs coexist | **BY DESIGN** — no winner |

## CX-001 detail (standing)

**Scenario:** Attacker with filesystem backup replaces current triple with backup at generation G₀ where all three files match each other.

**Observed:** Local validator with only local files cannot distinguish fresh G₀ from never-advanced container without external monotonic input.

**Implication:** More local rollbackable journals do not close gap — see `I-DUAL-LIMIT-FORMAL-BOUNDARY.md`.

## Adding entries

New rows require: repro steps, affected docs, and whether fix is DESIGN / MODEL_ONLY / Implemented.

## Review

VERITAS must acknowledge CX-001 on P1 review (`ec05d89`) independent of P2 branch progress.