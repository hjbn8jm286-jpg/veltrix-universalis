# CANONICAL-ENCODING-SPEC

Date: 2026-12-08  
Branch: `prisma-maxima-immortalitas`  
Flags: `production_clearance=false` · `live_market=0`

## PBE v1 (production and research bodies)

Implementation: `prisma-core/src/pbe.rs`

### Map canonical order

- Keys: UTF-8 text, strictly **increasing by raw byte order**.
- Duplicate keys: **reject** at `pbe::map` build time.
- Decoder: **reject** non-sorted maps (`UnsortedMap`) — no repair.

Insertion order in `pbe::map(vec![...])` does not matter; encode sorts.

### Scalar rules (summary)

- Integers: minimal unsigned LEB128; zigzag for signed.
- `decode_exact`: consumed bytes must equal input length (`Trailing` otherwise).
- Limits: `MAX_DEPTH`, `MAX_BYTES`, `MAX_ITEMS` — exceed → `TooLarge` / `Depth`.

## Wire v2 frame (research)

```
| MAGIC (4) | VER (u16 LE) | LEN (u32 LE) | BODY (LEN bytes) |
```

Rules (`wire_v2/codec.rs`):

1. `MAGIC` must be `PRV2`; `VER` must be `2`.
2. Frame byte length **exactly** `10 + LEN`.
3. `LEN` > remaining buffer → `Truncated`.
4. `10 + LEN` overflow → `TooLarge`.
5. Any trailing byte after body → `BadLength`.
6. `BODY` must be canonical PBE.

Production v1 wire uses `PRSM` framing elsewhere in corpus — do not mix magics in one file.

## Overflow reject checklist

| Check | Error |
|---|---|
| Body > `u32::MAX` | `TooLarge` |
| Frame length mismatch | `BadLength` |
| PBE over `MAX_BYTES` | `TooLarge` |
| Non-canonical map | `UnsortedMap` |

## Interop

Encoders and decoders in CI must agree on canonical form. Fuzz targets: `wire_v2/fuzz.rs`, corpus adversarial suites (P1).