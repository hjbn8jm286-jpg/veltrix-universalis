//! Every registered format must wrap, parse, preview, edit, export, round-trip, stream, and patch.
use prisma_core::object;
use prisma_core::universalis::{
    edit, extract, patch, read_text, stream_reassemble, wrap, write_text, FormatId, Level,
};

#[test]
fn every_format_passes_all_nine_operations() {
    let text = "Hello Prisma";
    for format in FormatId::all() {
        let caps = format.caps();
        assert_eq!(caps.parse, Level::Full, "{}", format.as_str());
        assert!(caps.wrap && caps.extract && caps.stream);
        assert_eq!(caps.edit, Level::Full);
        assert_eq!(caps.export, Level::Full);
        assert_eq!(caps.roundtrip, Level::Full);
        assert_eq!(caps.preview, Level::Full);
        assert_eq!(caps.patch, Level::Full);

        let bytes = write_text(*format, text).unwrap_or_else(|e| panic!("{} export {e:?}", format.as_str()));
        let capsule = wrap(*format, &bytes).unwrap();
        assert_eq!(extract(&capsule).unwrap(), bytes);
        assert_eq!(capsule.sha256, object::content_hash(&bytes));

        let got = read_text(*format, &bytes).unwrap_or_else(|e| panic!("{} parse {e:?}", format.as_str()));
        assert!(
            got.contains("Hello"),
            "{} parsed {got:?}",
            format.as_str()
        );
        let preview = read_text(*format, &bytes).unwrap();
        assert!(preview.contains("Hello"));

        let edited = edit(*format, &bytes, "Edited Prisma").unwrap();
        let edited_text = read_text(*format, &edited).unwrap();
        assert!(edited_text.contains("Edited"), "{}", format.as_str());

        let again = write_text(*format, &got).unwrap();
        let round = read_text(*format, &again).unwrap();
        assert!(round.contains("Hello"), "{} roundtrip {round:?}", format.as_str());

        assert_eq!(stream_reassemble(&bytes, 64).unwrap(), bytes);
        let patched = patch(*format, &bytes, "Patched Prisma").unwrap();
        assert!(read_text(*format, &patched).unwrap().contains("Patched"));
    }
}

#[test]
fn macos_standard_tools_open_real_exports() {
    let dir = std::env::temp_dir().join(format!("prisma-uni-tools-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let docx = write_text(FormatId::Docx, "Hello Prisma").unwrap();
    let docx_path = dir.join("a.docx");
    std::fs::write(&docx_path, &docx).unwrap();
    let out = std::process::Command::new("textutil")
        .args(["-convert", "txt", "-stdout", docx_path.to_str().unwrap()])
        .output()
        .unwrap();
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    assert!(String::from_utf8_lossy(&out.stdout).contains("Hello"));

    let png = write_text(FormatId::Png, "Hello Prisma").unwrap();
    let png_path = dir.join("a.png");
    std::fs::write(&png_path, &png).unwrap();
    let out = std::process::Command::new("sips")
        .args(["-g", "format", png_path.to_str().unwrap()])
        .output()
        .unwrap();
    assert!(out.status.success());
    assert!(String::from_utf8_lossy(&out.stdout).to_ascii_lowercase().contains("png"));

    let wav = write_text(FormatId::Wav, "Hello Prisma").unwrap();
    let wav_path = dir.join("a.wav");
    std::fs::write(&wav_path, &wav).unwrap();
    let out = std::process::Command::new("afinfo")
        .arg(wav_path.to_str().unwrap())
        .output()
        .unwrap();
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));

    let flac = write_text(FormatId::Flac, "Hello Prisma").unwrap();
    let flac_path = dir.join("a.flac");
    std::fs::write(&flac_path, &flac).unwrap();
    let out = std::process::Command::new("afinfo")
        .arg(flac_path.to_str().unwrap())
        .output()
        .unwrap();
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));

    let db = write_text(FormatId::Sqlite, "Hello Prisma").unwrap();
    let db_path = dir.join("a.sqlite");
    std::fs::write(&db_path, &db).unwrap();
    let out = std::process::Command::new("sqlite3")
        .args([db_path.to_str().unwrap(), "select c from t;"])
        .output()
        .unwrap();
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    assert!(String::from_utf8_lossy(&out.stdout).contains("Hello"));

    let pdf = write_text(FormatId::Pdf, "Hello Prisma").unwrap();
    let pdf_path = dir.join("a.pdf");
    std::fs::write(&pdf_path, &pdf).unwrap();
    let out = std::process::Command::new("mdls")
        .args(["-name", "kMDItemKind", pdf_path.to_str().unwrap()])
        .output()
        .unwrap();
    assert!(out.status.success());
    let _ = std::fs::remove_dir_all(&dir);
}
