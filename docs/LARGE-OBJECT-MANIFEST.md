# LARGE-OBJECT-MANIFEST

Branch: `prisma-maxima-aeternitas` · Ch.13  
Implementation: `chunk_store::SealedCasManifest`

## Fields (candidate)

| Field | Purpose |
|---|---|
| Object identity | Record `id` + logical `content_hash` |
| Logical size | `total_len` |
| Block sequence | Ordered `sealed_chunk_hashes` |
| Block identity | Content-addressed sealed blob hash |
| Version | Manifest encode version |
| Partition | Cryptographic partition binding |
| Integrity | Manifest body authenticated as record; chunks AEAD-sealed |
| Auth reference | Container PairSeal / grants (not embedded keys) |
| Encryption context | Partition CAS key + AAD (partition, chunk hash) |

## Attacks rejected (tests)

Block tamper · missing chunk · unauthorized read (Container gate). Cross-object/partition replay: AAD + key separation (expand P2 adversarial suite).
