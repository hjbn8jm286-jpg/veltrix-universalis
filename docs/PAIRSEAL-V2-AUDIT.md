# PAIRSEAL-V2-AUDIT

Branch: `prisma-maxima-aeternitas` · Base: `b7fd29c` · Freeze: `57c5aa9`  
Stage: AETERNITAS Ch.4 · `production_clearance=false`

## Scope

Full review of PRAU v2 PairSeal as inherited from MAXIMA, plus AETERNITAS hardening notes.

## Binding properties (verified in code)

| Property | Mechanism | Evidence |
|---|---|---|
| Container identity binding | Witness MAC over container file | `witness::encode_pair` / `decode_full` |
| Container HMAC binding | `container_mac` in PRAU v2 | `pair_check` BoundOk path |
| `bound_generation` | Auth binds to container generation | `PairCheck::{AuthForward,StaleAuth}` |
| Auth generation | Monotonic `auth_generation` in witness | grant/revoke paths |
| Key purpose separation | `auth_key` / signing wrap / CAS seal key | `seal.rs` |
| Witness integrity | MAC on witness body | decode fails → open fails |
| Version recognition | `WITNESS_V2` gate | unbound v1 / zero-mac compat |
| Old format compat | v1 / zero mac → BoundOk | `pair_check` early return |

## Forbidden substitutions (enforced)

- Cross-container witness swap → container_id / MAC mismatch → Integrity
- Old witness authorizing new container state → StaleAuth → Integrity
- Format downgrade to bypass PairSeal → not claimed as closed; v1 unbound path remains a compat surface (document, do not advertise as PairSeal strength)

## PairCheck outcomes

- **BoundOk** — mac matches (or unbound compat)
- **AuthForward** — older container body, newer auth (`generation < bound_generation`); Custodia bak recovery
- **StaleAuth** — newer/fresher container with stale auth — **deny**

## Residual risks

- Unbound v1 witnesses skip PairSeal (compat).
- PairSeal alone cannot stop consistent triple rollback (see HighWater / I-DUAL-LIMIT).
