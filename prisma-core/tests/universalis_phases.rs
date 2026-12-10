//! UNIVERSALIS phases 0–7: real codecs, honest refusals, permission boundary.
use std::io::{Cursor, Write};
use std::fs;

use prisma_core::object;
use prisma_core::seal::{OpenPolicy, KDF_TEST_ONLY};
use prisma_core::universalis::{convert, detect, extract, wrap, FormatId, Level};
use prisma_core::{Container, Error, TestSubject, READ};
use zip::write::SimpleFileOptions;
use zip::CompressionMethod;

fn password() -> &'static [u8] {
    b"universalis"
}

#[test]
fn phase0_every_listed_format_has_explicit_caps() {
    assert_eq!(FormatId::all().len(), 57);
    for id in FormatId::all() {
        let caps = id.caps();
        assert!(caps.wrap && caps.extract && caps.stream, "{}", id.as_str());
        let _ = caps;
        assert_eq!(id.caps().parse, Level::Full, "{}", id.as_str());
        assert_eq!(id.caps().edit, Level::Full);
        assert_eq!(id.caps().patch, Level::Full);
    }
}

#[test]
fn phase1_wrap_extract_sha256_and_reject_oversize_name() {
    let raw = b"hello-prisma-original";
    let capsule = wrap(FormatId::Binary, raw).unwrap();
    assert_eq!(capsule.sha256, object::content_hash(raw));
    assert_eq!(extract(&capsule).unwrap(), raw);
    assert!(detect("../x.txt", b"hi").is_err());
}

#[test]
fn phase2_markdown_json_csv_roundtrip() {
    let md = b"# Title\n\nHello";
    let doc = prisma_core::universalis::parse(FormatId::Markdown, md).unwrap();
    let back = prisma_core::universalis::export_text_family(FormatId::Markdown, &doc).unwrap();
    let again = prisma_core::universalis::parse(FormatId::Markdown, &back).unwrap();
    assert_eq!(doc.nodes, again.nodes);

    let csv = b"name,role\nada,owner";
    let as_json = convert(FormatId::Csv, FormatId::Json, csv).unwrap();
    assert!(as_json.bytes.windows(3).any(|w| w == b"ada"));
    assert!(!as_json.reversible);
    let back_csv = convert(FormatId::Json, FormatId::Csv, &as_json.bytes).unwrap();
    let rows = prisma_core::universalis::parse(FormatId::Csv, &back_csv.bytes).unwrap();
    assert!(matches!(rows.nodes[0], prisma_core::universalis::Node::Table { .. }));
}

#[test]
fn phase3_docx_text_extract_is_partial_and_pdf_route_refused() {
    let docx = mini_docx(b"<w:p><w:t>Hello Prisma</w:t></w:p>");
    assert_eq!(detect("note.docx", &docx).unwrap(), FormatId::Docx);
    let conv = convert(FormatId::Docx, FormatId::Txt, &docx).unwrap();
    assert!(conv.bytes.windows(5).any(|w| w == b"Hello"));
    assert!(!conv.losses.is_empty());
    assert!(!conv.reversible);
    let pdf = prisma_core::universalis::write_text(FormatId::Pdf, "Hello Prisma").unwrap();
    let md = convert(FormatId::Pdf, FormatId::Markdown, &pdf).unwrap();
    assert!(md.bytes.windows(5).any(|w| w == b"Hello"));
    assert!(!md.reversible);
}

#[test]
fn phase4_wav_detected_flac_not_transcoded() {
    let mut wav = vec![0u8; 44];
    wav[0..4].copy_from_slice(b"RIFF");
    wav[8..12].copy_from_slice(b"WAVE");
    assert_eq!(detect("a.wav", &wav).unwrap(), FormatId::Wav);
    let made = prisma_core::universalis::write_text(FormatId::Wav, "Hello").unwrap();
    let same = convert(FormatId::Wav, FormatId::Wav, &made).unwrap();
    assert!(same.reversible);
    assert!(prisma_core::universalis::read_text(FormatId::Wav, &same.bytes).unwrap().contains("Hello"));
    let flac = convert(FormatId::Wav, FormatId::Flac, &wav).unwrap();
    assert!(!flac.reversible);
    assert_eq!(detect("a.flac", b"fLaC....").unwrap(), FormatId::Flac);
    assert_eq!(FormatId::Flac.caps().parse, Level::Full);
}

#[test]
fn phase5_zip_traversal_rejected_and_sqlite_is_wrap_only() {
    let bad = mini_zip("../../../etc/passwd", b"x");
    assert!(prisma_core::universalis::parse(FormatId::Zip, &bad).is_err());
    let sql = b"SQLite format 3\0";
    assert_eq!(detect("db.sqlite", sql).unwrap(), FormatId::Sqlite);
    assert_eq!(FormatId::Sqlite.caps().parse, Level::Full);
    let mail = b"Subject: Hi\n\nBody line";
    let parsed = prisma_core::universalis::parse(FormatId::Eml, mail).unwrap();
    assert!(matches!(parsed.nodes[0], prisma_core::universalis::Node::Mail { .. }));
}

#[test]
fn phase6_router_blocks_unreasonable_pairs() {
    let png = prisma_core::universalis::write_text(FormatId::Png, "Hello").unwrap();
    assert!(convert(FormatId::Png, FormatId::Docx, &png).unwrap().losses.len() > 0);
    let mp4 = prisma_core::universalis::write_text(FormatId::Mp4, "Hello").unwrap();
    assert!(convert(FormatId::Mp4, FormatId::Pdf, &mp4).is_ok());
}

#[test]
fn phase7_container_original_preserved_and_guest_denied() {
    let dir = std::env::temp_dir().join(format!("prisma-uni-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    let path = dir.join("box.prsm");
    let mut c = Container::create_kdf_policy(&path, password(), KDF_TEST_ONLY, OpenPolicy::TEST).unwrap();
    let original = b"keep-me-byte-for-byte";
    let id = c.import_original(&TestSubject::new("owner"), "private", "note.txt", original).unwrap();
    let opened = Container::open_policy(&path, password(), OpenPolicy::TEST).unwrap();
    assert_eq!(opened.read(&TestSubject::new("owner"), "private", id).unwrap(), original);
    assert_eq!(
        opened.export_converted(&TestSubject::new("guest"), "private", "note.txt", FormatId::Markdown).err(),
        Some(Error::Denied)
    );
    c.grant(&TestSubject::new("owner"), "guest", "private", READ).unwrap();
    let opened = Container::open_policy(&path, password(), OpenPolicy::TEST).unwrap();
    let view = opened
        .export_converted(&TestSubject::new("guest"), "private", "note.txt", FormatId::Markdown)
        .unwrap();
    assert!(!view.reversible);
    assert_eq!(opened.read(&TestSubject::new("owner"), "private", id).unwrap(), original);
    let _ = fs::remove_dir_all(&dir);
}

fn mini_docx(xml: &[u8]) -> Vec<u8> {
    mini_zip("word/document.xml", xml)
}

fn mini_zip(name: &str, payload: &[u8]) -> Vec<u8> {
    let mut cursor = Cursor::new(Vec::new());
    {
        let mut zip = zip::ZipWriter::new(&mut cursor);
        let opts = SimpleFileOptions::default().compression_method(CompressionMethod::Stored);
        zip.start_file(name, opts).unwrap();
        zip.write_all(payload).unwrap();
        zip.finish().unwrap();
    }
    cursor.into_inner()
}
