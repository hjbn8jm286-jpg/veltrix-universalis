# PARTITION-SECURITY-AUDIT

Date: 2026-12-08  
Branch: `prisma-maxima-concordia`  
Scope: v1 production partitions + PRV2 research models  
Flags: `production_clearance=false` · `live_market=0`

## Threat model (summary)

Adversary with host filesystem read/write; concurrent writers; no broken crypto primitives.

## v1 (`PRSM`) — findings

| Control | Status | Evidence |
|---|---|---|
| Per-partition data keys + AAD | Implemented | `container.rs` encode_body; `aeternitas_cas_integrity` i09 |
| Cross-partition ciphertext move | Fails verify | Integration tests |
| Grant does not imply sibling partition access | Implemented | `partition_model::tests` |
| Encrypted vs public class enforcement | Implemented | `custodia`, stream auth tests |
| Wire v2 partition table in production | N/A — not emitted | Policy |

## PRV2 research (A/B/C)

| Risk | A | B | C |
|---|---|---|---|
| Duplicate partition id | N/A (fixed slots) | **Rejected** at decode | Layer name collisions — bounded by tests |
| Key confusion across rows/slots | Per-slot keys | Per-row `key_id` | Inner/outer dual path — review for policy contradiction |
| Table/metadata oracle | Five blob sizes | ids + flags visible | Outer layer names visible |
| Parser amplification | Low | Moderate (table walk) | Moderate |

PRV2 audits are **research-grade**; production remains v1 three-partition model until migrate tool exists.

## Authorization vs partition crypto

Grants gate API operations (`access::require`); partition keys gate ciphertext. Revoke affects **future** opens — cannot recall disclosed plaintext (`READER-PRIVACY-AUDIT.md`).

## Open items

- Formal side-channel budget for candidate B table metadata (blocks Wire v2 crowning)
- Cross-partition CAS chunk AAD: covered for v1; re-validate if v2 standard adopts B table

## Evidence

`docs/PARTITION-KEY-ISOLATION.md` · `docs/CRYPTOGRAPHIC-PARTITION-MODEL.md` · `prisma-core/tests/aeternitas_sigillum_security.rs` · `immortalitas_p2a_wire.rs`