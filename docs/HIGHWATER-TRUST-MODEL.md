# HIGHWATER-TRUST-MODEL

Branch: `prisma-maxima-aeternitas` · AETERNITAS Ch.5  
Flags: `production_clearance=false` · not hardware / not remote witness

## Threat model

**Adversary** controls the filesystem beside an unlocked or offline container: can replace, delete, or corrupt `.prsm`, `.auth`, `.hwm`, and CAS sidecars. Does **not** hold the container master/password.

**Goal of HighWater:** raise the cost of rolling a *consistent* old `(prsm, auth)` pair by retaining a locally authenticated mark of the highest seen `(generation, auth_generation, container_mac)`.

**Out of scope (not claimed):** TPM/HSM monotonic counters, Hub remote attestation, multi-party federation.

## File: `.prsm.hwm` / `<path>.hwm`

| Aspect | Behavior |
|---|---|
| Authentication | HMAC via `auth_key(master)` over `PRHW` body |
| Container binding | `container_id` in body; decode rejects foreign id |
| Generations | Stores `generation` + `auth_generation` + `container_mac` |
| Init | Written on save alongside auth |
| Read | Open path: decode + `admits_ex` |
| Update | Ratchet on save (`write_highwater`) |
| Missing (optional) | PairSeal only — opens (documented downgrade) |
| Missing (`require_highwater=true`) | **Denied** — no silent weaker mode |
| Corrupt | Integrity / open error |
| Foreign HWM | Integrity (id or MAC fail) |
| Migration | Candidate-only; freeze `57c5aa9` dependents unchanged |
| Backup/restore | Restoring older HWM alone does **not** deny a newer pair (HWM is a floor). Full trusted rollback of all three remains **I-DUAL-LIMIT** |

## `require_highwater`

Persisted bool on container. When set, absence of HWM → `Denied`. Enable via `Container::enable_require_highwater()`.

## Admits semantics

Observed state must not be **strictly behind** the mark. AuthForward may pass when current `auth_generation` is at/above the mark (Custodia).

## Explicit non-claims

- Local HWM is **not** hardware-grade anti-rollback.
- Deleting optional HWM disables this layer.
- Regenerating a “latest” mark from an old backup alone is forbidden as a trust story; only ratchet from live verified open+save.
