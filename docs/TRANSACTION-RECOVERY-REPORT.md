# TRANSACTION-RECOVERY-REPORT

## Commit boundary (CAS import)

1. Seal + put chunks into `.cas/`  
2. Append Manifest record in-memory  
3. `write_file` → atomic container replace + auth + HWM  

| Failure mode | Observed / expected |
|---|---|
| Chunks on disk, Manifest not committed | Orphans ignored; no object index entry (`cas_chunks_without_manifest_commit_do_not_appear_as_objects`) |
| Manifest commit / container save fail | Prior generation remains if atomic replace fails before rename completes |
| HWM update fail after container write | Partial; PairSeal still binds; require_highwater next open may Deny — **known sharpness** |
| Multi-process grant | `auth_generation` / Denied on stale writer |
| Disk full | Io / budget errors |

## Non-claim

Three independent files are **not** one distributed atomic transaction. Do not reset auth state to hide incomplete commits.
