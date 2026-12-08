# AETERNITAS Architecture

Date: 2026-12-08  
Branch: `prisma-maxima-aeternitas`  
Upgrade candidate base: `b7fd29c`  
Formal freeze (do not mutate / do not force dependents): `57c5aa9`  
Hub prior: `#310`  
Flags: `production_clearance=false` · `live_market=0`

## Mission

Long-lived, verifiable history; controlled recovery; large sovereign objects; independent reading; stable format evolution — not merely raising size caps.

## Inheritance

PairSeal (PRAU v2) · HighWater · AuthForward · Logical Zones · External CAS candidate · Custodia · Persona · Autonomia

## Candidate isolation

| Item | Policy |
|---|---|
| Freeze `57c5aa9` | Read-only reference for other ecosystems |
| This branch | Independent upgrade candidate |
| Production format force-upgrade | Forbidden |
| Combinable sovereign cloud disk | Not started |

## Workstreams (Ch.41)

1. **P1** Trusted history: PairSeal audit, HighWater required mode, rollback matrix, AuthForward, CAS→Container API  
2. **P2** Streaming large objects, block crypto, incremental + transaction recovery  
3. **P3** Wire v2 competitive draft + CLI sovereign vista reader  
4. **P4** Ecosystem pins, formal models, fuzz, performance, VERITAS handoff  

## Commit discipline

All AETERNITAS changes land only on `prisma-maxima-aeternitas`. Dependents stay on `57c5aa9` until they explicitly re-pin.
