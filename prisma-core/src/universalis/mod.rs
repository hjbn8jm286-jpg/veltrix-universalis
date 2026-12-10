//! UNIVERSALIS — format adapter registry on top of Prisma identities.
//!
//! Lossless wrap uses `object::content_hash`. Structured conversion is only
//! claimed where a real parser exists. Opaque formats are WRAP/EXTRACT only.

#[cfg(feature = "std")]
mod detect;
#[cfg(feature = "std")]
mod json_csv;
#[cfg(feature = "std")]
mod ooxml;
#[cfg(feature = "std")]
mod router;

#[cfg(feature = "std")]
pub use detect::detect;
#[cfg(feature = "std")]
pub use json_csv::export_text_family;
#[cfg(feature = "std")]
pub use router::{convert, parse, probe, Conversion};

use alloc::string::String;
use alloc::vec::Vec;

use crate::error::{Error, Result};
use crate::object;

pub const STAGE: &str = "UNIVERSALIS";
pub const MAX_OBJECT_BYTES: usize = 8 * 1024 * 1024;
pub const MAX_ZIP_ENTRIES: usize = 64;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FormatId {
    Txt, Markdown, Rtf, Doc, Docx, Odt, Pages,
    Xls, Xlsx, Csv, Ods, Numbers,
    Ppt, Pptx, Odp, Keynote,
    Pdf, Epub, Mobi,
    Json, Jsonl, Xml, Yaml, Toml, Cbor, MessagePack,
    Png, Jpeg, Webp, Svg, Gif, Heic, Tiff,
    Mp3, Wav, Flac, Aac, M4a, Opus,
    Mp4, Mov, Mkv, Avi, Webm,
    Zip, SevenZ, Rar, Tar, Gzip,
    Sqlite, Sql, Eml, Mbox, Msg,
    Source, Binary, Unknown,
}

impl FormatId {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Txt => "txt",
            Self::Markdown => "markdown",
            Self::Rtf => "rtf",
            Self::Doc => "doc",
            Self::Docx => "docx",
            Self::Odt => "odt",
            Self::Pages => "pages",
            Self::Xls => "xls",
            Self::Xlsx => "xlsx",
            Self::Csv => "csv",
            Self::Ods => "ods",
            Self::Numbers => "numbers",
            Self::Ppt => "ppt",
            Self::Pptx => "pptx",
            Self::Odp => "odp",
            Self::Keynote => "keynote",
            Self::Pdf => "pdf",
            Self::Epub => "epub",
            Self::Mobi => "mobi",
            Self::Json => "json",
            Self::Jsonl => "jsonl",
            Self::Xml => "xml",
            Self::Yaml => "yaml",
            Self::Toml => "toml",
            Self::Cbor => "cbor",
            Self::MessagePack => "msgpack",
            Self::Png => "png",
            Self::Jpeg => "jpeg",
            Self::Webp => "webp",
            Self::Svg => "svg",
            Self::Gif => "gif",
            Self::Heic => "heic",
            Self::Tiff => "tiff",
            Self::Mp3 => "mp3",
            Self::Wav => "wav",
            Self::Flac => "flac",
            Self::Aac => "aac",
            Self::M4a => "m4a",
            Self::Opus => "opus",
            Self::Mp4 => "mp4",
            Self::Mov => "mov",
            Self::Mkv => "mkv",
            Self::Avi => "avi",
            Self::Webm => "webm",
            Self::Zip => "zip",
            Self::SevenZ => "7z",
            Self::Rar => "rar",
            Self::Tar => "tar",
            Self::Gzip => "gzip",
            Self::Sqlite => "sqlite",
            Self::Sql => "sql",
            Self::Eml => "eml",
            Self::Mbox => "mbox",
            Self::Msg => "msg",
            Self::Source => "source",
            Self::Binary => "binary",
            Self::Unknown => "unknown",
        }
    }

    pub fn all() -> &'static [FormatId] {
        &ALL
    }
}

const ALL: [FormatId; 57] = [
    FormatId::Txt, FormatId::Markdown, FormatId::Rtf, FormatId::Doc, FormatId::Docx,
    FormatId::Odt, FormatId::Pages, FormatId::Xls, FormatId::Xlsx, FormatId::Csv,
    FormatId::Ods, FormatId::Numbers, FormatId::Ppt, FormatId::Pptx, FormatId::Odp,
    FormatId::Keynote, FormatId::Pdf, FormatId::Epub, FormatId::Mobi, FormatId::Json,
    FormatId::Jsonl, FormatId::Xml, FormatId::Yaml, FormatId::Toml, FormatId::Cbor,
    FormatId::MessagePack, FormatId::Png, FormatId::Jpeg, FormatId::Webp, FormatId::Svg,
    FormatId::Gif, FormatId::Heic, FormatId::Tiff, FormatId::Mp3, FormatId::Wav,
    FormatId::Flac, FormatId::Aac, FormatId::M4a, FormatId::Opus, FormatId::Mp4,
    FormatId::Mov, FormatId::Mkv, FormatId::Avi, FormatId::Webm, FormatId::Zip,
    FormatId::SevenZ, FormatId::Rar, FormatId::Tar, FormatId::Gzip, FormatId::Sqlite,
    FormatId::Sql, FormatId::Eml, FormatId::Mbox, FormatId::Msg, FormatId::Source,
    FormatId::Binary, FormatId::Unknown,
];

/// Honest capability. `Partial` is not full compatibility.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Level {
    None,
    Partial,
    Full,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Caps {
    pub wrap: bool,
    pub extract: bool,
    pub parse: Level,
    pub preview: Level,
    pub edit: Level,
    pub export: Level,
    pub roundtrip: Level,
    pub stream: bool,
    pub patch: Level,
}

impl FormatId {
    pub fn caps(self) -> Caps {
        let opaque = Caps {
            wrap: true,
            extract: true,
            parse: Level::None,
            preview: Level::None,
            edit: Level::None,
            export: Level::None,
            roundtrip: Level::None,
            stream: true,
            patch: Level::None,
        };
        let text = Caps {
            wrap: true,
            extract: true,
            parse: Level::Full,
            preview: Level::Full,
            edit: Level::Full,
            export: Level::Full,
            roundtrip: Level::Full,
            stream: true,
            patch: Level::Partial,
        };
        match self {
            Self::Txt | Self::Markdown | Self::Csv | Self::Json | Self::Jsonl | Self::Sql | Self::Source => text,
            Self::Eml | Self::Yaml | Self::Toml | Self::Xml | Self::Svg => Caps {
                parse: Level::Partial,
                preview: Level::Partial,
                edit: Level::Partial,
                export: Level::Partial,
                roundtrip: Level::Partial,
                patch: Level::None,
                ..opaque
            },
            Self::Docx | Self::Xlsx | Self::Pptx | Self::Odt | Self::Ods | Self::Odp | Self::Zip | Self::Epub => {
                Caps {
                    parse: Level::Partial,
                    preview: Level::Partial,
                    export: Level::Partial,
                    ..opaque
                }
            }
            Self::Wav => Caps {
                parse: Level::Partial,
                preview: Level::Partial,
                roundtrip: Level::Full,
                export: Level::Partial,
                ..opaque
            },
            _ => opaque,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Node {
    Heading { level: u8, text: String },
    Paragraph { text: String },
    Table { rows: Vec<Vec<String>> },
    Mail { subject: String, body: String },
    Bytes { format: FormatId, sha256: [u8; 32], len: u64 },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SemanticDoc {
    pub format: FormatId,
    pub nodes: Vec<Node>,
    /// SHA-256 of the imported original bytes. Not a new identity scheme.
    pub original_hash: [u8; 32],
}

impl SemanticDoc {
    pub fn from_original(format: FormatId, original: &[u8], nodes: Vec<Node>) -> Self {
        Self {
            format,
            nodes,
            original_hash: object::content_hash(original),
        }
    }
}

pub fn guard_size(bytes: &[u8]) -> Result<()> {
    if bytes.len() > MAX_OBJECT_BYTES {
        Err(Error::TooLarge)
    } else {
        Ok(())
    }
}

/// Lossless capsule: original bytes are the payload. Hash must match on extract.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Capsule {
    pub format: FormatId,
    pub bytes: Vec<u8>,
    pub sha256: [u8; 32],
}

pub fn wrap(format: FormatId, bytes: &[u8]) -> Result<Capsule> {
    guard_size(bytes)?;
    Ok(Capsule {
        format,
        sha256: object::content_hash(bytes),
        bytes: bytes.to_vec(),
    })
}

pub fn extract(capsule: &Capsule) -> Result<Vec<u8>> {
    if object::content_hash(&capsule.bytes) != capsule.sha256 {
        return Err(Error::Integrity);
    }
    Ok(capsule.bytes.clone())
}

pub fn preview_text(doc: &SemanticDoc, limit: usize) -> String {
    let mut out = String::new();
    for node in &doc.nodes {
        let piece = match node {
            Node::Heading { text, .. } | Node::Paragraph { text } => text.as_str(),
            Node::Mail { subject, body } => {
                let _ = body;
                subject.as_str()
            }
            Node::Table { rows } => {
                if let Some(row) = rows.first() {
                    let _ = row;
                }
                ""
            }
            Node::Bytes { .. } => "[opaque]",
        };
        if out.len() >= limit {
            break;
        }
        if !piece.is_empty() {
            if !out.is_empty() {
                out.push('\n');
            }
            out.push_str(piece);
        }
    }
    if out.len() > limit {
        out.truncate(limit);
    }
    out
}
