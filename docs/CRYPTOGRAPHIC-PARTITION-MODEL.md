# CRYPTOGRAPHIC-PARTITION-MODEL

Date: 2026-12-08  
Branch: `prisma-maxima-immortalitas`  
Flags: `production_clearance=false` · `live_market=0`

## Why this document

IMMORTALITAS overloads “partition” in several layers. This file separates concepts so Wire v2 research does not collapse into Logical Zones or Custodia levels.

## Concept map

```
Logical Zones (naming / UX / grants projection)
        ↓ maps to
Cryptographic partitions (distinct data + CAS key domains)
        ↓ wrapped by
Custodia L0–L4 (protection / KDF / persistence class)
        ↓ authorized via
PRAU v2 + PairSeal (auth generation, grants, tombstones)
        ↓ may use future
Wire v2 header (PRV2 research — not production standard)
```

## Logical Zones

- **What:** Stable names (`private`, `shared`, zone prefixes) for grants and object placement.
- **What they are not:** Independent root keys by themselves. See `docs/LOGICAL-ZONES-SPEC.md`.
- **Crypto:** Objects inherit partition-bound keys through Container + `seal` derivations, not through zone labels alone.

## Cryptographic partitions

- **What:** A domain `(container_id, partition_id)` binding:
  - object encryption / AEAD
  - CAS chunk sealing (`seal::cas_key`)
  - dedup eligibility (`cas_dedup::DedupDomain`)
- **P1 (v1 wire):** Partitions exist in Container auth model; wire remains `PRSM`.
- **P2 (Wire v2 research):** Candidates A/B/C describe how partition *metadata* might be framed — **none** is a finalized standard.

## Custodia L0–L4

- **What:** Protection tiers for keys and persistence (KDF cost, wrap style, optional hardware hooks).
- **What they are not:** The same as Logical Zones or Wire v2 five-fixed layout.
- **Relation:** Custodia wraps **root / subordinate keys**; partitions consume derived keys. Changing Custodia level does not add a partition without explicit policy.

## PRAU v2

- **What:** Pair-sealed auth state: grants, revocations, auth generation monotonicity, AuthForward recovery rules.
- **Scope:** Authorization graph over partition names — orthogonal to how many sealed blobs sit in a PRV2 header.
- **Pin:** Unchanged P1 surface on `ec05d89`; see `docs/PRAU-V2-PAIR-SEAL.md`.

## Wire v2 (research)

- **What:** `PRV2` framed headers carrying sealed partition payloads or tables (`prisma-core/src/wire_v2/`).
- **Status:** Research candidate codecs + fuzz probes only.
- **Non-claim:** Adopting Wire v2 does not, by itself, fix I-DUAL-LIMIT or provide hardware anti-rollback.

## Executable model

`prisma-core/src/partition_model.rs` — grant/revoke algebra and cross-partition leak checks (unit world). This is **policy simulation**, not on-disk format.

## References

- Keys: `PARTITION-KEY-ISOLATION.md`
- CAS: `CAS-CRYPTOGRAPHIC-SECURITY.md`, `CAS-DEDUPLICATION-SECURITY.md`
- Limits: `KNOWN-SECURITY-LIMITS.md` (I-DUAL-LIMIT **open**)