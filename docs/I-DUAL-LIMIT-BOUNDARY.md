# I-DUAL-LIMIT-BOUNDARY

Date: 2026-12-08  
Branch: `prisma-maxima-concordia`  
Status: **OPEN** — must remain open unless new evidence  
Flags: `production_clearance=false` · `live_market=0`

## Statement (I-DUAL-LIMIT)

An adversary with filesystem access who restores a **mutually consistent older triple**:

- container `.prsm`
- auth sidecar `.auth`
- high-water `.hwm`

can present a state that local validators accept as coherent **without** detecting rollback via any **additional local rollbackable file** in the same trust class.

## Why more local files do not solve it

Adding journals, snapshots, or N local artifacts does not break the impossibility while:

1. Every artifact is writable by the same adversary, and  
2. Restore remains **offline-capable** (full snapshot replace), and  
3. No independent monotonic anchor outside the replaceable set admits only forward motion.

Chaining hashes across local files yields one compound object the adversary swaps at restore time.

**I-DUAL-LIMIT stays OPEN** for local-file-only designs — CONCORDIA does not close it.

## What might change status (not claimed here)

| Direction | Maturity |
|---|---|
| Hardware monotonic counter with live evidence | **MODEL_ONLY** |
| Independent witness with fresh online verify | **Witness DESIGN** |
| Online-only open (product tradeoff) | Not silent adoption |

## CONCORDIA scope

P3 documentation and P2C formalization (`dd53334`) **restate** the boundary; Wire v2, patch CAS, and portable packages do not amend I-DUAL-LIMIT status.

## P1 obligation

VERITAS on `ec05d89` / evidence `0c5a4e9` must treat I-DUAL-LIMIT as **open** regardless of P2/P3 progress.

## Evidence

`ROLLBACK-ADVERSARIAL-MATRIX.md` · `KNOWN-SECURITY-LIMITS.md` · `COUNTEREXAMPLE-LEDGER.md` · `I-DUAL-LIMIT-FORMAL-BOUNDARY.md` (same statement, IMMORTALITAS pin)