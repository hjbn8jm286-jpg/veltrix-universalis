# WIRE-V2-SPEC

Date: 2026-12-08  
Branch: `prisma-maxima-immortalitas`  
Status: **research candidate — not a completed standard**  
Flags: `production_clearance=false` · `live_market=0`

Code: `prisma-core/src/wire_v2/` (`STAGE=IMMORTALITAS-WIRE-V2`, `STAGE_VERSION=0.1.0-research`)

## Purpose

Research framing for a sovereign container header distinct from production Wire v1. Nothing in this module replaces Genesis / `PRSM` containers without an explicit migration tool and independent review.

## Magic and version

| Field | Value | Notes |
|---|---|---|
| MAGIC | `PRV2` (4 bytes) | Must differ from production `PRSM` |
| Version | `2` (`u16` LE) | `VERSION_CANDIDATE` — unknown version **must reject** |

`require_v2_magic` and `reject_v2_as_v1` enforce mutual exclusion with v1 readers.

## Frame layout

```
MAGIC (4) | VER (u16 LE) | LEN (u32 LE) | BODY (exactly LEN bytes)
```

- Total frame size = `10 + LEN`; trailing bytes **reject** (`BadLength`).
- `LEN` overflow vs actual buffer **reject** (`Truncated` / `BadLength`).
- Body is canonical PBE (`pbe::decode_exact`).

See `prisma-core/src/wire_v2/codec.rs`.

## Body (research)

Body structure depends on `Architecture` tag inside PBE map:

| Architecture | Struct | Key fields |
|---|---|---|
| `A-fixed-five` | `FixedHeader` | `container_id`, `generation`, `partitions[]` sealed blobs |
| `B-extensible-table` | `ExtensibleHeader` | `table_version`, `partitions[]` with `id`, `key_id`, `policy_flags`, `sealed` |
| `C-layered-envelope` | `LayeredEnvelope` | `inner_v1` (opaque), `layers[]` named sealed blobs |

**Auth scope:** header codecs seal opaque partition payloads; grant/auth algebra remains in Container + PRAU v2 — not redefined here.

## Partition table (candidate B)

- `MAX_PARTITIONS = 64`
- Unique non-empty `id` (UTF-8, no NUL), max 64 chars
- `key_id`: 16-byte partition key handle (research)
- `policy_flags`: `u32` research bitmask — not frozen for production
- `table_version`: independent of wire `VERSION`

## Extensions

Unknown map keys in body: **reject** at decode (canonical PBE maps only known fields at this layer). Future extensions require a new `table_version` or new `Architecture` variant — never silent accept.

## Lengths and offsets

All lengths are explicit (`u32` frame body, `u64` generation, chunk sizes elsewhere in CAS specs). No implicit NUL-terminated strings in binary frame.

## Required rejections

| Input | Expected |
|---|---|
| Wrong magic | `Unsupported` |
| `VER != 2` | `Unsupported` |
| `10 + LEN != file len` | `BadLength` |
| Non-canonical PBE | `UnsortedMap` / `Trailing` / etc. |
| v2 bytes presented to v1 parser | `Unsupported` (research wire) |

## Migration stance (research)

- v1 → v2: **explicit** migrate tool only (`FORMAT-COMPATIBILITY-MATRIX.md`)
- v2 → v1 export: loss report required; no silent downgrade

## Status

**Research candidate.** Not deployed, not VERITAS-cleared, not an ecosystem pin. P1 remains `ec05d89` / evidence `0c5a4e9`; dependents stay `57c5aa9`.