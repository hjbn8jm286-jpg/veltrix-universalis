# HIGHWATER-ENFORCEMENT-REPORT

## Persisted binding

`require_highwater: bool` is encoded in the container body (`encode_body` / load).  
Enabling via `enable_require_highwater()` persists on save — **not** a caller-only OpenPolicy flag.

| Case | Result |
|---|---|
| Missing HWM + flag | Denied |
| Corrupt HWM | Error |
| Foreign container HWM | Error |
| Optional mode missing HWM | Opens (PairSeal only) — documented downgrade |
| Advanced HWM vs rolled pair | Denied (partial rollback) |

## Portable / CLI

- CLI: `prisma require-hwm`  
- `portable::read_named` applies PairSeal; **does not** load `.hwm` files (byte-buffer API). HWM enforcement is a **filesystem Container open** property. Documented limit for pure portable buffers.

## I-DUAL-LIMIT

Consistent rollback of `.prsm` + `.auth` + `.hwm` still opens. Not closed. Not hardware.
