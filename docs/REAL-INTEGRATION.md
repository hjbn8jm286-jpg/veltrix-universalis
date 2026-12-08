# REAL INTEGRATION — LUMEN SOVEREIGN × MeetingService

Date: 2026-12-08  
Tip: `aaf7cfa` (`lumen-sovereign`)  
Runtime: **HOST_PERSONA** (LUMEN tip crates) + Host Prisma + Host Congressus MeetingService `:7888`

## Verdict

`PASS` for **isolated Hub pilot** path.

Does **not** claim:

- VERITAS joint acceptance
- Hub **production** `Project.prisma`
- private-memory migration
- CONVERGENTIA native EL0 `veltrix.prisma` / `veltrix.persona` live loop
- `production_clearance` / `live_market`

Flags remain: `native_vos=0` · `production_clearance=false` · `live_market=0` · `private_memory_migrated=0`

## Pieces

| Piece | Path / pin |
|---|---|
| Adapter | `tools/lumen-congress` (workspace member) |
| Orchestrator | `scripts/real_integration.py` |
| Hub pilot | `~/Veltrix-Workspace/projects/prisma-lumen-pilot/` |
| Pilot card | `Project.prisma` (JSON pilot schema, not production) |
| Container copy | `containers/Project.prsm.bin` (+ `.auth`) |
| Evidence | `evidence/real-integration/` + `reports/real-integration.txt` |

## Loop covered

1. Live MeetingService health / create / invite / join (file subject as party)
2. LUMEN `persona-core` + `prisma-core` 13-step congress (MeetingFileGate + Autonomia SingleUse)
3. Authorized public evidence posted into live chat; private marker absent
4. Adversarials: forged code, wrong password, standing-private ceiling, post-leave, replay-after-end
5. leave / end + revoke / sleep

## Re-run

```bash
# MeetingService must answer http://127.0.0.1:7888/health
CARGO_NET_OFFLINE=true cargo build --release -p lumen-congress --offline
python3 scripts/real_integration.py
```

## Relation to CONVERGENTIA / UNITAS

- UNITAS prior PASS used Universalis pin `13929d8` host packages.
- This path pins **LUMEN tip** crates in-process; does not rewrite UNITAS / puritas-maintenance.
- CONVERGENTIA `UNITAS-WIRE-GUIDE` / `veltrix.prisma` abi2 remains the native EL0 consume path — separate from this host MeetingService pilot.
