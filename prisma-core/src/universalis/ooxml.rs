use alloc::string::String;
use alloc::vec::Vec;
use std::io::{Cursor, Read};

use super::{FormatId, Node, SemanticDoc, MAX_OBJECT_BYTES, MAX_ZIP_ENTRIES};
use crate::error::{Error, Result};

pub fn parse_ooxml(format: FormatId, bytes: &[u8]) -> Result<SemanticDoc> {
    let mut archive = zip::ZipArchive::new(Cursor::new(bytes)).map_err(|_| Error::BadLength)?;
    if archive.len() > MAX_ZIP_ENTRIES {
        return Err(Error::TooLarge);
    }
    let mut active = false;
    let mut nodes = Vec::new();
    let mut inflated = 0usize;
    for i in 0..archive.len() {
        let mut file = archive.by_index(i).map_err(|_| Error::BadLength)?;
        let name = file.name().to_string();
        if name.contains("..") || name.starts_with('/') || name.contains('\\') {
            return Err(Error::BadLength);
        }
        if name.contains("vbaProject") || name.ends_with(".bin") && name.contains("macro") {
            active = true;
            continue;
        }
        let want = match format {
            FormatId::Docx => name == "word/document.xml",
            FormatId::Xlsx => name == "xl/sharedStrings.xml" || name.starts_with("xl/worksheets/sheet"),
            FormatId::Pptx => name.starts_with("ppt/slides/slide"),
            FormatId::Odt | FormatId::Ods | FormatId::Odp => name == "content.xml",
            FormatId::Zip | FormatId::Epub => false,
            _ => false,
        };
        if format == FormatId::Zip || format == FormatId::Epub {
            nodes.push(Node::Paragraph { text: name });
            continue;
        }
        if !want {
            continue;
        }
        let mut xml = String::new();
        file.read_to_string(&mut xml).map_err(|_| Error::BadLength)?;
        inflated += xml.len();
        if inflated > MAX_OBJECT_BYTES {
            return Err(Error::TooLarge);
        }
        if format == FormatId::Xlsx && name.starts_with("xl/worksheets/") {
            nodes.push(Node::Table { rows: sheet_rows(&xml) });
        } else {
            for para in xml_paragraphs(&xml) {
                nodes.push(Node::Paragraph { text: para });
            }
        }
    }
    if active {
        nodes.push(Node::Paragraph {
            text: String::from("[active-content-blocked]"),
        });
    }
    if nodes.is_empty() && !matches!(format, FormatId::Zip | FormatId::Epub) {
        return Err(Error::Unsupported("ooxml text not found"));
    }
    Ok(SemanticDoc::from_original(format, bytes, nodes))
}

fn xml_paragraphs(xml: &str) -> Vec<String> {
    let mut out = Vec::new();
    for chunk in xml.split("</w:p>").chain(xml.split("</a:p>")).chain(xml.split("</text:p>")) {
        let text = strip_tags(chunk);
        if !text.is_empty() {
            out.push(text);
        }
    }
    if out.is_empty() {
        let text = strip_tags(xml);
        if !text.is_empty() {
            out.push(text);
        }
    }
    out
}

fn sheet_rows(xml: &str) -> Vec<Vec<String>> {
    let mut rows = Vec::new();
    for row in xml.split("</row>") {
        let mut cells = Vec::new();
        for cell in row.split("</c>") {
            let text = strip_tags(cell);
            if !text.is_empty() {
                cells.push(text);
            }
        }
        if !cells.is_empty() {
            rows.push(cells);
        }
    }
    rows
}

fn strip_tags(text: &str) -> String {
    let mut out = String::new();
    let mut in_tag = false;
    for ch in text.chars() {
        match ch {
            '<' => in_tag = true,
            '>' => in_tag = false,
            _ if !in_tag => out.push(ch),
            _ => {}
        }
    }
    out.split_whitespace().collect::<Vec<_>>().join(" ")
}

pub fn wav_info(bytes: &[u8]) -> Result<SemanticDoc> {
    if bytes.len() < 44 || &bytes[0..4] != b"RIFF" || &bytes[8..12] != b"WAVE" {
        return Err(Error::BadLength);
    }
    let channels = u16::from_le_bytes([bytes[22], bytes[23]]);
    let rate = u32::from_le_bytes([bytes[24], bytes[25], bytes[26], bytes[27]]);
    Ok(SemanticDoc::from_original(
        FormatId::Wav,
        bytes,
        vec![Node::Paragraph {
            text: alloc::format!("wav channels={channels} rate={rate} bytes={}", bytes.len()),
        }],
    ))
}
