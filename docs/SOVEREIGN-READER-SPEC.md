# SOVEREIGN-READER-SPEC

Date: 2026-12-08  
Branch: `prisma-maxima-immortalitas`  
Status: **P2D research prototype** — extends `CLI-READER-SPEC`  
Flags: `production_clearance=false` · `live_market=0`

## Authority

All permission checks delegate to **prisma-core** Container + access + PRAU — CLI is not a second auth layer.

## Commands (IMMORTALITAS target)

| Command | Purpose |
|---|---|
| `vista` | Granted object listing (names/metadata policy-bound) |
| `ls` | Partition / object inventory under current subject |
| `stream` | Range read large CAS object |
| `verify` | Integrity + auth generation checks |
| `grant` | Holder-initiated grant (requires GRANT right) |
| `revoke` | Holder-initiated revoke |

Additional from P1 baseline where wired: `import-cas`, `require-hwm`, `open`.

## UX principles

- No requirement to understand chunk hashes or wire magics for read paths.
- Errors map core `Error` variants — no silent downgrade to anonymous read.

## Wire awareness

- Production containers: `PRSM` only
- `PRV2` tooling labeled **research** — reject unknown versions

## Implementation status

Prototype on `prisma-maxima-immortalitas`; not production clearance. GUI/Native adapters out of scope this wave.

## Related

- `READER-PRIVACY-AUDIT.md`
- `docs/CLI-READER-SPEC.md` (AETERNITAS stub)