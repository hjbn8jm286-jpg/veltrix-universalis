# AUTHFORWARD-REGRANT-SECURITY

## Legal re-grant

Owner (holder of GRANT) may grant again after revoke. Implementation:

1. `grant_to` updates in-memory rights  
2. Overlapping revocation tombstones cleared for granted rights  
3. `auth_generation` increments  
4. `write_file` does **not** re-apply disk revocations when local `auth_generation` is ahead  

## Illegal revival (tested)

| Attack | Outcome |
|---|---|
| Non-GRANT subject self re-grant | Denied |
| Restore pre-revoke `.auth` under newer container | Integrity (StaleAuth) |
| Old `.prsm` + current `.auth` (AuthForward) | Opens; **current** revocations still apply until legal re-grant |
| Forged higher auth generation without key | Cannot MAC witness |

Legal new authorization ≠ silent resurrection of historical grants.
