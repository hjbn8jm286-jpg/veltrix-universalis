# UNIVERSALIS

Branch: `prisma-maxima-transitus`  
Stage: `UNIVERSALIS`  
Flags: `production_clearance=false` · `live_market=0`

This is not a finished universal converter. Each cell below is what the code actually does.

## Phase 0 — INVENTARIUM

Existing Prisma remains Wire v1 (`PRSM`): PairSeal, HighWater, AuthForward, CAS, commit journal, external witness. UNIVERSALIS sits on `Container::import_original` / `export_converted` and `object::content_hash`. It does not replace the container format.

## Capability levels

| Level | Meaning |
|---|---|
| Full | Parser and exporter implemented and tested for the stated subset |
| Partial | Real extract or text mapping, with an explicit loss report |
| None | Not implemented. WRAP/EXTRACT of original bytes still works |

WRAP, EXTRACT, and STREAM-as-bounded-copy are true for every listed format id (57). PARSE/EDIT/EXPORT/ROUNDTRIP are **not**.

## What is actually implemented

| Format | Parse | Export / route | Round-trip |
|---|---|---|---|
| TXT, Markdown, CSV, JSON, JSONL, SQL, source | Full for the subset in `json_csv.rs` | Yes, within that subset | Semantic for MD/CSV/JSON; byte identity for TXT and WAV |
| DOCX | Partial: `word/document.xml` text | TXT / Markdown, loss reported | No |
| XLSX / PPTX / ODT | Partial XML text or sheet cells | XLSX→CSV only | No |
| ZIP / EPUB | Partial: entry names, `..` rejected | No | No |
| EML | Partial: Subject + body | TXT | No |
| WAV | Partial: header | Identity copy only | Byte identity |
| PDF, images, video, RAR, 7z, SQLite, legacy DOC/XLS/PPT | None | Refused | No |

## Refused on purpose

- PDF→Markdown, WAV→FLAC, PNG→DOCX, MP4→PDF
- Macro/VBA execution (`vbaProject` is flagged, never run)
- Zip path traversal and entry/size bombs
- Guest export without READ
- Treating a lossy export as the original object

## Phases 1–7 evidence

`prisma-core/tests/universalis_phases.rs` (8 tests) plus CLI `probe-format` / `convert-format`.

Cross-platform GUI and VOS Native readers were **not** executed here. Host CLI/core only. Windows/Linux/VOS remain **NOT_TESTED**.

## Not done

Full office layout, PDF text, codec transcodes, database queries, and third-party adapter marketplace installs. Those stay `Level::None` until a real parser and an external-app open test exist.
