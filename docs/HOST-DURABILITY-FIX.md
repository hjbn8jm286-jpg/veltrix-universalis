# HOST-DURABILITY-FIX

Branch: `prisma-maxima-transitus` · limited security fix

## Changes

| Path | Before (CONCORDIA audit) | After (TRANSITUS) |
|---|---|---|
| `.prsm` via `write_atomic` | tmp + `sync_all` + rename | + **parent dir `sync_all`** |
| `.auth` | plain `fs::write` | **`write_durable`** (tmp sync + rename + parent sync) |
| `.hwm` | plain `fs::write` | **`write_durable`** |
| CAS chunk `DirChunkStore::put` | tmp write + rename | tmp **`sync_all`** + rename + best-effort parent sync |

## Explicit non-claims

- **Not** multi-file atomicity across `.prsm` + `.auth` + `.hwm` + `.cas`
- **Not** device-level FLUSH / VOS storage core
- **Not** Native medium durability
- Failure after durable `.prsm` but before `.auth`/`.hwm` remains a **known commit window**

## Tests

`prisma-core/tests/transitus_durability.rs`
