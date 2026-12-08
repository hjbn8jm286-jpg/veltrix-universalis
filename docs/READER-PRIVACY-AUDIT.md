# READER-PRIVACY-AUDIT

Date: 2026-12-08  
Branch: `prisma-maxima-immortalitas`  
Flags: `production_clearance=false` · `live_market=0`

## Scope

Sovereign reader CLI + prisma-core caches/logs on a single host.

## `vista` / listing privacy

| Risk | Mitigation (design intent) |
|---|---|
| Unauthorized object **name** leak | `vista` lists only objects permitted by current subject grants |
| Cross-partition enumeration | Denied without grant on partition |
| Metadata fields (size, kind) | Exposed only when READ (or list policy) allows |

Cannot hide existence of granted objects from the grantee — that is intended functionality.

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

**Cannot recall disclosed bytes.** If user streamed plaintext to terminal or export file, revoke does not erase those copies. Document in operator docs, not a reader bug.

## Open items

- Formal redaction audit of `tracing` hooks (if enabled in debug builds)
- Terminal scrollback outside process control