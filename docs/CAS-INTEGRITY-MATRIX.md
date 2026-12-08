# CAS-INTEGRITY-MATRIX

Tests: `prisma-core/tests/aeternitas_cas_integrity.rs` (12)

| # | Case | Open container | Read / verify object |
|---|---|---|---|
| 1 | Normal CAS reopen | OK | OK (full materialize) |
| 2 | Normal Chunked reopen | OK | OK |
| 3 | Manifest/container tamper | **Fail** (MAC/Integrity) | n/a |
| 4 | Data block content tamper | OK | **Fail** |
| 5 | Missing data block | OK | **Fail** |
| 6 | Block bytes swapped under CAS names | OK | **Fail** (hash mismatch) |
| 7 | Duplicate hash refs / length inconsistency | Structural note | Live length/hash fail path |
| 8 | Cross-object sealed bytes under foreign name | OK | **Fail** |
| 9 | Cross-partition AAD | n/a (unit) | Wrong partition **Fail**; live objects OK |
| 10 | Orphan/old blob without Manifest update | OK | OK (ignored orphans) |
| 11 | Logical length mismatch (missing trailing chunk) | OK | **Fail** |
| 12 | Invalid / empty referenced blob | OK | **Fail** |

**Rule:** Container open ≠ external CAS completeness. Completeness is proven at read/materialize/stream against Manifest + chunk AEAD.
