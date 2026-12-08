# CAS-REOPEN-INTEGRITY

## Problem

`decode_records` historically required `content_hash(body) == record.content_hash`.  
For `raw` objects that is correct. For `chunked` and `cas.external`, `content_hash` is the **logical payload** digest while `body` is a **Manifest** — the check falsely yielded `Integrity` on reopen after a successful import.

## Fix (retained under SIGILLUM)

| Kind | Open-time check |
|---|---|
| `raw` | `content_hash(body) == record.content_hash` |
| `chunked` | `ChunkManifest::decode(body)` must succeed (no body-as-payload hash) |
| `cas.external` | `SealedCasManifest::decode(body)` + `manifest.content_hash == record.content_hash` |

## Layers (do not conflate)

| Layer | Protected by |
|---|---|
| Manifest bytes in container | Container MAC + signature; encrypted partitions also AEAD |
| Manifest structural fields | Decode + CAS hash self-bind |
| Sealed data blocks | Content-address hash + XChaCha20-Poly1305 with partition AAD |
| Logical object | Assembled plaintext hash + `total_len` in `materialize_cas` |

Skipping the raw body-hash check **does not** skip Manifest cryptography: Manifest remains inside the authenticated container envelope, must parse, and CAS must self-bind `content_hash`.
