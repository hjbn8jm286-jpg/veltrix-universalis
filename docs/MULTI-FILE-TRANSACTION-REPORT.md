# MULTI-FILE-TRANSACTION-REPORT

## Commit order (`write_file`)

1. Durable `.prsm`  
2. Durable `.auth`  
3. Durable `.hwm`  

CAS: chunks durable **before** Manifest lands in step 1 (for `import_cas` / `patch_cas`).

## Windows (honest)

| Scenario | Behavior |
|---|---|
| `.prsm` ok, `.auth` fails | Advanced container; open may Deny/Integrity depending on key_schedule / missing auth |
| `.auth` ok, `.hwm` fails | Pair may open; `require_highwater` → Denied if mark missing |
| CAS chunk missing, Manifest published | Read/materialize Integrity; open may still succeed |
| Revoke returned then crash | If `.auth` durable completed, revocation held; else prior auth |
| Restore old `.auth` under new `.prsm` | StaleAuth → Integrity (not a recovery of failed txn) |
| DiskFull budget | `save_with_budget` refuses; prior generation remains |

**Forbidden:** restoring old auth to “fix” a partial commit.
