# FULL-RESOLVE-STATUS

Date: 2026-12-09  
Branch: `prisma-maxima-transitus`  
Demand: 「要求全部解决」— honest closure matrix

## Solved / Mitigated in-repo (this tip)

| Issue | Status | Mechanism |
|---|---|---|
| Host `.auth`/`.hwm`/CAS crash durability | **Solved (Host)** | `durable::write_durable` + CAS `sync_all` |
| Multi-file publish crash window | **Solved (Host)** | `.prsm.txn` commit journal; open auto-completes sidecars |
| Same-directory triad rollback (I-DUAL-LIMIT class) | **Mitigated when configured** | `enable_external_witness(path)` on **separate** volume/path → Denied |
| Wire v2 research default | **Conditional select B** | `SELECTED_RESEARCH_DEFAULT = ExtensiblePartitionTable` — **not** production crown |
| Local HighWater | **Implemented** | unchanged |
| Independent monotonic witness (file) | **Implemented (Host)** | `FileWitness` |
| Hardware anti-rollback | **MODEL_ONLY** | `probe_hardware_monotonic` returns unavailable — **not forged** |
| Native durability | **BLOCKED** | awaits CONVERGENTIA REQ-VOS-STORAGE-DURABILITY-001 |
| Ecosystem pin `57c5aa9` lift | **Not done** | requires VERITAS + founder — red line |
| `production_clearance=true` | **Forbidden without approval** | remains `false` |
| Sovereign cloud disk | **Not started** | red line |

## What 「全部解决」cannot mean here

Without real TPM/HSM acceptance, CONVERGENTIA Native storage, independent VERITAS sign-off, and founder pin approval, claiming “everything solved” would **forge** clearance. Those gates stay explicit.

## Operator guidance

1. Production files: stay on Wire v1 / pin `57c5aa9` until promoted.  
2. High assurance Host: `enable_require_highwater` + `enable_external_witness` on another volume.  
3. Native / market: wait CONVERGENTIA + VERITAS.
