# STREAM-AUTHORIZATION-REPORT

API: `Container::read_cas_range` · CLI: `prisma stream`

| Check | Result |
|---|---|
| Partition READ required | Denied without grant (`stream_requires_partition_read`) |
| After revoke + reopen | Denied (`stream_denied_after_revoke_on_reopen`) |
| Range read | Offset/length bounded; does not assemble full object |
| Bypassing Prisma rights | **No** — same `access::require` as `read` |

## Explicit limit

Bytes already emitted to a previously authorized caller **cannot be recalled**. Revocation stops **future** reads after auth state is current.
