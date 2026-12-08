# OFFLINE-SOVEREIGNTY-MODEL

Date: 2026-12-08  
Branch: `prisma-maxima-immortalitas`  
Flags: `production_clearance=false` · `live_market=0`

## Sovereign offline guarantee (what we can promise)

| Capability | Offline |
|---|---|
| Read granted objects (keys local) | **Yes** — decrypt with local auth + data keys |
| Edit within grants | **Yes** — append/replace per PRAU holder rights |
| Verify integrity (MAC/AEAD) | **Yes** — local crypto |
| Export / portable package (research) | **Yes** — if chunks present |

## What requires fresh authority

| Operation | Needs online / fresh revoke |
|---|---|
| Enforce **global** revocation against copies already leaked | **Cannot** — ciphertext outlives revoke |
| Witness ratchet / monotonic anchor update | **Yes** (DESIGN witness) |
| Fetch missing external CAS chunk | **Yes** — or local package |
| Confirm peer has not accepted rolled-back auth | **Yes** — without hardware/witness |

## Remote revoke while offline

**Cannot promise.** Revocation updates auth state; an offline editor without fetching new `.auth` may continue under stale grants until resync. PairSeal stale-auth rules apply on **next** successful auth load.

## Triple-file rollback offline

Restoring older `.prsm` + `.auth` + `.hwm` together remains **I-DUAL-LIMIT** — offline sovereign read may accept rolled-back policy as coherent local truth.

## Product stance

Sovereign reader is local-first; network is enhancement for revoke freshness and optional witness — not a cloud disk.