# SECURITY-BASELINE-PROMOTION

Date: 2026-12-08  
Branch: `prisma-maxima-concordia`  
Flags: `production_clearance=false` · `live_market=0`

## Baseline comparison

| Phase | Branch / pin | Scope | production_clearance | Ecosystem pin |
|---|---|---|---|---|
| **Ecosystem freeze** | `57c5aa9` | Pre-AETERNITAS formal dependents | false | **57c5aa9** |
| **P1 SIGILLUM** | `ec05d89` / evidence `0c5a4e9` | CAS integrity, HWM, AuthForward, rollback matrix | false | 57c5aa9 unchanged |
| **P2 IMMORTALITAS** | P2A–D + `201c779` | Wire v2 research, patch/portable, anchors MODEL/DESIGN | false | 57c5aa9 unchanged |
| **P3 CONCORDIA** | `prisma-maxima-concordia` | Docs, audits, conditional Wire v2 preference | false | 57c5aa9 unchanged |

## Security posture delta (honest)

| Area | P1 | P2 | P3 docs |
|---|---|---|---|
| Production wire | PRSM v1 | PRSM v1 | PRSM v1 |
| Rollback detection (local files) | I-DUAL-LIMIT open | Open | Open |
| Hardware anchor | N/A | MODEL_ONLY | MODEL_ONLY |
| CAS incremental | — | `patch_cas` + tests | Audited |
| Sovereign listing | Spec | CLI `vista` real | Acceptance doc |
| VERITAS | Parallel package | Non-blocking | Handoff updated |

## Optional future pin path (not executed)

**No auto pin change on this branch.** A future promotion would require **all** of:

1. Independent VERITAS pass on P1 evidence `0c5a4e9` (and any new security commits)
2. Founder explicit ecosystem re-pin decision
3. Wire v2 **formal** standard (if any) with migrate/loss tools — not CONCORDIA conditional preference alone
4. Native durability evidence via CONVERGENTIA if Native claims are in scope
5. `production_clearance` gate reviewed with Custodia L4 checklist

Candidate sequencing (documentation only):

```
57c5aa9 (current formal)
  → optional: 0c5a4e9 (P1 evidence) for security-focused dependents
  → optional: P2 tip only after VERITAS + explicit Wire/CAS product scope
  → CONCORDIA branch does not substitute for either pin
```

## Related

`VERITAS-HANDOFF.md` · `CONCORDIA-ARCHITECTURE.md` · `P1-P2-INDEPENDENT-REVIEW-PACKAGE.md`