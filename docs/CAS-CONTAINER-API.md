# CAS-CONTAINER-API

Branch: `prisma-maxima-aeternitas` · Ch.10  
Status: **wired into `Container`** (not a standalone demo module)

## Public Container API

| Method | Role |
|---|---|
| `import_cas(subject, partition, name, bytes, chunk_size)` | Create large object; AEAD-seal chunks into sidecar DirChunkStore; persist `kind=cas.external` manifest record |
| `read_cas_range(subject, partition, id, offset, len)` | Stream a byte range without full materialization |
| `read(...)` | Full materialize via internal `materialize_cas` (access-checked) |

## Internals

- Manifest: `SealedCasManifest` (object id, total length, sealed chunk hashes, partition)
- Chunk crypto: `seal_cas_chunk` / `open_cas_chunk` with partition-bound CAS key (`seal::cas_key`)
- Store: `<container>.cas/` directory via `DirChunkStore`
- Open integrity: `decode_records` skips body-hash equality for `chunked` and `cas.external` (logical `content_hash` ≠ manifest body)

## Access control

Same grant/revoke gates as raw objects. Ungranted subjects get `Denied` (no plaintext, no private chunk enumeration via Container API).

## Explicit non-claims

- Not a composable sovereign cloud disk.
- Not infinite size; tests use bounded fixtures (e.g. 32MiB).
- Streaming write / partial update / GC APIs are P2 follow-ons.
