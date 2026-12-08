# PORTABLE-PACKAGE-ACCEPTANCE

Date: 2026-12-08  
Branch: `prisma-maxima-concordia`  
P2B pin: `3504d92` · PRCP `VERSION=1`  
Flags: `production_clearance=false` · `live_market=0`

## Scope

Self-contained CAS portable package (`MAGIC=PRCP`) export/import for a single object — research acceptance, not production clearance.

## Acceptance checklist

| ID | Criterion | Result |
|---|---|---|
| PP-1 | Round-trip export → validate → materialize equals source bytes | **PASS** — `immortalitas_p2b_cas`, `cas_portable::tests` |
| PP-2 | Incomplete package (missing chunk hash) **rejects** | **PASS** — `portable_package_round_trip_and_incomplete_reject` |
| PP-3 | Manifest/chunk count mismatch **rejects** | **PASS** — `PortablePackage::validate` |
| PP-4 | PRCP distinct from PRSM/PRV2 magic | **PASS** — hierarchy doc |
| PP-5 | External-CAS-only export requires explicit store resolution | **Design** — no ambient fetch |
| PP-6 | Cross-domain chunk reuse in package build | **Denied** — dedup policy |
| PP-7 | Production default enable | **No** — research CLI `export-cas-package` / `import-cas` |
| PP-8 | GUI/Native portable UX | **Pending** |

## CLI evidence

`export-cas-package` / import paths on `89261ed` evidence pack (`prisma-cli`).

## Non-claims

- Not a full container backup format
- Does not solve I-DUAL-LIMIT for triple sidecars
- Operator must protect package at rest (encryption is chunk-level CAS sealing, not package-level wire upgrade)

## Related

`docs/CAS-PORTABLE-PACKAGE.md` · `docs/PATCH-CAS-SECURITY.md`