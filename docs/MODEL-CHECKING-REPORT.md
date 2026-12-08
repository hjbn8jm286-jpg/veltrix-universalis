# MODEL-CHECKING-REPORT

Date: 2026-12-08  
Branch: `prisma-maxima-immortalitas`  
Flags: `production_clearance=false` · `live_market=0`

**This is not a cryptographic proof.** Executable unit models explore policy and parse gates only.

## Models in tree

| Model | Location | Intent |
|---|---|---|
| Partition permission world | `prisma-core/src/partition_model.rs` | Grant/revoke, cross-partition leak guard |
| Wire v2 gate | `prisma-core/src/wire_v2/mod.rs` + codec tests | Magic/version/frame exact length |
| Candidate roundtrip | `candidate_{a,b,c}.rs` `#[cfg(test)]` | Encode/decode equality |
| Trusted anchor maturity | `trusted_anchor.rs` tests | Local HWM admit/ratchet |

## Assumptions (explicit)

- Grants list is authoritative in-memory — no concurrent adversarial writer
- Crypto correct if keys secret — AEAD not modeled at bit level
- Frame parser trusted code — adversary supplies bytes only
- No network witness modeled (B remains DESIGN)

## Not covered

- Full PairSeal state explosion
- CAS store concurrency
- I-DUAL-LIMIT triple restore (documented counterexample, not model-busted)

## Planned expansion

Property tests linking `partition_model::World` to Container ACL — **not complete** this wave. See `FORMAL-VERIFICATION-REPORT.md` lineage.

## Verdict

Models increase confidence in **parse rejection** and **grant algebra** under assumptions. They do **not** substitute VERITAS or math proof.