# READER-PRIVACY-AUDIT

Date: 2026-12-08  
Branch: `prisma-maxima-concordia`  
Flags: `production_clearance=false` · `live_market=0`

## Scope

Sovereign reader surfaces: CLI `vista` / `read` / `stream` + prisma-core caches/logs on a single host.

## `vista` / listing privacy

| Risk | Mitigation (design intent) |
|---|---|
| Unauthorized object **name** leak | `vista` lists only objects permitted by current subject grants |
| Cross-partition enumeration | Denied without grant on partition |
| Metadata fields (size, kind) | Exposed only when READ (or list policy) allows |

Cannot hide existence of granted objects from the grantee — intended functionality.

## CONCORDIA additions (P3)

| Item | Note |
|---|---|
| PRV2 table metadata (candidate B) | ids/flags visible on wire — **sovereign reader does not fix**; blocks Wire v2 crowning |
| PRCP portable import | Package carries object name + partition; operator-controlled handoff |
| `patch-cas` CLI | Does not expand listing surface; mutates CAS objects under WRITE |

## Caches

| Cache | Concern | Guideline |
|---|---|---|
| Decrypted plaintext buffers | Residual read after close | Drop on command exit; no shared cross-user cache |
| Parsed auth graph | Grant structure leak | Process-local; no world-readable temp files |
| CAS chunk store | Cross-container dedup oracle | Default deny cross-domain (`CAS-DEDUPLICATION-SECURITY.md`) |

## Logs and errors

- Errors must not echo decryptable payloads or keys.
- Pathnames in errors: only paths operator supplied — avoid dumping sibling object names on deny.

## Recall limitation

**Cannot recall disclosed bytes.** Revoke does not erase terminal or export copies.

## Open items

- Formal redaction audit of `tracing` hooks (debug builds)
- GUI/Native scrollback and shared GPU buffers — **pending** (`VISTA-ACCEPTANCE.md`)
- Wire v2 metadata side-channel review tied to `WIRE-V2-SELECTION-REPORT.md`

## Related

`SOVEREIGN-READER-SPEC.md` · `PARTITION-SECURITY-AUDIT.md`