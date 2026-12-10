use alloc::string::String;

use super::{guard_size, FormatId, MAX_ZIP_ENTRIES};
use crate::error::{Error, Result};

pub fn detect(name: &str, bytes: &[u8]) -> Result<FormatId> {
    guard_size(bytes)?;
    if looks_like_zip_bomb_name(name) {
        return Err(Error::BadLength);
    }
    if let Some(fmt) = sniff(bytes) {
        return Ok(fmt);
    }
    Ok(from_extension(name).unwrap_or(FormatId::Unknown))
}

fn looks_like_zip_bomb_name(name: &str) -> bool {
    name.contains('\0') || name.contains("..")
}

fn sniff(bytes: &[u8]) -> Option<FormatId> {
    if bytes.starts_with(b"%PDF") {
        return Some(FormatId::Pdf);
    }
    if bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
        return Some(FormatId::Png);
    }
    if bytes.starts_with(b"\xff\xd8\xff") {
        return Some(FormatId::Jpeg);
    }
    if bytes.starts_with(b"GIF87a") || bytes.starts_with(b"GIF89a") {
        return Some(FormatId::Gif);
    }
    if bytes.starts_with(b"RIFF") && bytes.len() > 12 && &bytes[8..12] == b"WAVE" {
        return Some(FormatId::Wav);
    }
    if bytes.starts_with(b"fLaC") {
        return Some(FormatId::Flac);
    }
    if bytes.starts_with(b"ID3") {
        return Some(FormatId::Mp3);
    }
    if bytes.starts_with(b"SQLite format 3\0") {
        return Some(FormatId::Sqlite);
    }
    if bytes.starts_with(b"\x1f\x8b") {
        return Some(FormatId::Gzip);
    }
    if bytes.starts_with(b"Rar!\x1a\x07") {
        return Some(FormatId::Rar);
    }
    if bytes.starts_with(b"7z\xbc\xaf\x27\x1c") {
        return Some(FormatId::SevenZ);
    }
    if bytes.starts_with(b"PK\x03\x04") {
        return Some(classify_zip(bytes).unwrap_or(FormatId::Zip));
    }
    if bytes.starts_with(b"{\r") || bytes.starts_with(b"{\n") || bytes.starts_with(b"{") {
        return Some(FormatId::Json);
    }
    if bytes.starts_with(b"<?xml") || bytes.starts_with(b"<svg") {
        return Some(if bytes.windows(4).any(|w| w == b"<svg") {
            FormatId::Svg
        } else {
            FormatId::Xml
        });
    }
    None
}

fn classify_zip(bytes: &[u8]) -> Option<FormatId> {
    let cursor = std::io::Cursor::new(bytes);
    let mut archive = zip::ZipArchive::new(cursor).ok()?;
    if archive.len() > MAX_ZIP_ENTRIES {
        return Some(FormatId::Zip);
    }
    let mut docx = false;
    let mut xlsx = false;
    let mut pptx = false;
    let mut odt = false;
    let mut epub = false;
    for i in 0..archive.len() {
        let mut file = archive.by_index(i).ok()?;
        let name = file.name().to_string();
        if name.contains("..") || name.starts_with('/') || name.contains('\\') {
            return None;
        }
        if name == "word/document.xml" {
            docx = true;
        }
        if name.starts_with("xl/worksheets/") {
            xlsx = true;
        }
        if name.starts_with("ppt/slides/") {
            pptx = true;
        }
        if name == "content.xml" {
            odt = true;
        }
        if name == "mimetype" {
            let mut buf = String::new();
            use std::io::Read;
            let _ = file.read_to_string(&mut buf);
            if buf.contains("epub") {
                epub = true;
            }
        }
    }
    if docx {
        Some(FormatId::Docx)
    } else if xlsx {
        Some(FormatId::Xlsx)
    } else if pptx {
        Some(FormatId::Pptx)
    } else if epub {
        Some(FormatId::Epub)
    } else if odt {
        Some(FormatId::Odt)
    } else {
        Some(FormatId::Zip)
    }
}

fn from_extension(name: &str) -> Option<FormatId> {
    let ext = name.rsplit('.').next()?.to_ascii_lowercase();
    Some(match ext.as_str() {
        "txt" => FormatId::Txt,
        "md" | "markdown" => FormatId::Markdown,
        "csv" => FormatId::Csv,
        "json" => FormatId::Json,
        "jsonl" => FormatId::Jsonl,
        "yaml" | "yml" => FormatId::Yaml,
        "toml" => FormatId::Toml,
        "xml" => FormatId::Xml,
        "eml" => FormatId::Eml,
        "wav" => FormatId::Wav,
        "rs" | "py" | "js" | "ts" | "c" | "h" | "go" => FormatId::Source,
        "sql" => FormatId::Sql,
        _ => return None,
    })
}
