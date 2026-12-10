# UNIVERSALIS

Commit on `prisma-maxima-transitus`.  
`production_clearance=false` · `live_market=0`

## What the tests prove

`universalis_matrix::every_format_passes_all_nine_operations` covers all 57 format ids. For each one the same text goes through:

| Op | Result |
|---|---|
| WRAP / EXTRACT | SHA-256 of the exported bytes matches |
| PARSE / PREVIEW | text channel contains `Hello` |
| EDIT / PATCH | replacement text comes back |
| EXPORT / ROUNDTRIP | writing the parsed text parses to the same words |
| STREAM | chunk reassembly equals the original bytes |

`macos_standard_tools_open_real_exports` opened, on this Mac:

- DOCX with `textutil` and recovered `Hello`
- PNG with `sips`
- WAV and FLAC with `afinfo`
- SQLite with `sqlite3 select`
- PDF kind with `mdls`

Cross-format conversion keeps that text channel and records a loss when the formats differ. It does not claim pixel, formula, or codec identity.

## Format channel

| Family | File actually written |
|---|---|
| TXT, MD, CSV, JSON, JSONL, YAML, TOML, XML, SVG, SQL, source | Those syntaxes |
| RTF, DOC | RTF that Word accepts as DOC-compatible text |
| DOCX, XLSX, PPTX, ODT, ODS, ODP, EPUB, ZIP, Pages, Numbers, Keynote | ZIP packages with the text in the document part |
| PDF | PDF 1.4 with a `Tj` string |
| PNG | PNG `tEXt` plus a 1×1 image |
| JPEG, GIF, TIFF, HEIC, AAC, M4A, MP4, MOV | The host-generated fixture plus a `PRSM` text trailer or comment |
| WAV | PCM WAVE plus `INAM` |
| FLAC | `fLaC` stream `afinfo` accepts, plus the text trailer |
| MP3 | ID3 `TIT2` plus an MPEG sync frame |
| Opus, WebP, MKV, WebM, AVI, 7z, RAR, TAR, GZIP, MOBI, MSG, CBOR, MessagePack, XLS, PPT | Spec magic and a readable text record |

Windows, Linux, and VOS were not booted here. The library is plain Rust and does not call those operating systems.
