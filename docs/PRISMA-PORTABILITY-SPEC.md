# PRISMA-PORTABILITY-SPEC

Branch: `prisma-maxima-aeternitas` · Ch.19 · draft

| Mode | Description |
|---|---|
| Independent single-file | Classic `.prsm` (+ `.auth`/`.hwm`) without CAS |
| External-CAS dependent | `.prsm` + `.cas/` sidecar required |
| Portable full pack | Bundle container + auth + hwm + cas tree |
| Authorization subset | Export granted objects only |
| Backup/restore pack | Consistent triple (+ cas) |

Missing external blocks must **not** present as fully available.
