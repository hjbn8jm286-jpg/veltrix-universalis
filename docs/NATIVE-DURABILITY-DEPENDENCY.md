# NATIVE-DURABILITY-DEPENDENCY

Date: 2026-12-08  
Branch: `prisma-maxima-concordia`  
Hub: **#379** (CONCORDIA) · prior Native gap discussion **#378**  
Flags: `production_clearance=false` · `live_market=0`

## Statement

End-to-end durability on VOS Native (block device, guest flush, EFI/runtime) is **outside** Prisma-core Host ABI. CONCORDIA does **not** allocate Native fsync/flush semantics in this repository.

| Runtime | Durability stance |
|---|---|
| Host (`prisma-core` on macOS/Linux dev) | Documented in `PERSISTENCE-CALL-CHAIN.md` — partial sync only |
| Windows/Linux Host product | **NOT_TESTED** |
| Native / CONVERGENTIA guest | **NOT_TESTED / BLOCKED** for claims |

## CONVERGENTIA coordination required

Before any production_clearance durability claim involving Native:

1. CONVERGENTIA defines block-layer flush contract exposed to userspace Prisma
2. Evidence captures guest→host ordering tests (distinct from Host-only integration tests)
3. V-Mail / NATIVITAS paths reviewed for #378-class gaps — **no assumption** Host fix closes Native

Prisma supplies **format and call-chain documentation** only; does not own hypervisor or firmware flush.

## Prisma non-actions (P3)

- No new Native ABI structs for durability in CONCORDIA branch
- No repin of `57c5aa9` for ecosystem consumers
- No `production_clearance` promotion based on Host `write_atomic` alone

## Wire v2 Native cost

Wire v2 candidate selection deferred partly for **Native encode/decode cost evidence** — same dependency class.

## Related

`PERSISTENCE-CALL-CHAIN.md` · `NATIVE-INTEROP.md` · `VERITAS-HANDOFF.md`