# PARTITION-KEY-ISOLATION

Date: 2026-12-08  
Branch: `prisma-maxima-immortalitas`  
Flags: `production_clearance=false` · `live_market=0`

## Key hierarchy (conceptual)

| Key role | Typical derivation | Protects |
|---|---|---|
| **Root / container** | KDF from user secret + Custodia wrap | Subkeys, wrap of auth state |
| **Partition data key** | `seal` partition derivation from container material | Object bodies, inline PBE payloads |
| **Object / chunk** | Per-object salt or manifest binding | Single object or chunk window |
| **CAS chunk key** | `seal::cas_key(partition, …)` | External CAS sealed blocks |
| **Auth wrap key** | PairSeal / `auth_key` schedule | `.auth` grants and generation |
| **MAC / integrity** | Manifest self-bind, logical content hash | Tamper detection on manifests |

Wire v2 candidate B exposes a 16-byte `key_id` per table row — a **handle** to partition key material, not the raw key.

## Isolation properties (design intent)

- Plaintext from partition **P** must not decrypt under partition **Q** keys (AEAD failure or policy deny).
- CAS chunks sealed under **P** must not open under **Q** (`open_cas_chunk` partition argument).
- Cross-partition dedup is **denied by default** (`cas_dedup`).

## Rotation

| Event | Expected behavior (research + P1) |
|---|---|
| Partition key rotate | Re-seal objects; old ciphertext orphaned unless rewrapped |
| Auth generation bump | PairSeal ratchet; stale grants rejected |
| Container root rotate | Full rewrap of partition keys and auth — explicit operator action |

No silent in-place rotation: operators need migrate/export tools with loss report where downgrade occurs.

## Revocation

- Grant revocation is **auth-state** (PRAU), not erasure of already-issued ciphertext.
- Offline holders may retain decrypt capability for copies made before revoke — see `OFFLINE-SOVEREIGNTY-MODEL.md`.

## Leak impact table

| Leaked material | Immediate impact | Does not automatically grant |
|---|---|---|
| MAC key only | Forge integrity tags on unprotected paths if misdesigned | Decrypt without AEAD key |
| CAS chunk ciphertext | Confidentiality of that chunk if key safe | Other partitions |
| Partition data key | All objects/chunks in that partition | Other partitions (by design) |
| Auth wrap key | Tamper auth blob if no separate signature | Read object bodies without data keys |
| Root key | Full container compromise | Other containers |

## Hardware

Hardware-backed monotonic storage is **MODEL_ONLY** for anti-rollback — Keychain / file HWM ≠ tamper-proof counter. See `HARDWARE-ANCHOR-FEASIBILITY.md`.

## Code pointers

- `prisma-core/src/seal.rs` (derivations)
- `prisma-core/src/chunk_store.rs` (`seal_cas_chunk`)
- `prisma-core/src/access.rs` + `partition_model.rs`