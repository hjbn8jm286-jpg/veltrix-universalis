# MULTI-FILE-COMMIT-MATRIX

Date: 2026-12-08  
Branch: `prisma-maxima-concordia`  
Flags: `production_clearance=false` · `live_market=0`

## Artifacts per logical commit

| File / store | Role |
|---|---|
| `*.prsm` | Signed container body + MAC |
| `*.auth` | PairSeal auth generation + revocations |
| `*.hwm` | HighWater floor (when key_schedule ≥2) |
| `cas/<hash>` | External sealed chunks |

## Target order (design intent)

1. Persist new/replaced **chunks** (if any)  
2. Persist **container** body referencing manifest  
3. Persist **`.auth`** and **`.hwm`**

`write_file` implements: `.prsm` → `.auth` → `.hwm` sequentially. CAS puts may precede `write_file` depending on API.

## Failure windows

| Failed after | On-disk state | Reader behavior |
|---|---|---|
| Chunk tmp only | Old manifest | Prior object intact |
| Chunk renamed, before manifest | Orphan chunk possible | Prior manifest valid |
| `.prsm` updated, `.auth` stale | Generation/MAC mismatch | `Denied` / `Conflict` paths |
| `.auth` ok, `.hwm` missing/corrupt | require_hwm containers | **Denied** (P1 tests) |
| Crash mid `write_atomic` | tmp or `.bak` may exist | Prior `.prsm` or backup |
| Consistent older triple restore | All three + chunks consistent | **I-DUAL-LIMIT OPEN** — accepted as coherent |

## API-specific notes

| API | Chunk before manifest? |
|---|---|
| `import_cas` / `put_cas` | Yes — chunks then `write_file` |
| `patch_cas` | Yes — incremental puts then `write_file` |
| Grant/revoke only | No chunks |

## Recovery

`recover` / `recover_policy` — P1 semantics; P2 does not widen silent auto-repair across sidecars.

## Non-claims

- Not a two-phase commit across filesystems
- Not crash-safe on all OS combinations without external backup
- Native ordering: **NOT_TESTED**

## Related

`PERSISTENCE-CALL-CHAIN.md` · `CAS-TRANSACTION-RECOVERY.md` · `CAS-REOPEN-INTEGRITY.md`