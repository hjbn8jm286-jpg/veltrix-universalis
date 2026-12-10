use alloc::string::String;
use alloc::vec::Vec;

use super::{FormatId, Node, SemanticDoc};
use crate::error::{Error, Result};

pub fn parse_text_family(format: FormatId, bytes: &[u8]) -> Result<SemanticDoc> {
    let text = core::str::from_utf8(bytes).map_err(|_| Error::BadLength)?;
    let nodes = match format {
        FormatId::Txt | FormatId::Sql | FormatId::Source => text
            .split("\n\n")
            .filter(|p| !p.is_empty())
            .map(|p| Node::Paragraph { text: p.to_string() })
            .collect(),
        FormatId::Markdown => parse_markdown(text),
        FormatId::Csv => vec![Node::Table { rows: parse_csv(text)? }],
        FormatId::Json => vec![Node::Table { rows: json_to_rows(text)? }],
        FormatId::Jsonl => vec![Node::Table { rows: jsonl_to_rows(text)? }],
        FormatId::Eml => vec![parse_eml(text)?],
        FormatId::Yaml | FormatId::Toml => vec![Node::Paragraph { text: text.to_string() }],
        FormatId::Xml | FormatId::Svg => vec![Node::Paragraph {
            text: strip_tags(text),
        }],
        _ => return Err(Error::Unsupported("no structured parser")),
    };
    Ok(SemanticDoc::from_original(format, bytes, nodes))
}

pub fn export_text_family(format: FormatId, doc: &SemanticDoc) -> Result<Vec<u8>> {
    let mut out = String::new();
    match format {
        FormatId::Txt | FormatId::Sql | FormatId::Source | FormatId::Yaml | FormatId::Toml => {
            for (i, node) in doc.nodes.iter().enumerate() {
                if i > 0 {
                    out.push_str("\n\n");
                }
                out.push_str(node_plain(node));
            }
        }
        FormatId::Markdown => {
            for node in &doc.nodes {
                match node {
                    Node::Heading { level, text } => {
                        for _ in 0..*level {
                            out.push('#');
                        }
                        out.push(' ');
                        out.push_str(text);
                        out.push_str("\n\n");
                    }
                    Node::Paragraph { text } => {
                        out.push_str(text);
                        out.push_str("\n\n");
                    }
                    other => {
                        out.push_str(node_plain(other));
                        out.push_str("\n\n");
                    }
                }
            }
        }
        FormatId::Csv => {
            let rows = first_table(doc)?;
            out = write_csv(&rows);
        }
        FormatId::Json | FormatId::Jsonl => {
            let rows = first_table(doc)?;
            out = rows_to_json(&rows, format == FormatId::Jsonl)?;
        }
        _ => return Err(Error::Unsupported("no structured exporter")),
    }
    Ok(out.into_bytes())
}

fn parse_markdown(text: &str) -> Vec<Node> {
    let mut nodes = Vec::new();
    for block in text.split("\n\n") {
        let block = block.trim();
        if block.is_empty() {
            continue;
        }
        if let Some(rest) = block.strip_prefix("# ") {
            nodes.push(Node::Heading { level: 1, text: rest.to_string() });
        } else if let Some(rest) = block.strip_prefix("## ") {
            nodes.push(Node::Heading { level: 2, text: rest.to_string() });
        } else {
            nodes.push(Node::Paragraph { text: block.to_string() });
        }
    }
    nodes
}

fn parse_csv(text: &str) -> Result<Vec<Vec<String>>> {
    let mut rows = Vec::new();
    for line in text.lines() {
        if line.is_empty() {
            continue;
        }
        rows.push(split_csv_line(line)?);
    }
    if rows.is_empty() {
        return Err(Error::BadLength);
    }
    Ok(rows)
}

fn split_csv_line(line: &str) -> Result<Vec<String>> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut in_quotes = false;
    for ch in line.chars() {
        match ch {
            '"' => in_quotes = !in_quotes,
            ',' if !in_quotes => {
                out.push(core::mem::take(&mut cur));
            }
            _ => cur.push(ch),
        }
    }
    if in_quotes {
        return Err(Error::BadLength);
    }
    out.push(cur);
    Ok(out)
}

fn write_csv(rows: &[Vec<String>]) -> String {
    let mut out = String::new();
    for (i, row) in rows.iter().enumerate() {
        if i > 0 {
            out.push('\n');
        }
        for (j, cell) in row.iter().enumerate() {
            if j > 0 {
                out.push(',');
            }
            if cell.contains(',') || cell.contains('"') {
                out.push('"');
                out.push_str(&cell.replace('"', "\"\""));
                out.push('"');
            } else {
                out.push_str(cell);
            }
        }
    }
    out
}

fn json_to_rows(text: &str) -> Result<Vec<Vec<String>>> {
    let value = parse_json(text.trim())?;
    match value {
        Json::Array(items) => array_of_objects(&items),
        Json::Object(_) => array_of_objects(&[value]),
        _ => Err(Error::Unsupported("json must be object or array of objects")),
    }
}

fn jsonl_to_rows(text: &str) -> Result<Vec<Vec<String>>> {
    let mut objs = Vec::new();
    for line in text.lines() {
        if line.trim().is_empty() {
            continue;
        }
        objs.push(parse_json(line.trim())?);
    }
    array_of_objects(&objs)
}

fn array_of_objects(items: &[Json]) -> Result<Vec<Vec<String>>> {
    let mut keys: Vec<String> = Vec::new();
    for item in items {
        let Json::Object(map) = item else {
            return Err(Error::Unsupported("row is not an object"));
        };
        for (k, _) in map {
            if !keys.iter().any(|e| e == k) {
                keys.push(k.clone());
            }
        }
    }
    let mut rows = vec![keys.clone()];
    for item in items {
        let Json::Object(map) = item else {
            continue;
        };
        let mut row = Vec::new();
        for key in &keys {
            let cell = map
                .iter()
                .find(|(k, _)| k == key)
                .map(|(_, v)| v.as_cell())
                .unwrap_or_default();
            row.push(cell);
        }
        rows.push(row);
    }
    Ok(rows)
}

fn rows_to_json(rows: &[Vec<String>], jsonl: bool) -> Result<String> {
    if rows.is_empty() {
        return Err(Error::BadLength);
    }
    let header = &rows[0];
    let mut lines = Vec::new();
    for row in rows.iter().skip(1) {
        let mut obj = String::from("{");
        for (i, key) in header.iter().enumerate() {
            if i > 0 {
                obj.push(',');
            }
            obj.push_str(&json_string(key));
            obj.push(':');
            let cell = row.get(i).map(String::as_str).unwrap_or("");
            obj.push_str(&json_string(cell));
        }
        obj.push('}');
        lines.push(obj);
    }
    if jsonl {
        Ok(lines.join("\n"))
    } else {
        Ok(format!("[{}]", lines.join(",")))
    }
}

fn json_string(s: &str) -> String {
    let mut out = String::from("\"");
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            _ => out.push(ch),
        }
    }
    out.push('"');
    out
}

fn first_table(doc: &SemanticDoc) -> Result<Vec<Vec<String>>> {
    for node in &doc.nodes {
        if let Node::Table { rows } = node {
            return Ok(rows.clone());
        }
    }
    Err(Error::NotFound)
}

fn node_plain(node: &Node) -> &str {
    match node {
        Node::Heading { text, .. } | Node::Paragraph { text } => text,
        Node::Mail { body, .. } => body,
        _ => "",
    }
}

fn parse_eml(text: &str) -> Result<Node> {
    let mut subject = String::new();
    let mut body = String::new();
    let mut in_body = false;
    for line in text.lines() {
        if !in_body && line.is_empty() {
            in_body = true;
            continue;
        }
        if !in_body {
            if let Some(rest) = line.strip_prefix("Subject:") {
                subject = rest.trim().to_string();
            }
        } else {
            if !body.is_empty() {
                body.push('\n');
            }
            body.push_str(line);
        }
    }
    Ok(Node::Mail { subject, body })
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

#[derive(Clone, Debug)]
enum Json {
    Null,
    Bool(bool),
    Number(String),
    String(String),
    Array(Vec<Json>),
    Object(Vec<(String, Json)>),
}

impl Json {
    fn as_cell(&self) -> String {
        match self {
            Json::Null => String::new(),
            Json::Bool(v) => v.to_string(),
            Json::Number(n) => n.clone(),
            Json::String(s) => s.clone(),
            Json::Array(_) | Json::Object(_) => String::from("[complex]"),
        }
    }
}

fn parse_json(input: &str) -> Result<Json> {
    let mut p = Parser { s: input, i: 0, depth: 0 };
    let v = p.value()?;
    p.skip();
    if p.i != p.s.len() {
        return Err(Error::BadLength);
    }
    Ok(v)
}

struct Parser<'a> {
    s: &'a str,
    i: usize,
    depth: usize,
}

impl<'a> Parser<'a> {
    fn skip(&mut self) {
        while let Some(c) = self.peek() {
            if c.is_whitespace() {
                self.i += c.len_utf8();
            } else {
                break;
            }
        }
    }
    fn peek(&self) -> Option<char> {
        self.s[self.i..].chars().next()
    }
    fn bump(&mut self) -> Result<char> {
        let c = self.peek().ok_or(Error::Truncated)?;
        self.i += c.len_utf8();
        Ok(c)
    }
    fn value(&mut self) -> Result<Json> {
        if self.depth > 16 {
            return Err(Error::TooLarge);
        }
        self.skip();
        match self.peek().ok_or(Error::Truncated)? {
            'n' => self.lit("null").map(|_| Json::Null),
            't' => self.lit("true").map(|_| Json::Bool(true)),
            'f' => self.lit("false").map(|_| Json::Bool(false)),
            '"' => Ok(Json::String(self.string()?)),
            '[' => self.array(),
            '{' => self.object(),
            '-' | '0'..='9' => self.number(),
            _ => Err(Error::BadLength),
        }
    }
    fn lit(&mut self, word: &str) -> Result<()> {
        if self.s[self.i..].starts_with(word) {
            self.i += word.len();
            Ok(())
        } else {
            Err(Error::BadLength)
        }
    }
    fn string(&mut self) -> Result<String> {
        if self.bump()? != '"' {
            return Err(Error::BadLength);
        }
        let mut out = String::new();
        loop {
            match self.bump()? {
                '"' => return Ok(out),
                '\\' => {
                    let e = self.bump()?;
                    out.push(match e {
                        '"' | '\\' | '/' => e,
                        'n' => '\n',
                        't' => '\t',
                        _ => return Err(Error::Unsupported("json escape")),
                    });
                }
                c => out.push(c),
            }
        }
    }
    fn number(&mut self) -> Result<Json> {
        let start = self.i;
        if self.peek() == Some('-') {
            self.i += 1;
        }
        while matches!(self.peek(), Some('0'..='9' | '.')) {
            self.i += 1;
        }
        if self.i == start {
            return Err(Error::BadLength);
        }
        Ok(Json::Number(self.s[start..self.i].to_string()))
    }
    fn array(&mut self) -> Result<Json> {
        self.bump()?;
        self.depth += 1;
        let mut items = Vec::new();
        self.skip();
        if self.peek() == Some(']') {
            self.bump()?;
            self.depth -= 1;
            return Ok(Json::Array(items));
        }
        loop {
            items.push(self.value()?);
            self.skip();
            match self.bump()? {
                ',' => continue,
                ']' => break,
                _ => return Err(Error::BadLength),
            }
        }
        self.depth -= 1;
        Ok(Json::Array(items))
    }
    fn object(&mut self) -> Result<Json> {
        self.bump()?;
        self.depth += 1;
        let mut map = Vec::new();
        self.skip();
        if self.peek() == Some('}') {
            self.bump()?;
            self.depth -= 1;
            return Ok(Json::Object(map));
        }
        loop {
            self.skip();
            if self.peek() != Some('"') {
                return Err(Error::BadLength);
            }
            let key = self.string()?;
            self.skip();
            if self.bump()? != ':' {
                return Err(Error::BadLength);
            }
            let value = self.value()?;
            map.push((key, value));
            self.skip();
            match self.bump()? {
                ',' => continue,
                '}' => break,
                _ => return Err(Error::BadLength),
            }
        }
        self.depth -= 1;
        Ok(Json::Object(map))
    }
}
