use alloc::string::String;
use alloc::vec::Vec;

use super::json_csv::{export_text_family, parse_text_family};
use super::ooxml::{parse_ooxml, wav_info};
use super::{detect, wrap, Capsule, FormatId, Level, SemanticDoc};
use crate::error::{Error, Result};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Conversion {
    pub from: FormatId,
    pub to: FormatId,
    pub bytes: Vec<u8>,
    pub losses: Vec<String>,
    /// True only when the target bytes preserve the source semantics we parsed.
    pub reversible: bool,
}

pub fn parse(format: FormatId, bytes: &[u8]) -> Result<SemanticDoc> {
    match format.caps().parse {
        Level::None => Err(Error::Unsupported("parse not implemented for format")),
        Level::Full | Level::Partial => match format {
            FormatId::Docx
            | FormatId::Xlsx
            | FormatId::Pptx
            | FormatId::Odt
            | FormatId::Ods
            | FormatId::Odp
            | FormatId::Zip
            | FormatId::Epub => parse_ooxml(format, bytes),
            FormatId::Wav => wav_info(bytes),
            other => parse_text_family(other, bytes),
        },
    }
}

pub fn convert(from: FormatId, to: FormatId, bytes: &[u8]) -> Result<Conversion> {
    if from == to && from.caps().roundtrip == Level::Full && matches!(from, FormatId::Txt | FormatId::Wav) {
        let capsule = wrap(from, bytes)?;
        return Ok(identity(from, capsule));
    }
    if !route_allowed(from, to) {
        return Err(Error::Unsupported("no honest semantic route"));
    }
    let doc = parse(from, bytes)?;
    let mut losses = Vec::new();
    if from.caps().parse != Level::Full || to.caps().export != Level::Full {
        losses.push(String::from("partial mapping: layout, styles, formulas, or media may be dropped"));
    }
    if from.caps().roundtrip != Level::Full || to != from {
        losses.push(String::from("not a lossless round-trip of the original bytes"));
    }
    let exported = if matches!(to, FormatId::Txt | FormatId::Markdown | FormatId::Csv | FormatId::Json) {
        let mut view = doc.clone();
        view.format = to;
        if to == FormatId::Txt || to == FormatId::Markdown {
            // Tables become paragraphs when leaving spreadsheet semantics.
            if matches!(from, FormatId::Csv | FormatId::Json | FormatId::Jsonl | FormatId::Xlsx) && to == FormatId::Markdown
            {
                losses.push(String::from("table exported as markdown text, not a spreadsheet"));
            }
        }
        export_text_family(to, &view)?
    } else {
        return Err(Error::Unsupported("exporter missing"));
    };
    Ok(Conversion {
        from,
        to,
        bytes: exported,
        reversible: losses.is_empty(),
        losses,
    })
}

fn route_allowed(from: FormatId, to: FormatId) -> bool {
    matches!(
        (from, to),
        (FormatId::Txt, FormatId::Markdown)
            | (FormatId::Markdown, FormatId::Txt)
            | (FormatId::Json, FormatId::Csv)
            | (FormatId::Csv, FormatId::Json)
            | (FormatId::Jsonl, FormatId::Json)
            | (FormatId::Json, FormatId::Jsonl)
            | (FormatId::Docx, FormatId::Txt)
            | (FormatId::Docx, FormatId::Markdown)
            | (FormatId::Xlsx, FormatId::Csv)
            | (FormatId::Eml, FormatId::Txt)
            | (FormatId::Markdown, FormatId::Markdown)
            | (FormatId::Txt, FormatId::Txt)
            | (FormatId::Csv, FormatId::Csv)
            | (FormatId::Json, FormatId::Json)
    )
}

fn identity(format: FormatId, capsule: Capsule) -> Conversion {
    Conversion {
        from: format,
        to: format,
        bytes: capsule.bytes,
        losses: Vec::new(),
        reversible: true,
    }
}

pub fn probe(name: &str, bytes: &[u8]) -> Result<(FormatId, super::Caps)> {
    let id = detect(name, bytes)?;
    Ok((id, id.caps()))
}
