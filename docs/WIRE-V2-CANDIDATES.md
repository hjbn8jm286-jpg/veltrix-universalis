# WIRE-V2-CANDIDATES

Date: 2026-12-08  
Branch: `prisma-maxima-immortalitas`  
Status: **research comparison — no winner declared**  
Flags: `production_clearance=false` · `live_market=0`

Implementations: `prisma-core/src/wire_v2/candidate_{a,b,c}.rs`

Wire v2 is **not** a completed formal standard. This document compares three research architectures only.

## Candidates

| ID | Name | Module |
|---|---|---|
| **A** | Fixed Sovereign Partitions | `candidate_a` — exactly five sealed partitions (`alpha`…`epsilon`) |
| **B** | Extensible Partition Table | `candidate_b` — versioned table, ≤64 entries, `key_id` + `policy_flags` |
| **C** | Layered Sovereign Envelope | `candidate_c` — opaque `inner_v1` + named `outer_layers` |

Shared framing: `MAGIC=PRV2`, `VERSION=2`, `codec::frame` — see `WIRE-V2-SPEC.md`.

## Comparison matrix

Legend: **strong** / **moderate** / **weak** / **mixed** — qualitative engineering judgment, not a scorecard.

| Dimension | A Fixed five | B Extensible table | C Layered envelope |
|---|---|---|---|
| **Crypto isolation** | **strong** per slot; count fixed at five | **strong** per entry; isolation follows table row keys | **mixed** — v1 core shares one legacy key envelope; outer layers add slots |
| **Permission expressiveness** | **moderate** — policy inside sealed blobs; table layer opaque | **moderate+** — `policy_flags` surfaced in header (research only) | **moderate** — extensions named but not a full ACL algebra in wire |
| **Extensibility** | **weak** — schema change needs new architecture enum value | **strong** — add rows within `MAX_PARTITIONS` | **strong** for additive outer layers; **weak** for mutating inner v1 |
| **Parse complexity** | **low** — fixed array length | **moderate** — duplicate-id reject, bounds on id length | **moderate** — inner_v1 intentionally unparsed; two-tier walk |
| **Metadata leakage** | **moderate** — five partition presence + blob sizes visible | **moderate+** — ids, `key_id`, flags, sizes visible | **mixed** — v1-shaped inner may leak legacy metadata; outer names visible |
| **Long-term compat** | **moderate** — simple but rigid | **moderate** — table_version can evolve | **strong** for v1 tools on inner; v2-only features in outer |
| **Large objects** | Same as v1 CAS path — wire carries sealed partition refs, not bulk payload | Same | Same — layering does not change chunk store semantics |
| **Native cost** | **low** encode/decode | **moderate** — variable table | **moderate** — copies inner + layers |
| **Recovery** | **moderate** — lose one slot without others if keys independent | **moderate** — partial table corruption detectable per row | **moderate** — inner may be recoverable by v1 tooling; outer needs v2 |

## Research notes

- **A** minimizes parser attack surface and partition ambiguity; risks product lock-in to five crypto domains.
- **B** matches dynamic partition add/remove research goals; requires strict canonical table ordering and unknown-row policy.
- **C** optimizes coexistence with production v1 readers on `inner_v1`; risks dual-trust paths if outer policy contradicts inner grants.

## Non-decision

No candidate is selected for standardization in IMMORTALITAS. Competitive codecs exist for fuzzing and migration experiments only. Production containers remain Wire v1 (`PRSM`).

## Evidence

- Tests: `prisma-core/tests/immortalitas_p2a_wire.rs` (when build green)
- Fuzz probes: `prisma-core/src/wire_v2/fuzz.rs`
- Prior sketch: `docs/WIRE-V2-DRAFT.md` (AETERNITAS era — superseded for candidate detail by this file)