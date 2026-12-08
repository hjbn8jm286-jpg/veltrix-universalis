# LOGICAL-ZONES-SPEC

Branch: `prisma-maxima-aeternitas` · Ch.20  
Inherit: existing `zone/*` prefix model from MAXIMA.

## Clarifications

- Logical five zones ≠ five independent key sets.
- Logical Zones ≠ Custodia L0–L4 protection levels.
- Zone objects map to real cryptographic partitions with inherited grants / projection rules.

Formal zone table and edit rules: extend from `zone.rs` in a follow-on commit; do not hard-freeze Wire v2 five-partition layout here.
