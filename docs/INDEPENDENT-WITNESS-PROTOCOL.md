# INDEPENDENT-WITNESS-PROTOCOL

Date: 2026-12-08  
Branch: `prisma-maxima-immortalitas`  
Status: **DESIGN** — not a deployed service  
Flags: `production_clearance=false` · `live_market=0`

Type: `WitnessUpdate` in `prisma-core/src/trusted_anchor.rs`

## Minimal fields

| Field | Purpose |
|---|---|
| `container_id` | 16-byte container identity |
| `auth_generation` | Proposed monotonic auth epoch |
| `state_digest` | 32-byte commitment to accepted container/auth state |
| `previous_auth_generation` | Link to prior epoch (fork detection) |

## Admission rule (design)

Witness stores highest seen `auth_generation` per `container_id`. Update accepted iff:

- `auth_generation > stored` (strict increase), and  
- `previous_auth_generation` matches stored (no silent fork), and  
- Optional: `state_digest` matches verifier-computed digest of public metadata

## Privacy

- **No private object body** in witness message
- **No** manifest plaintext names required at witness (digest-only design)
- Witness learns: container id, generation integers, digest — traffic analysis still applies

## Explicit non-goals

- No public deploy ceremony specification
- No fee market / chain selection
- No promise of liveness or global ordering beyond per-container monotonicity

## Offline readers

Witness freshness required only for operations that need **post-revoke** global truth. Offline read of already-local ciphertext remains possible — see `OFFLINE-SOVEREIGNTY-MODEL.md`.

## Maturity

`IndependentMonotonicWitness` = **DESIGN**. Does not close I-DUAL-LIMIT until integrated with open semantics and live tests.