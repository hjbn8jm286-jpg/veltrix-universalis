# CAS-DEDUPLICATION-SECURITY

Date: 2026-12-08  
Branch: `prisma-maxima-immortalitas`  
Flags: `production_clearance=false` · `live_market=0`

Implementation: `prisma-core/src/cas_dedup.rs`

## Default policy

**Deny cross-domain deduplication.**

`DedupDomain = { container_id, partition }`

`DedupPolicy::default_sovereign()` allows **intra-domain** reuse only (`allow_intra_domain: true`).

`may_reuse(query, existing, hash)`:

- Same domain → allowed if policy permits
- Different domain → **`Denied`** always — even when content hash collides

## Rationale

Shared content-addressed storage across partitions/containers creates an **existence oracle**:

- Attacker learns identical plaintext exists elsewhere without read grant
- Co-tenant CAS pools leak equality patterns

## Domain index

`DomainIndex` tracks `(DedupDomain, hash)` ownership for isolation tests — not a global production dedup service in this wave.

## Operator overrides

Any future cross-domain dedup must be opt-in, auditable, and documented as weakening confidentiality against co-located writers. **Not enabled** in IMMORTALITAS default.

## Relation to incremental update

Reusing sealed hashes within one object/manifest is **not** cross-domain dedup — it is explicit manifest continuity (`CAS-INCREMENTAL-UPDATE.md`).

## P1 inheritance

P1 CAS integrity matrix still applies; P2 adds explicit dedup boundary tests.