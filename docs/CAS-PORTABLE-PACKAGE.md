# CAS-PORTABLE-PACKAGE

Date: 2026-12-08  
Branch: `prisma-maxima-immortalitas`  
Flags: `production_clearance=false` · `live_market=0`

Implementation: `prisma-core/src/cas_portable.rs`

## PRCP package

| Field | Value |
|---|---|
| MAGIC | `PRCP` (4 bytes) |
| VERSION | `1` (`u16` LE) |
| Struct | `PortablePackage` |

Contents:

- `container_id`, `partition`, `object_name`
- `manifest` (`SealedCasManifest`)
- `chunks[]`: `{ hash, sealed }` for every manifest entry

Framed with PBE body + length prefix (package-local; distinct from `PRV2`).

## Modes

| Mode | Chunks | Use |
|---|---|---|
| **Self-contained** | All hashes in package | Offline handoff, archive export |
| **External CAS** | Package has manifest only; chunks live in store | Caller must resolve store separately |

External CAS dependency remains **explicit** — importers must not assume ambient global chunk pool.

## Validation

`PortablePackage::validate()`:

- Manifest chunk count matches `chunks` length
- Every manifest hash appears exactly once in package
- Content hash consistency (research checks)

## Missing chunk

Opening or importing when a required hash is absent: **reject** (`NotFound` / integrity) — no silent fetch from unrelated domains.

## Security

Sealed chunks remain partition-bound; package does not bypass Container grant checks on import. Cross-container chunk paste must fail open or policy deny.

## Status

Research (P2B). Not ecosystem-pinned.