# P1 Independent Acceptance Package (parallel to P2)

## Fixed coordinates (immutable for this review)

| Item | Value |
|---|---|
| Feature/security candidate | `ec05d89f1c30ad819c8da4074496b3ecbc8e1495` |
| Evidence pin | `0c5a4e936ded54b6b6c07530e13a7f36719e0f0b` |
| Diff feature→evidence | Docs + SHA256SUMS + reverify log + candidate.sha only |
| Ecosystem pin | `57c5aa9` — **no replacement without VERITAS + founder** |
| Hub | `#361` ← `#345` |

## 101 regression accounting (exact)

See `docs/FULL-REGRESSION-REPORT.md` on `0c5a4e9`:

- prisma-core integration **86**
- prisma-core lib **3**
- persona-core **12**
- **Total 101** · 0 failed  
- Log: `reports/aeternitas-sigillum-full-regression.txt`  
- Tip reverify: `reports/aeternitas-sigillum-reverify.txt`

## VERITAS priority (unchanged)

CAS Manifest/chunk auth · regrant/tombstones · auth generation · require_highwater · I-DUAL-LIMIT open · commit boundaries · AuthForward.

**P2 must not delay this review.** Dev-side green ≠ independent pass.
