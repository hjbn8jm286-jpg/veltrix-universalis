# I-DUAL-LIMIT-FORMAL-BOUNDARY

Date: 2026-12-08  
Branch: `prisma-maxima-immortalitas`  
Status: **OPEN** — must remain open unless new evidence  
Flags: `production_clearance=false` · `live_market=0`

## Statement (I-DUAL-LIMIT)

An adversary with filesystem access who restores a **mutually consistent older triple**:

- container `.prsm`
- auth sidecar `.auth`
- high-water `.hwm`

can present a state that local validators accept as coherent **without** detecting rollback via any **additional local rollbackable file** in the same trust class.

## Three-file consistency cannot be solved by more local rollbackable files

Adding a fourth, fifth, or Nth local artifact (journals, snapshots, `.bak`, sqlite undo logs) **does not** break the impossibility while all of:

1. Every artifact is writable by the same adversary, and  
2. Restore must remain **offline-capable** (full snapshot replace), and  
3. No independent monotonic anchor outside the replaceable set admits only forward motion.

Proof sketch (engineering boundary, not formal crypto):

- If verifier V reads files `{F1…Fn}` and all Fi are replaced together with a past-consistent tuple, V’s checks are defined over that tuple — unless some input is **non-rollbackable** or **external witness**.
- Chaining hashes across local files still yields one compound object the adversary swaps atomically at restore time.
- Splitting secrets across files without hardware/witness trust moves the problem, not eliminates it.

Therefore **I-DUAL-LIMIT stays OPEN** for local-file-only designs.

## What might change status (not claimed here)

- Hardware monotonic counter with live evidence (**MODEL_ONLY** today)
- Independent witness with fresh online verify (**DESIGN**)
- Operator acceptance of online-only open (**product tradeoff**, not silent)

## Evidence pointers

- `docs/ROLLBACK-ADVERSARIAL-MATRIX.md` scenario 7  
- `docs/KNOWN-SECURITY-LIMITS.md`  
- `COUNTEREXAMPLE-LEDGER.md` standing entry  

## P1 obligation

VERITAS review on `ec05d89` must treat I-DUAL-LIMIT as **open** regardless of P2 research progress.