# TRUSTED-ANCHOR-ALTERNATIVES

Branch: `prisma-maxima-aeternitas` · Ch.7 · **research only**

| | A Local authenticated HighWater | B Independent remote witness | C Hardware monotonic / protected ledger |
|---|---|---|---|
| Attack boundary | Adversary with FS control can delete/replace HWM unless `require_highwater` + no backup of old triple | Needs compromise of witness service + client | Needs hardware exploit / stolen token |
| Offline | Yes | Limited / queued | Yes if TPM local |
| Performance | Negligible | Network RTT | Device RTT |
| Recoverability | Owner can re-ratchet after verified open | Needs witness admin policy | Needs recovery keys / escrow |
| Hardware dep. | None | None | TPM/HSM |
| Remote trust | None | High | Vendor/platform |
| Privacy | Local only | Witness sees state digests | Platform may attest |
| Cost | Free | Ops + availability | Device cost |
| Portability | High | Medium | Low–medium |

## Federation / multi-party

Deferred. Interesting for CONVERGENTIA; **no implementation claim**.

## Policy

Ordinary local files must **never** be labeled hardware-grade anti-rollback. TPM/HSM/remote witness only after live environment acceptance.
