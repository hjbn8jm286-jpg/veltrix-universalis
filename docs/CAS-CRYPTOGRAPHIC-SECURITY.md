# CAS-CRYPTOGRAPHIC-SECURITY

Branch: `prisma-maxima-aeternitas` · Ch.14  
Reuse: existing Prisma AEAD / `seal` core — **no novel ciphers**.

## Per-chunk protection

- Sealed with partition-derived CAS key (`seal::cas_key`)
- AAD binds partition + sealed hash identity
- Tampered sidecar bytes fail open (`cas_tampered_block_fails`)

## Non-claims

Nonce/key schedule hardening and full cross-container replay matrix remain P2 evidence work.
