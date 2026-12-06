//! RFC 4180 CSV for `ATTOUT` / `ATTIN` (block-attribute value files).
//!
//! The file ABI is shared by the read-only session export and the command-layer
//! import, so both directions live here as pure functions: no file I/O, no
//! drawing access, no IPC. The session feeds the host bytes in and out; the
//! application validates every row against the drawing.
//!
//! ## Contract
//!
//! ```text
//! block,entity,tag,value
//! TITLE,42,ROOM,A-101
//! TITLE,42,FLOOR,2
//! ```
//!
//! * the header is exact (the four field names, lower case, in this order);
//! * `entity` is the decimal [`cad_domain::EntityId`] of the `INSERT` — the
//!   stable in-drawing identity. Source handles are optional in the drawing and
//!   are deliberately **not** part of this format;
//! * one row per attribute value; `block` is the referenced block's registered
//!   name (so an import can refuse a row that targets the wrong block);
//! * `,` between fields and `\r\n` after every record, including the last;
//! * a field containing `,`, `"`, `\r` or `\n` is quoted with `"`, an inner `"`
//!   is doubled (RFC 4180). The text is written verbatim: no value formatting.
//!
//! ## Stable refusal codes
//!
//! Parsing answers `attin.empty`, `attin.header`, `attin.row` and
//! `attin.duplicate`. The remaining `attin.*` codes (`unknown_entity`,
//! `not_insert`, `block_mismatch`, `unknown_tag`) need the authoritative
//! drawing and are raised by the command layer before any row is written.
//!
//! A leading UTF-8 BOM is **not** stripped: the header would then not be exact,
//! so the file is refused as `attin.header` rather than silently repaired.

use std::path::Path;

/// The one accepted header line, as its four fields.
pub const ATTRIBUTE_CSV_HEADER: [&str; 4] = ["block", "entity", "tag", "value"];

/// One parsed attribute-value row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AttributeCsvRow {
    pub block: String,
    pub entity: u128,
    pub tag: String,
    pub value: String,
}

/// Why a CSV file is outside the attribute-value grammar.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AttributeCsvError {
    /// No data rows at all (only a header, or a rejected empty file).
    Empty,
    /// The first record is not exactly [`ATTRIBUTE_CSV_HEADER`].
    Header,
    /// One record is malformed (wrong field count, non-numeric entity, an
    /// unterminated quote). `record` is 1-based and counts the header.
    Row { record: usize, detail: String },
    /// The same `(entity, tag)` pair appears twice.
    Duplicate { entity: u128, tag: String },
}

impl AttributeCsvError {
    /// The stable `attin.<code>: <detail>` refusal for this error.
    pub fn reason(&self, path: &str) -> String {
        match self {
            Self::Empty => format!(
                "attin.empty: {path} contains no attribute-value rows (a header alone is not an \
                 import)"
            ),
            Self::Header => format!(
                "attin.header: {path} must start with the exact header `block,entity,tag,value`"
            ),
            Self::Row { record, detail } => {
                format!("attin.row: {path}: record {record}: {detail}")
            }
            Self::Duplicate { entity, tag } => format!(
                "attin.duplicate: {path}: entity {entity} tag `{tag}` appears more than once"
            ),
        }
    }
}

/// Parse `ATTOUT`/`ATTIN`'s path argument: the whole trimmed remainder.
///
/// The path may contain spaces (a desktop path often does) because there is no
/// second argument. The `.csv` extension is required: without it the reader
/// would have to guess a format, so an explicit refusal is the honest answer.
pub fn parse_attribute_file_argument(argument: &str) -> Option<String> {
    let path = argument.trim();
    if path.is_empty() || path.contains('\0') {
        return None;
    }
    let extension = Path::new(path).extension()?.to_str()?;
    extension
        .eq_ignore_ascii_case("csv")
        .then(|| path.to_string())
}

/// The named path refusal for an `ATTOUT`/`ATTIN` line outside its grammar.
pub fn attribute_file_path_reason(selector: &str, text: &str) -> String {
    let code = selector.to_ascii_lowercase();
    format!(
        "{code}.path: `{}` has no usable path; {selector} needs one path ending in `.csv`",
        text.trim()
    )
}

/// Serialize rows as RFC 4180 CSV (header included), CRLF after every record.
pub fn write_attribute_csv(rows: &[AttributeCsvRow]) -> String {
    let mut out = String::from("block,entity,tag,value\r\n");
    for row in rows {
        push_field(&mut out, &row.block);
        out.push(',');
        out.push_str(&row.entity.to_string());
        out.push(',');
        push_field(&mut out, &row.tag);
        out.push(',');
        push_field(&mut out, &row.value);
        out.push_str("\r\n");
    }
    out
}

/// Parse an attribute-value CSV file, validating the whole document before the
/// caller writes anything.
pub fn parse_attribute_csv(text: &str) -> Result<Vec<AttributeCsvRow>, AttributeCsvError> {
    let records = parse_records(text)?;
    if records.is_empty() {
        return Err(AttributeCsvError::Empty);
    }
    if records[0] != ATTRIBUTE_CSV_HEADER {
        return Err(AttributeCsvError::Header);
    }
    let mut rows = Vec::new();
    let mut seen: Vec<(u128, String)> = Vec::new();
    for (index, fields) in records.iter().enumerate().skip(1) {
        let record = index + 1;
        if fields.len() != 4 {
            return Err(AttributeCsvError::Row {
                record,
                detail: format!(
                    "expected 4 fields `block,entity,tag,value`, found {}",
                    fields.len()
                ),
            });
        }
        let entity = fields[1]
            .trim()
            .parse::<u128>()
            .map_err(|_| AttributeCsvError::Row {
                record,
                detail: format!("`{}` is not a decimal entity id", fields[1]),
            })?;
        if fields[0].trim().is_empty() {
            return Err(AttributeCsvError::Row {
                record,
                detail: "the block name is empty".to_string(),
            });
        }
        if fields[2].trim().is_empty() {
            return Err(AttributeCsvError::Row {
                record,
                detail: "the attribute tag is empty".to_string(),
            });
        }
        if seen.iter().any(|(seen_entity, seen_tag)| {
            *seen_entity == entity && seen_tag.eq_ignore_ascii_case(&fields[2])
        }) {
            return Err(AttributeCsvError::Duplicate {
                entity,
                tag: fields[2].clone(),
            });
        }
        seen.push((entity, fields[2].clone()));
        rows.push(AttributeCsvRow {
            block: fields[0].clone(),
            entity,
            tag: fields[2].clone(),
            value: fields[3].clone(),
        });
    }
    if rows.is_empty() {
        return Err(AttributeCsvError::Empty);
    }
    Ok(rows)
}

/// Append one RFC 4180 field, quoting only when the value needs it.
fn push_field(out: &mut String, value: &str) {
    if !value.contains([',', '"', '\r', '\n']) {
        out.push_str(value);
        return;
    }
    out.push('"');
    for character in value.chars() {
        if character == '"' {
            out.push('"');
        }
        out.push(character);
    }
    out.push('"');
}

/// Split the whole file into records of fields using the RFC 4180 rules.
fn parse_records(text: &str) -> Result<Vec<Vec<String>>, AttributeCsvError> {
    if text.is_empty() {
        return Ok(Vec::new());
    }
    let mut records: Vec<Vec<String>> = Vec::new();
    let mut record: Vec<String> = Vec::new();
    let mut field = String::new();
    let mut in_quotes = false;
    let mut started = false;
    let mut record_number = 1usize;
    let mut chars = text.chars().peekable();
    while let Some(character) = chars.next() {
        if in_quotes {
            if character == '"' {
                if chars.peek() == Some(&'"') {
                    chars.next();
                    field.push('"');
                } else {
                    in_quotes = false;
                }
            } else {
                field.push(character);
            }
            continue;
        }
        match character {
            '"' if !started => {
                in_quotes = true;
                started = true;
            }
            ',' => {
                record.push(std::mem::take(&mut field));
                started = false;
            }
            '\r' => {
                if chars.peek() == Some(&'\n') {
                    chars.next();
                }
                record.push(std::mem::take(&mut field));
                records.push(std::mem::take(&mut record));
                started = false;
                record_number += 1;
            }
            '\n' => {
                record.push(std::mem::take(&mut field));
                records.push(std::mem::take(&mut record));
                started = false;
                record_number += 1;
            }
            _ => {
                field.push(character);
                started = true;
            }
        }
    }
    if in_quotes {
        return Err(AttributeCsvError::Row {
            record: record_number,
            detail: "unterminated quoted field".to_string(),
        });
    }
    if started || !field.is_empty() || !record.is_empty() {
        record.push(field);
        records.push(record);
    }
    Ok(records)
}
