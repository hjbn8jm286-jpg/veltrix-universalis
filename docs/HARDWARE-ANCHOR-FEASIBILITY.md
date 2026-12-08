# HARDWARE-ANCHOR-FEASIBILITY

Date: 2026-12-08  
Branch: `prisma-maxima-immortalitas`  
Status: **MODEL_ONLY** (no live evidence)  
Flags: `production_clearance=false` · `live_market=0`

## Scope

Assess feasibility of `AnchorKind::HardwareBackedMonotonic` — **not** an implementation claim.

## Model assumptions (research)

| Assumption | Note |
|---|---|
| Monotonic counter | Increments only forward; old values unreadable for rewrite |
| Tamper response | Reset or brick on physical attack (platform-specific) |
| Binding | Counter tied to `container_id` + `auth_generation` admission |

## What macOS Keychain is **not**

- Encrypted storage with backup/restore **is rollbackable** with adversary filesystem + old backup
- No global monotonic auth generation across arbitrary restores
- **≠** hardware anti-rollback anchor for I-DUAL-LIMIT

## Platform gaps (honest)

- No in-tree Secure Enclave integration tested for IMMORTALITAS
- VMs and clones duplicate counter state — witness may be needed
- TEE availability uneven across sovereign reader targets

## Path to upgrade maturity

1. Live probe on target hardware (counter monotonicity under restore attack)  
2. Document failure modes (clone, backup, migration)  
3. Independent security review  
4. Only then move from MODEL_ONLY toward Implemented  

Until step 1–3: **do not claim** hardware rollback prevention in product copy.

## Related

- `TRUSTED-ANCHOR-CANDIDATES.md` (C)
- `I-DUAL-LIMIT-FORMAL-BOUNDARY.md`