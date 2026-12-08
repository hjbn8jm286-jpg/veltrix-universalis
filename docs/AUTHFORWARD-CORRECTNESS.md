# AUTHFORWARD-CORRECTNESS

Branch: `prisma-maxima-aeternitas` · Ch.8  
Tests: `aeternitas_authforward.rs`, `custodia.rs`, `maxima_pair_seal.rs`

## Distinction

| Recovery | Meaning |
|---|---|
| Content recovery | Older `.prsm` body under **current** `.auth` (AuthForward) |
| Auth recovery | Restoring old `.auth` — generally **forbidden** (StaleAuth) |

## Verified properties

1. Legal owner can open AuthForward (hwm removed or admits_ex) and read restored content.
2. Current revocations remain effective after content rollback.
3. Current auth generation is retained from the witness, not reset from old body.
4. Historical grants do not revive solely via content restore.
5. Partition rights do not expand under AuthForward.
6. `require_highwater` + missing HWM denies AuthForward open (no silent downgrade).
7. Legal **re-grant** after revoke clears overlapping revocation tombstones and does not re-apply stale disk revocations when local `auth_generation` is ahead (`write_file`).

## Custodia compatibility

Backup/restore keeps revocation (`custodia::backup_restore_keeps_a_revocation`). PairSeal AuthForward is the intentional exception that preserves that path.
