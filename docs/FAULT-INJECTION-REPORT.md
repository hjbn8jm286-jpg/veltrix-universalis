# FAULT-INJECTION-REPORT

Date: 2026-12-08  
Branch: `prisma-maxima-immortalitas`  
Flags: `production_clearance=false` · `live_market=0`

## P1 inheritance (unchanged evidence `0c5a4e9`)

CAS integrity, AuthForward, rollback matrix, manifest tamper — see:

- `docs/FUZZING-REPORT.md`
- `docs/CAS-INTEGRITY-MATRIX.md`
- `docs/ROLLBACK-ADVERSARIAL-MATRIX.md`

Fault injection for P1 is **not** re-run on every P2 commit unless regression job says so.

## P2 additions (IMMORTALITAS)

### Wire v2 fuzz probes

`prisma-core/src/wire_v2/fuzz.rs` — `probe_reject_all(seed)`:

| Case | Expect |
|---|---|
| Empty input | Decode `Err` |
| `PRSM` v1 prefix | `Err` |
| Magic only | `Err` |
| Short header | `Err` |
| `LEN = u32::MAX` + seed | `Err` |
| Bit-flipped seed | `Err` |

All three candidates (`FixedHeader`, `ExtensibleHeader`, `LayeredEnvelope`) must reject without panic.

### CAS P2 surfaces

| Surface | Fault theme |
|---|---|
| `plan_incremental_update` | Wrong `previous_plain` → `Integrity` |
| `patch_cas` | Chunk window mismatch → no silent reuse |
| `PortablePackage` | Missing chunk hash → reject |
| `DedupPolicy` | Cross-domain reuse → `Denied` |
| `BlockRefCount::gc_isolated` | `namespace_ok = false` → `Denied` |

### Build note

As of doc freeze, `reports/immortalitas-p2ab-tests.txt` may record compile failures on candidate decoders — treat as **known friction** until green; probes still define intended behavior.

## Non-goals

- No hardware fault injection
- No distributed witness partition tests (DESIGN only)