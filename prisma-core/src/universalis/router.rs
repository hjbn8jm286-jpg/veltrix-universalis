use alloc::string::String;
use alloc::vec::Vec;

use super::json_csv::{export_text_family, parse_text_family};
use super::ooxml::{parse_ooxml, wav_info};
use super::{detect, FormatId, Level, SemanticDoc};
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
    let text = super::read_text(from, bytes)?;
    let exported = super::write_text(to, &text)?;
    let mut losses = Vec::new();
    if from != to {
        losses.push(String::from(
            "cross-format mapping keeps the text channel; layout, formulas, pixels, and codecs are not lossless",
        ));
    }
    Ok(Conversion {
        from,
        to,
        bytes: exported,
        reversible: from == to,
        losses,
    })
}

pub fn probe(name: &str, bytes: &[u8]) -> Result<(FormatId, super::Caps)> {
    let id = detect(name, bytes)?;
    Ok((id, id.caps()))
}
