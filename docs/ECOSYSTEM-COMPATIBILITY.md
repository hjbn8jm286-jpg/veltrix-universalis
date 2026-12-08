# ECOSYSTEM-COMPATIBILITY

## For CONVERGENTIA

| Deliverable | Notes |
|---|---|
| CAS Container API | `import_cas`, `read_cas_range`, kind `cas.external` |
| Manifest integrity | Parse + hash self-bind + chunk AEAD + logical hash |
| HighWater required | Persisted `require_highwater` |
| AuthForward re-grant | Tombstone clear by GRANT holder only |
| PRAU | v2 PairSeal unchanged for BoundOk/AuthForward/StaleAuth |
| CLI | `ls` `stream` `import-cas` `revoke` `require-hwm` |
| Diff vs `57c5aa9` | AETERNITAS candidate only — **do not auto-repin** Evolutio / Fabric / FORGE / V-Lens / AURUM |

Native ABI: no unilateral change.
