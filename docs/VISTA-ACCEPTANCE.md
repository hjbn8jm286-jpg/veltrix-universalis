# VISTA-ACCEPTANCE

Date: 2026-12-08  
Branch: `prisma-maxima-concordia`  
P2D pin: `89261ed`  
Flags: `production_clearance=false` · `live_market=0`

## CLI `vista` — **implemented (real)**

Command: `prisma vista --container <path> --password … [--subject …]`

Behavior (`prisma-cli/src/main.rs`):

- Opens container with policy
- Prints subject, generation, `auth_generation`, `require_hwm`
- Lists **only** partitions/objects visible via `partition_index` / `object_index` (grant-gated)

### Acceptance

| ID | Check | Status |
|---|---|---|
| V-CLI-1 | Command exists and runs against test containers | **PASS** — evidence `89261ed` |
| V-CLI-2 | No CAS paths / keys in listing | **PASS** — names + kinds only |
| V-CLI-3 | Denied partition omitted from index | **PASS** — core API contract |
| V-CLI-4 | `read` / `stream` / `export` still separate commands | **PASS** — reader not conflated with vista |

## GUI reader — pending

| ID | Check | Status |
|---|---|---|
| V-GUI-1 | Granted-only object browser | **Pending** |
| V-GUI-2 | No cross-partition leak via UI cache | **Pending** |
| V-GUI-3 | Error strings redact plaintext | **Pending** |

## Native reader — pending

| ID | Check | Status |
|---|---|---|
| V-NAT-1 | Adapter over same index APIs | **Pending** |
| V-NAT-2 | Durability-independent listing | **Pending** (Native **NOT_TESTED**) |

## Non-claims

- `vista` ≠ full sovereign reader (no `diff` / `history` in vista subcommand)
- GUI/Native not required for CONCORDIA Ch.24 CLI exit criterion E1

## Related

`CLI-READER-SPEC.md` · `SOVEREIGN-READER-SPEC.md` · `READER-PRIVACY-AUDIT.md`