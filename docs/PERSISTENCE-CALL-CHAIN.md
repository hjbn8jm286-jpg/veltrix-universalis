# PERSISTENCE-CALL-CHAIN

Date: 2026-12-08  
Branch: `prisma-maxima-concordia`  
Flags: `production_clearance=false` · `live_market=0`

## Host path — container commit

Typical mutating API (`put_cas`, `patch_cas`, grant/revoke, append, …) ends in:

```
write_file
  ├─ encode_body → sign → seal MAC
  ├─ write_atomic(.prsm)     [tmp write + sync_all on tmp + rename]
  ├─ write_auth(.auth)       [fs::write — no documented sync]
  └─ write_highwater(.hwm)   [fs::write — no documented sync]
```

CAS chunk persist (during `put_cas` / incremental plan):

```
DirChunkStore::put
  ├─ fs::write(.tmp)
  └─ fs::rename → final hash path   [no sync_all on chunk tmp]
```

Order for `patch_cas`: plan may **put chunks first**, then `write_file` (manifest last in container file).

## Durability honesty

| Layer | Sync behavior in-tree |
|---|---|
| Container body (`write_atomic`) | `File::sync_all` on **temp** file before rename to `.prsm` |
| `.auth` / `.hwm` | `fs::write` only |
| CAS chunk files | tmp write + rename; **no** `sync_all` |
| Directory dentry fsync | **Not implemented** |
| Block device / `FLUSH` IOCTL | **Not present** in `prisma-core` Host stack |

There is **no** end-to-end “durability contract” spanning container + sidecars + chunk dir + filesystem mount options.

## Native

**NOT_TESTED / BLOCKED** for durability claims on CONCORDIA branch. Native persistence must not be inferred from Host `write_atomic` behavior.

## Hub #378 relation (V-Mail / NATIVITAS)

Prior Hub **#378** tracked a **Native durability gap** in the V-Mail / NATIVITAS path (guest flush expectations vs Host assumptions). CONCORDIA Host chain above shares the **class of risk** — multi-artifact persistence without unified fsync policy — but **does not assert** identical root cause or defect ID with #378. Cross-check with CONVERGENTIA when Native path is in scope (`NATIVE-DURABILITY-DEPENDENCY.md`).

## I-DUAL-LIMIT

Even fully synced local files remain a **rollbackable set** — see `I-DUAL-LIMIT-BOUNDARY.md`.

## Code pointers

- `prisma-core/src/container.rs`: `write_file`, `write_auth`, `write_highwater`
- `prisma-core/src/container.rs`: `write_atomic`
- `prisma-core/src/chunk_store.rs`: `DirChunkStore::put`