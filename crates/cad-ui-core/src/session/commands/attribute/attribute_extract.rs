//! Classic attribute-extraction file formats for `ATTEXT` / `-EATTEXT` /
//! `EATTEXT` (ADR-0055 M3 follow-up).
//!
//! The session owns the typed line, the host file channel
//! (`read_named_file` for a template, `write_named_file` for the extraction
//! file) and the selection; this module is the pure half: the command grammar,
//! the template grammar and the CDF/SDF writers. Nothing here touches the
//! filesystem or the drawing.
//!
//! # Command grammar
//!
//! ```text
//! ATTEXT <path> [CDF|SDF|DXF] [TEMPLATE <path>]
//! ```
//!
//! * the output path is the first token (double-quote it when it contains
//!   whitespace); options follow in either order, each at most once;
//! * the format token is case-insensitive and defaults to `CDF`;
//! * `TEMPLATE <path>` names the CDF/SDF template file (`TEMPLATE` is
//!   case-insensitive, the path keeps its spelling);
//! * `DXF` is recognised and refused by name (`attext.dxf_unsupported`): this
//!   build writes no DXF extraction file;
//! * `SDF` without `TEMPLATE` is refused by name (`attext.template_required`).
//!
//! `-EATTEXT` and `EATTEXT` share the exact same grammar and `attext.*`
//! refusal codes. `-ATTEXT` keeps its separate named refusal.
//!
//! # Output formats
//!
//! **No-template CDF (bounded extension).** This build accepts CDF without a
//! template and writes exactly the `ATTOUT` value CSV: the header
//! `block,entity,tag,value`, one row per stored attribute value, RFC 4180
//! quoting and CRLF (the same [`write_attribute_csv`] bytes). AutoCAD requires
//! a template for CDF/SDF; the template-free form is a documented extension of
//! this build.
//!
//! **Template CDF.** One record per selected `INSERT`, fields in template
//! order, `, ` (comma + one space) between fields, CRLF after each record.
//! Character (`C`) fields are enclosed in single quotes (`'A1'`), numeric (`N`)
//! fields are unquoted and formatted with the template's decimal count
//! (`1.0`, `0.00`). Field width is not used for CDF padding or truncation.
//!
//! **Template SDF.** One record per selected `INSERT`, fields in template
//! order, each padded to exactly its template width with no separator or
//! delimiters, CRLF after each record: character fields are left-aligned
//! (trailing spaces), numeric fields are right-aligned (leading spaces). A
//! formatted value wider than its field is refused by name (`attext.width`),
//! never truncated.
//!
//! **Missing attributes.** A template field whose tag is not stored on an
//! `INSERT` is filled as the official template contract says: spaces for a
//! character field (`''` in CDF, width spaces in SDF) and zeros for a numeric
//! field (`0`, or `0.00` with the template's decimals; right-aligned in SDF).
//!
//! **Constant attributes** are not special-cased, exactly like `ATTOUT`: only
//! the attribute values stored on the `INSERT` are extracted.
//!
//! # Template grammar (official ATTEXT CDF/SDF form)
//!
//! Each non-empty line is `field_name <space> Twwwppp`:
//!
//! * `T` is `C` (character) or `N` (numeric), case-insensitive;
//! * `www` is a three-digit field width (`001`..`999`);
//! * `ppp` is a three-digit decimal count; a `C` field must use `000`, an `N`
//!   field with `ppp > 0` needs `width >= ppp + 2` (the digit(s), the decimal
//!   point and the decimals — `N006002` holds `249.95`);
//! * the same field name may appear only once (ASCII case-insensitive);
//! * at least one field line is required; blank lines are skipped.
//!
//! Only attribute-tag fields are supported. `BL:` block-property fields and
//! the `C:QUOTE` / `C:DELIM` delimiter-directive lines are outside this build's
//! template grammar and are refused by name (`attext.template`). The first
//! stored attribute of a repeated tag wins. A template starting with a UTF-8
//! byte-order mark is refused too: the BOM would otherwise become part of the
//! first field tag and silently never match.
//!
//! # Stable refusal codes
//!
//! * `attext.argument` — an unbalanced quote or a token sequence outside the
//!   command grammar (unknown token, repeated format or `TEMPLATE`, missing
//!   template path);
//! * `attext.path` — the output path is empty or contains a control character;
//! * `attext.template` — the template path is empty/has a control character,
//!   is not UTF-8, or the template text is outside the template grammar;
//! * `attext.template_required` — `SDF` without `TEMPLATE`;
//! * `attext.dxf_unsupported` — `DXF` was requested;
//! * `attext.template_read_failed: <path>: <reason>` — the host could not read
//!   the template;
//! * `attext.value` — a character value contains CR/LF/NUL, a CDF character
//!   value contains the single-quote delimiter, or an `N` field value is not a
//!   finite number;
//! * `attext.width` — an SDF field value does not fit its template width;
//! * `unsupported-runtime: attext` — the host has no filesystem (template read
//!   or file write);
//! * `attext.write_failed: <path>: <reason>` — the platform refused the write.
//!
//! Every refusal happens before the file is written, so a failed extraction
//! creates or overwrites nothing.

use super::super::arguments::split_quoted_tokens;
use super::attribute_csv::{write_attribute_csv, AttributeCsvRow};

/// The three extraction formats accepted at the command line.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AttributeExtractFormat {
    /// Comma-delimited records (the default).
    Cdf,
    /// Space-delimited fixed-width records (requires a template).
    Sdf,
    /// Drawing-interchange extraction (recognised, refused by name).
    Dxf,
}

impl AttributeExtractFormat {
    /// The upper-case format token reported in diagnostics.
    pub fn label(self) -> &'static str {
        match self {
            Self::Cdf => "CDF",
            Self::Sdf => "SDF",
            Self::Dxf => "DXF",
        }
    }
}

/// One parsed `ATTEXT <path> [CDF|SDF|DXF] [TEMPLATE <path>]` line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AttributeExtractRequest {
    /// The output file path, exactly as typed (quotes removed).
    pub path: String,
    /// The requested extraction format (never `Dxf`: that is refused).
    pub format: AttributeExtractFormat,
    /// The template file path when `TEMPLATE <path>` was present.
    pub template: Option<String>,
}

/// The kind of a template field: `C` (character) or `N` (numeric).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AttributeExtractFieldKind {
    Character,
    Numeric,
}

/// One template line `field_name Cwww000|Nwwwddd`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AttributeExtractField {
    /// The attribute tag this field reads (stored spelling).
    pub tag: String,
    /// Character or numeric.
    pub kind: AttributeExtractFieldKind,
    /// Field width in characters (`001`..`999`); used by SDF padding.
    pub width: usize,
    /// Decimal places (`000`..`999`); `C` fields are always `0`.
    pub decimals: usize,
}

/// A parsed CDF/SDF extraction template: at least one attribute-tag field.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AttributeExtractTemplate {
    /// Fields in template order; the output columns follow this order.
    pub fields: Vec<AttributeExtractField>,
}

/// One selected top-level `INSERT` and its stored attribute values in stored
/// order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AttributeExtractInsert {
    /// The referenced block's registered name.
    pub block: String,
    /// The decimal stable in-drawing entity id (`ATTOUT`'s `entity`).
    pub entity: u128,
    /// Stored `(tag, value)` pairs in stored order.
    pub attributes: Vec<(String, String)>,
}

/// The maximum number of template field lines accepted in one file.
pub const ATTRIBUTE_EXTRACT_MAX_FIELDS: usize = 256;

const EXTRACT_USAGE: &str = "ATTEXT needs `ATTEXT <path> [CDF|SDF|DXF] [TEMPLATE <path>]`";
const TEMPLATE_USAGE: &str = "a template line is `field_name Cwww000|Nwwwddd`";

/// Parse one typed extraction argument (the tail after the selector).
///
/// The selector is not part of the argument: `ATTEXT`, `-EATTEXT` and
/// `EATTEXT` all use this grammar and the same `attext.*` refusal codes.
pub fn parse_attribute_extraction_argument(
    argument: &str,
) -> Result<AttributeExtractRequest, String> {
    let trimmed = argument.trim();
    let Some(tokens) = split_quoted_tokens(trimmed) else {
        return Err(format!(
            "attext.argument: `{trimmed}` has an unbalanced quote; {EXTRACT_USAGE}"
        ));
    };
    let Some(first) = tokens.first() else {
        return Err(format!(
            "attext.path: `{trimmed}` has no usable destination path; {EXTRACT_USAGE}"
        ));
    };
    let path = validate_output_path(first, trimmed)?;
    let mut format: Option<AttributeExtractFormat> = None;
    let mut template: Option<String> = None;
    let mut index = 1usize;
    while index < tokens.len() {
        let token = &tokens[index];
        let upper = token.to_ascii_uppercase();
        match upper.as_str() {
            "CDF" | "SDF" | "DXF" => {
                if format.is_some() {
                    return Err(format!(
                        "attext.argument: `{trimmed}` names the extraction format more than once; \
                         {EXTRACT_USAGE}"
                    ));
                }
                format = Some(match upper.as_str() {
                    "CDF" => AttributeExtractFormat::Cdf,
                    "SDF" => AttributeExtractFormat::Sdf,
                    _ => AttributeExtractFormat::Dxf,
                });
                index += 1;
            }
            "TEMPLATE" => {
                if template.is_some() {
                    return Err(format!(
                        "attext.argument: `{trimmed}` names TEMPLATE more than once; \
                         {EXTRACT_USAGE}"
                    ));
                }
                index += 1;
                let Some(value) = tokens.get(index) else {
                    return Err(format!(
                        "attext.argument: `{trimmed}` ends with TEMPLATE and no template path; \
                         {EXTRACT_USAGE}"
                    ));
                };
                template = Some(validate_template_path(value, trimmed)?);
                index += 1;
            }
            _ => {
                return Err(format!(
                    "attext.argument: `{trimmed}` has the unknown token `{token}`; \
                     {EXTRACT_USAGE}"
                ));
            }
        }
    }
    let format = format.unwrap_or(AttributeExtractFormat::Cdf);
    if format == AttributeExtractFormat::Dxf {
        return Err(format!(
            "attext.dxf_unsupported: DXF extraction is not implemented in this build; \
             `{trimmed}` wrote nothing (use CDF or SDF)"
        ));
    }
    if format == AttributeExtractFormat::Sdf && template.is_none() {
        return Err(format!(
            "attext.template_required: SDF extraction needs a template file \
             (`TEMPLATE <path>`); `{trimmed}` wrote nothing (use CDF for the template-free \
             value CSV)"
        ));
    }
    Ok(AttributeExtractRequest {
        path,
        format,
        template,
    })
}

/// The output path must be non-empty and free of control characters.
fn validate_output_path(path: &str, trimmed: &str) -> Result<String, String> {
    if path.is_empty() || path.chars().any(char::is_control) {
        return Err(format!(
            "attext.path: `{trimmed}` has no usable destination path; the output path must be \
             non-empty and must not contain control characters"
        ));
    }
    Ok(path.to_string())
}

/// The template path must be non-empty and free of control characters.
fn validate_template_path(path: &str, trimmed: &str) -> Result<String, String> {
    if path.is_empty() || path.chars().any(char::is_control) {
        return Err(format!(
            "attext.template: `{trimmed}` has no usable template path; TEMPLATE needs a \
             non-empty path without control characters"
        ));
    }
    Ok(path.to_string())
}

/// Parse and validate a whole CDF/SDF template file.
///
/// `path` is used only in the refusal text so a bad line names its file.
pub fn parse_attribute_extract_template(
    text: &str,
    path: &str,
) -> Result<AttributeExtractTemplate, String> {
    if text.starts_with('\u{feff}') {
        return Err(format!(
            "attext.template: {path} starts with a UTF-8 byte-order mark; a template must be \
             plain UTF-8 without a BOM"
        ));
    }
    let mut fields: Vec<AttributeExtractField> = Vec::new();
    for (index, raw) in text.lines().enumerate() {
        let line_number = index + 1;
        let line = raw.trim();
        if line.is_empty() {
            continue;
        }
        let mut parts = line.split_whitespace();
        let Some(tag) = parts.next() else {
            continue;
        };
        let Some(format) = parts.next() else {
            return Err(format!(
                "attext.template: {path}: line {line_number}: expected \
                 `field_name Cwww000|Nwwwddd`, found only `{tag}`"
            ));
        };
        if parts.next().is_some() {
            return Err(format!(
                "attext.template: {path}: line {line_number}: expected exactly two tokens \
                 (`field_name Cwww000|Nwwwddd`), found extra text"
            ));
        }
        if tag.contains(':') {
            return Err(format!(
                "attext.template: {path}: line {line_number}: `{tag}` uses a prefixed field or \
                 delimiter directive (`BL:`, `C:`) which is not implemented; only attribute tags \
                 are supported"
            ));
        }
        if tag.chars().any(char::is_control) || tag.chars().count() > 255 {
            return Err(format!(
                "attext.template: {path}: line {line_number}: the field name must be at most \
                 255 characters and contain no control characters"
            ));
        }
        let (kind, width, decimals) = decode_extract_format(format, path, line_number)?;
        if fields
            .iter()
            .any(|field| field.tag.eq_ignore_ascii_case(tag))
        {
            return Err(format!(
                "attext.template: {path}: line {line_number}: field `{tag}` appears more than \
                 once"
            ));
        }
        fields.push(AttributeExtractField {
            tag: tag.to_string(),
            kind,
            width,
            decimals,
        });
        if fields.len() > ATTRIBUTE_EXTRACT_MAX_FIELDS {
            return Err(format!(
                "attext.template: {path}: line {line_number}: more than \
                 {ATTRIBUTE_EXTRACT_MAX_FIELDS} template fields are not supported"
            ));
        }
    }
    if fields.is_empty() {
        return Err(format!(
            "attext.template: {path} defines no fields; a CDF/SDF template needs at least one \
             attribute-tag field line"
        ));
    }
    Ok(AttributeExtractTemplate { fields })
}

/// Decode the `Twwwppp` code of one template line.
fn decode_extract_format(
    format: &str,
    path: &str,
    line_number: usize,
) -> Result<(AttributeExtractFieldKind, usize, usize), String> {
    let mut chars = format.chars();
    let kind_char = chars.next().unwrap_or('?');
    let rest: String = chars.collect();
    if rest.len() != 6 || !rest.chars().all(|character| character.is_ascii_digit()) {
        return Err(format!(
            "attext.template: {path}: line {line_number}: format `{format}` is outside \
             `Cwww000|Nwwwddd` ({TEMPLATE_USAGE})"
        ));
    }
    let kind = match kind_char.to_ascii_uppercase() {
        'C' => AttributeExtractFieldKind::Character,
        'N' => AttributeExtractFieldKind::Numeric,
        _ => {
            return Err(format!(
                "attext.template: {path}: line {line_number}: format `{format}` must start with \
                 C (character) or N (numeric)"
            ))
        }
    };
    let width: usize = rest[..3].parse().unwrap_or(0);
    let decimals: usize = rest[3..].parse().unwrap_or(0);
    if width == 0 {
        return Err(format!(
            "attext.template: {path}: line {line_number}: the field width in `{format}` must be \
             001..999"
        ));
    }
    if kind == AttributeExtractFieldKind::Character && decimals != 0 {
        return Err(format!(
            "attext.template: {path}: line {line_number}: a C field must use 000 decimals, \
             found `{format}`"
        ));
    }
    if kind == AttributeExtractFieldKind::Numeric && decimals > 0 && width < decimals + 2 {
        return Err(format!(
            "attext.template: {path}: line {line_number}: an N field with {decimals} decimals \
             needs a width of at least {} (digits, the decimal point and the decimals), found \
             `{format}`",
            decimals + 2
        ));
    }
    Ok((kind, width, decimals))
}

/// The template-free CDF extension: exactly the `ATTOUT` value CSV.
pub fn write_attribute_cdf_default(inserts: &[AttributeExtractInsert]) -> String {
    let mut rows: Vec<AttributeCsvRow> = Vec::new();
    for insert in inserts {
        for (tag, value) in &insert.attributes {
            rows.push(AttributeCsvRow {
                block: insert.block.clone(),
                entity: insert.entity,
                tag: tag.clone(),
                value: value.clone(),
            });
        }
    }
    write_attribute_csv(&rows)
}

/// Format the selected `INSERT`s with a parsed template as CDF or SDF.
///
/// Returns the complete file text or the first `attext.value` / `attext.width`
/// refusal; no partial text is ever written by the caller on `Err`.
pub fn write_attribute_extraction(
    format: AttributeExtractFormat,
    template: &AttributeExtractTemplate,
    inserts: &[AttributeExtractInsert],
) -> Result<String, String> {
    if format == AttributeExtractFormat::Dxf {
        return Err(
            "attext.dxf_unsupported: DXF extraction is not implemented in this build".to_string(),
        );
    }
    let cdf = format == AttributeExtractFormat::Cdf;
    let mut out = String::new();
    for insert in inserts {
        let mut fields: Vec<String> = Vec::with_capacity(template.fields.len());
        for field in &template.fields {
            let value = attribute_value_for(insert, &field.tag);
            let rendered = match field.kind {
                AttributeExtractFieldKind::Character => {
                    let raw = value.unwrap_or("");
                    if raw
                        .chars()
                        .any(|character| matches!(character, '\r' | '\n' | '\0'))
                    {
                        return Err(format!(
                            "attext.value: {} (entity {}): value of tag `{}` contains a line \
                             break or NUL, which an extraction record cannot represent",
                            insert.block, insert.entity, field.tag
                        ));
                    }
                    if cdf {
                        if raw.contains('\'') {
                            return Err(format!(
                                "attext.value: {} (entity {}): value of tag `{}` contains a \
                                 single quote, which delimits CDF character fields; use SDF or \
                                 remove the quote",
                                insert.block, insert.entity, field.tag
                            ));
                        }
                        format!("'{raw}'")
                    } else {
                        pad_extract_field(raw, field, insert, false)?
                    }
                }
                AttributeExtractFieldKind::Numeric => {
                    let number = match value {
                        Some(raw) => match raw.trim().parse::<f64>() {
                            Ok(number) if number.is_finite() => number,
                            _ => {
                                return Err(format!(
                                    "attext.value: {} (entity {}): tag `{}` value `{raw}` is not \
                                     a finite number for the numeric template field",
                                    insert.block, insert.entity, field.tag
                                ))
                            }
                        },
                        None => 0.0,
                    };
                    let formatted = format!("{:.*}", field.decimals, number);
                    if cdf {
                        formatted
                    } else {
                        pad_extract_field(&formatted, field, insert, true)?
                    }
                }
            };
            fields.push(rendered);
        }
        if cdf {
            out.push_str(&fields.join(", "));
        } else {
            for field in fields {
                out.push_str(&field);
            }
        }
        out.push_str("\r\n");
    }
    Ok(out)
}

/// The first stored value of `tag` on `insert` (ASCII case-insensitive tag).
fn attribute_value_for<'a>(insert: &'a AttributeExtractInsert, tag: &str) -> Option<&'a str> {
    insert
        .attributes
        .iter()
        .find(|(candidate, _)| candidate.eq_ignore_ascii_case(tag))
        .map(|(_, value)| value.as_str())
}

/// Pad one SDF field to its exact template width (character: left, numeric:
/// right) or refuse by name when the value does not fit.
fn pad_extract_field(
    value: &str,
    field: &AttributeExtractField,
    insert: &AttributeExtractInsert,
    numeric: bool,
) -> Result<String, String> {
    let length = value.chars().count();
    if length > field.width {
        return Err(format!(
            "attext.width: {} (entity {}): field `{}` needs {length} characters but the \
             template width is {}",
            insert.block, insert.entity, field.tag, field.width
        ));
    }
    let mut padded = String::with_capacity(field.width);
    if numeric {
        for _ in length..field.width {
            padded.push(' ');
        }
        padded.push_str(value);
    } else {
        padded.push_str(value);
        for _ in length..field.width {
            padded.push(' ');
        }
    }
    Ok(padded)
}
