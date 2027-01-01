//! Classic attribute-extraction file formats for `ATTEXT` / `-EATTEXT` /
//! `EATTEXT` (ADR-0055 M3 follow-up, extended with the DXF extract format and
//! the `BL:` block-property template fields in Round 62, and the `C:QUOTE` /
//! `C:DELIM` CDF delimiter directives in Round 63).
//!
//! The session owns the typed line, the host file channel
//! (`read_named_file` for a template, `write_named_file` for the extraction
//! file) and the selection; this module is the pure half: the command grammar,
//! the template grammar, the CDF/SDF writers and the DXF extraction writer.
//! Nothing here touches the filesystem or the drawing.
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
//! * `TEMPLATE <path>` names the template file (`TEMPLATE` is case-insensitive,
//!   the path keeps its spelling);
//! * `SDF` without `TEMPLATE` is refused by name (`attext.template_required`);
//! * `DXF` is a real output format (no template, or a template as the bounded
//!   extension described below).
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
//! order, CRLF after each record. By default `, ` (comma + one space) separates
//! fields and character (`C`) fields are enclosed in single quotes (`'A1'`);
//! a `C:DELIM <char>` directive replaces the separator with exactly that one
//! character (no extra space) and a `C:QUOTE <char>` directive replaces the
//! character-field quote character. Numeric (`N`) fields are never quoted and
//! are formatted with the template's decimal count (`1.0`, `0.00`). Field
//! width is not used for CDF padding or truncation.
//!
//! **Template SDF.** One record per selected `INSERT`, fields in template
//! order, each padded to exactly its template width with no separator or
//! delimiters, CRLF after each record: character fields are left-aligned
//! (trailing spaces), numeric fields are right-aligned (leading spaces). A
//! formatted value wider than its field is refused by name (`attext.width`),
//! never truncated.
//!
//! **DXF (bounded ASCII DXF extraction subset).** The official `ATTEXT` DXF
//! option "produces a subset of the AutoCAD Drawing Interchange File format
//! containing only block reference, attribute, and end-of-sequence objects"
//! (Autodesk command reference); its classic `.dxx` file is a bare entity
//! stream (`INSERT` / `ATTRIB` / `SEQEND` records ending in `EOF`). This build
//! writes those same record types inside a valid ASCII DXF file: an `AC1015`
//! `HEADER` section and an `ENTITIES` section holding, per selected `INSERT`,
//! one `INSERT` record (group 5 handle, layer, `66 = 1`, block name, insertion
//! point, scale factors, rotation), the `ATTRIB` records (`1` value, `2` tag,
//! `70 = 0`) and a `SEQEND`, then `ENDSEC` and `EOF`. CRLF line endings and a
//! three-character right-aligned group code, exactly like the DXF text
//! format.
//!
//! * No template: every stored attribute of the `INSERT` is emitted in stored
//!   order. A selection whose `INSERT`s store no attribute value at all is
//!   `attext.empty` (session rule, same as template-free CDF).
//! * With `TEMPLATE`: the attribute-tag fields select and order the `ATTRIB`
//!   records (template order); a tag absent from the `INSERT` is filled with
//!   the CDF/SDF fill rule (empty text for `C`, the template-formatted zero for
//!   `N`). `BL:` fields add no `ATTRIB`: the `INSERT` record already carries
//!   the block name, handle, layer and placement. Official AutoCAD needs no
//!   template for DXF; accepting one here is a bounded extension.
//! * Group 5 and `BL:HANDLE` are the INSERT's stored DXF source handle when
//!   the drawing carries one, otherwise the decimal stable entity id — a
//!   documented bounded mapping, not an AutoCAD handle registry. `ATTRIB` and
//!   `SEQEND` omit group 5 (their handles are not carried by the extraction
//!   model); attribute flags are always `70 = 0`; `ATTRIB` has no layer group
//!   (a reader defaults it to `0`).
//! * A DXF group value is one line, so any emitted text (block name, handle,
//!   layer, tag, value) containing CR, LF or NUL is `attext.value`. Unlike CDF
//!   there is no quote delimiter, so a single quote is ordinary text.
//! * No AutoCAD `.dxx` byte-compatibility claim: the `SECTION`/`ENTITIES`
//!   wrapper is added so a DXF reader can read the records back, and only the
//!   record types above are emitted (no block definitions, tables or objects).
//!
//! **Missing attributes.** A template field whose tag is not stored on an
//! `INSERT` is filled as the official template contract says: spaces for a
//! character field (`''` in CDF, width spaces in SDF) and zeros for a numeric
//! field (`0`, or `0.00` with the template's decimals; right-aligned in SDF).
//!
//! **Constant attributes** are not special-cased, exactly like `ATTOUT`: only
//! the attribute values stored on the `INSERT` are extracted.
//!
//! # Template grammar (official ATTEXT CDF/SDF form + bounded `BL:` fields)
//!
//! Each non-empty line is `field_name <space> Twwwppp`:
//!
//! * `T` is `C` (character) or `N` (numeric), case-insensitive;
//! * `www` is a three-digit field width (`001`..`999`);
//! * `ppp` is a three-digit decimal count; a `C` field must use `000`, an `N`
//!   field with `ppp > 0` needs `width >= ppp + 2` (the digit(s), the decimal
//!   point and the decimals — `N006002` holds `249.95`);
//! * the same field name may appear only once (ASCII case-insensitive);
//! * at least one field line is required; blank lines are skipped;
//! * at least one attribute-tag field is required (official rule): a template
//!   of `BL:` fields alone is refused.
//!
//! **Attribute tags.** Any other line names a stored attribute tag; the first
//! stored value of a repeated tag wins. Tags are matched ASCII
//! case-insensitively.
//!
//! **`BL:` block-property fields (bounded to the 15 official names).** The
//! official template field list is supported for a top-level `INSERT`:
//! `BL:NAME` (C, block name), `BL:LEVEL` (N, nesting level, always `1` for the
//! top-level INSERTs extracted here), `BL:X`/`BL:Y`/`BL:Z` (N, insertion point
//! from the placement transform), `BL:NUMBER` (N, block counter, always `1` —
//! this build extracts plain INSERTs, not MINSERT arrays), `BL:HANDLE` (C,
//! source handle or decimal entity id), `BL:LAYER` (C, INSERT layer name),
//! `BL:ORIENT` (N, rotation in degrees, the angle of the transformed local X
//! axis), `BL:XSCALE`/`BL:YSCALE`/`BL:ZSCALE` (N, lengths of the transformed
//! local axes), and `BL:XEXTRUDE`/`BL:YEXTRUDE`/`BL:ZEXTRUDE` (N, the unit
//! image of the transformed local Z axis; zeros if degenerate). The kind must
//! match the official field kind (`NAME`/`HANDLE`/`LAYER` are character fields,
//! the rest numeric), and `BL:` fields mix with attribute tags in template
//! order.
//!
//! **`C:QUOTE <char>` / `C:DELIM <char>` directives (CDF output only).** The
//! official template records that override the CDF defaults: `C:QUOTE` sets the
//! character-field quote character (default `'`) and `C:DELIM` sets the field
//! delimiter (default comma + one space, `, `). The directive name is ASCII
//! case-insensitive; it may appear before, between or after field lines (the
//! effect is global, not positional), takes exactly one non-blank, non-control
//! character (any single Unicode scalar, written verbatim), may appear at most
//! once and does not count as a field. The effective quote and delimiter
//! characters must differ (`C:DELIM '` with the default quote is refused). An
//! unknown `C:` directive, a missing/blank/control/multi-character argument, a
//! repeated directive, extra text after the character and any other prefixed
//! field are `attext.template`; see `attribute_extract_directive`.
//!
//! For CDF output a character value containing the effective quote character is
//! refused (`attext.value`, no escaping) and a numeric field whose formatted
//! text contains the effective delimiter is refused (`attext.value`, the
//! official rule that the field delimiter must not be a character that can
//! appear in a numeric field); a delimiter inside a quoted character value is
//! ordinary text. SDF has fixed-width fields with no separators and DXF writes
//! group pairs, so both formats validate and ignore the directives.
//!
//! A template starting with a UTF-8 byte-order mark is refused: the BOM would
//! otherwise become part of the first field tag and silently never match.
//!
//! # Stable refusal codes
//!
//! * `attext.argument` — an unbalanced quote or a token sequence outside the
//!   command grammar (unknown token, repeated format or `TEMPLATE`, missing
//!   template path);
//! * `attext.path` — the output path is empty or contains a control character;
//! * `attext.template` — the template path is empty/has a control character,
//!   is not UTF-8, or the template text is outside the template grammar
//!   (including an unknown or wrong-kind `BL:` field, an unknown `C:` directive,
//!   a malformed/repeated `C:QUOTE`/`C:DELIM` directive, a field delimiter
//!   equal to the quote character, and a template with no attribute-tag
//!   field);
//! * `attext.template_required` — `SDF` without `TEMPLATE`;
//! * `attext.template_read_failed: <path>: <reason>` — the host could not read
//!   the template;
//! * `attext.value` — a character value contains CR/LF/NUL, a CDF character
//!   value contains the effective character-field quote character (`'` unless
//!   `C:QUOTE` overrides it), a CDF numeric field's text contains the effective
//!   field delimiter (`C:DELIM`; the default comma cannot occur in a formatted
//!   number), or an `N` field value is not a finite number (a non-finite block
//!   property is the same code);
//! * `attext.width` — an SDF field value does not fit its template width;
//! * `unsupported-runtime: attext` — the host has no filesystem (template read
//!   or file write);
//! * `attext.write_failed: <path>: <reason>` — the platform refused the write.
//!
//! Every refusal happens before the file is written, so a failed extraction
//! creates or overwrites nothing.

use super::super::arguments::split_quoted_tokens;
use super::attribute_csv::{write_attribute_csv, AttributeCsvRow};
use super::attribute_extract_directive::{
    is_cdf_directive_prefix, parse_cdf_directive, DEFAULT_CDF_FIELD_DELIMITER,
    DEFAULT_CDF_FIELD_SEPARATOR, DEFAULT_CDF_QUOTE, DIRECTIVE_USAGE,
};
use cad_domain::Transform3;

/// The three extraction formats accepted at the command line.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AttributeExtractFormat {
    /// Comma-delimited records (the default).
    Cdf,
    /// Space-delimited fixed-width records (requires a template).
    Sdf,
    /// Bounded ASCII DXF extraction subset (no template, or a template that
    /// selects and orders the `ATTRIB` records).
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
    /// The requested extraction format.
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
///
/// `tag` is an attribute tag, or one of the bounded `BL:` block-property
/// fields in canonical upper-case spelling (`BL:NAME`, `BL:X`, ...).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AttributeExtractField {
    /// The attribute tag (stored spelling) or canonical `BL:` block field.
    pub tag: String,
    /// Character or numeric.
    pub kind: AttributeExtractFieldKind,
    /// Field width in characters (`001`..`999`); used by SDF padding.
    pub width: usize,
    /// Decimal places (`000`..`999`); `C` fields are always `0`.
    pub decimals: usize,
}

/// A parsed extraction template: at least one attribute-tag field.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AttributeExtractTemplate {
    /// Fields in template order; the output columns follow this order.
    pub fields: Vec<AttributeExtractField>,
    /// The CDF character-field quote character: the official default single
    /// quote unless a `C:QUOTE <char>` template directive overrides it.
    pub quote: char,
    /// The CDF field delimiter override (`C:DELIM <char>`). `None` keeps the
    /// default separator, a comma followed by one space (`, `); when set,
    /// exactly that one character (no extra space) separates CDF fields.
    pub delim: Option<char>,
}

/// One selected top-level `INSERT`: its stored attribute values in stored
/// order plus the bounded block-reference properties the `BL:` template fields
/// and the DXF `INSERT` record read.
#[derive(Debug, Clone, PartialEq)]
pub struct AttributeExtractInsert {
    /// The referenced block's registered name.
    pub block: String,
    /// The decimal stable in-drawing entity id (`ATTOUT`'s `entity`).
    pub entity: u128,
    /// The effective block handle token: the stored DXF source handle when the
    /// drawing carries one, otherwise the decimal stable entity id. It is the
    /// DXF group 5 value and the `BL:HANDLE` value (a bounded mapping, not an
    /// AutoCAD handle registry).
    pub handle: String,
    /// The INSERT layer name (`"0"` when the layer id has no table row).
    pub layer: String,
    /// Block nesting level: `1` for the top-level INSERTs this command
    /// extracts.
    pub level: u32,
    /// Insertion point (the placement transform's translation).
    pub insertion: [f64; 3],
    /// Rotation angle in degrees (the angle of the transformed local X axis;
    /// `0.0` when that axis is degenerate).
    pub rotation: f64,
    /// X/Y/Z scale factors (lengths of the transformed local axes).
    pub scale: [f64; 3],
    /// Extrusion direction (the unit image of the transformed local Z axis;
    /// all zeros when that axis is degenerate).
    pub extrusion: [f64; 3],
    /// Stored `(tag, value)` pairs in stored order.
    pub attributes: Vec<(String, String)>,
}

/// The bounded block-reference properties of one selected `INSERT`, derived
/// from its placement transform.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AttributeExtractBlockProperties {
    /// Insertion point (the transform's translation).
    pub insertion: [f64; 3],
    /// Rotation angle in degrees (the angle of the transformed local X axis;
    /// `0.0` when that axis is degenerate).
    pub rotation: f64,
    /// X/Y/Z scale factors (lengths of the transformed local axes).
    pub scale: [f64; 3],
    /// Extrusion direction (the unit image of the local Z axis; all zeros
    /// when that axis is degenerate).
    pub extrusion: [f64; 3],
}

/// Derive the bounded block properties from an `INSERT` placement transform.
///
/// The transform maps block-local points to world points (`apply_point`). The
/// insertion point is its translation column, the scale factors are the
/// lengths of the images of the three local axes, the rotation is the angle of
/// the image of the local X axis in degrees, and the extrusion direction is the
/// unit image of the local Z axis (all zeros when that axis is degenerate).
/// Non-finite components are carried through; the writers refuse them by name
/// (`attext.value`).
pub fn attribute_extract_block_properties(
    transform: &Transform3,
) -> AttributeExtractBlockProperties {
    let m = &transform.matrix;
    let x_axis = [m[0][0], m[1][0], m[2][0]];
    let y_axis = [m[0][1], m[1][1], m[2][1]];
    let z_axis = [m[0][2], m[1][2], m[2][2]];
    let scale = [
        axis_length(x_axis),
        axis_length(y_axis),
        axis_length(z_axis),
    ];
    let rotation = if scale[0] > 0.0 {
        x_axis[1].atan2(x_axis[0]).to_degrees()
    } else {
        0.0
    };
    let extrusion = if scale[2] > 0.0 {
        [
            z_axis[0] / scale[2],
            z_axis[1] / scale[2],
            z_axis[2] / scale[2],
        ]
    } else {
        [0.0, 0.0, 0.0]
    };
    AttributeExtractBlockProperties {
        insertion: [m[0][3], m[1][3], m[2][3]],
        rotation,
        scale,
        extrusion,
    }
}

/// Euclidean length of one three-component axis image.
fn axis_length(axis: [f64; 3]) -> f64 {
    (axis[0] * axis[0] + axis[1] * axis[1] + axis[2] * axis[2]).sqrt()
}

/// The maximum number of template field lines accepted in one file. Directive
/// lines (`C:QUOTE`/`C:DELIM`) do not count toward this limit.
pub const ATTRIBUTE_EXTRACT_MAX_FIELDS: usize = 256;

const EXTRACT_USAGE: &str = "ATTEXT needs `ATTEXT <path> [CDF|SDF|DXF] [TEMPLATE <path>]`";
const TEMPLATE_USAGE: &str = "a template line is `field_name Cwww000|Nwwwddd`";
const BLOCK_FIELD_USAGE: &str = "supported block fields are BL:NAME, BL:LEVEL, BL:X, BL:Y, \
    BL:Z, BL:NUMBER, BL:HANDLE, BL:LAYER, BL:ORIENT, BL:XSCALE, BL:YSCALE, BL:ZSCALE, \
    BL:XEXTRUDE, BL:YEXTRUDE, BL:ZEXTRUDE";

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

/// Parse and validate a whole extraction template file.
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
    let mut quote: Option<char> = None;
    let mut delim: Option<char> = None;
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
        if is_cdf_directive_prefix(tag) {
            parse_cdf_directive(&mut parts, tag, path, line_number, &mut quote, &mut delim)?;
            continue;
        }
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
        if tag.chars().any(char::is_control) || tag.chars().count() > 255 {
            return Err(format!(
                "attext.template: {path}: line {line_number}: the field name must be at most \
                 255 characters and contain no control characters"
            ));
        }
        let (kind, width, decimals) = decode_extract_format(format, path, line_number)?;
        let mut canonical = tag.to_string();
        if is_block_extract_field(tag) {
            let name = tag.get(3..).unwrap_or("");
            let Some((canonical_name, expected_kind)) = block_extract_field(name) else {
                return Err(format!(
                    "attext.template: {path}: line {line_number}: unknown block field `{tag}`; \
                     {BLOCK_FIELD_USAGE}"
                ));
            };
            if kind != expected_kind {
                let expected = match expected_kind {
                    AttributeExtractFieldKind::Character => "C",
                    AttributeExtractFieldKind::Numeric => "N",
                };
                return Err(format!(
                    "attext.template: {path}: line {line_number}: block field \
                     `{canonical_name}` uses the official `{expected}` format; found `{format}`"
                ));
            }
            canonical = canonical_name.to_string();
        } else if tag.contains(':') {
            return Err(format!(
                "attext.template: {path}: line {line_number}: `{tag}` is a prefixed field; this \
                 build supports attribute tags, the bounded block fields ({BLOCK_FIELD_USAGE}) \
                 and the CDF directives ({DIRECTIVE_USAGE})"
            ));
        }
        if fields
            .iter()
            .any(|field| field.tag.eq_ignore_ascii_case(&canonical))
        {
            return Err(format!(
                "attext.template: {path}: line {line_number}: field `{canonical}` appears more \
                 than once"
            ));
        }
        fields.push(AttributeExtractField {
            tag: canonical,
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
            "attext.template: {path} defines no fields; a template needs at least one \
             attribute-tag field line"
        ));
    }
    if !fields
        .iter()
        .any(|field| !is_block_extract_field(&field.tag))
    {
        return Err(format!(
            "attext.template: {path} has no attribute-tag field; a template needs at least one \
             attribute tag field (`BL:` block fields alone are not enough)"
        ));
    }
    let quote = quote.unwrap_or(DEFAULT_CDF_QUOTE);
    if delim == Some(quote) {
        return Err(format!(
            "attext.template: {path}: the CDF field delimiter `{quote}` (`C:DELIM`) must differ \
             from the character-field quote character `{quote}` (`C:QUOTE`, default \
             `{DEFAULT_CDF_QUOTE}`)"
        ));
    }
    Ok(AttributeExtractTemplate {
        fields,
        quote,
        delim,
    })
}

/// Whether `tag` names a `BL:` block-property field (ASCII case-insensitive
/// prefix check).
pub(super) fn is_block_extract_field(tag: &str) -> bool {
    tag.get(..3)
        .is_some_and(|prefix| prefix.eq_ignore_ascii_case("BL:"))
}

/// The bounded `BL:` field table: canonical name and official field kind.
///
/// A name outside the 15 official block fields is refused by the parser
/// (`attext.template`); the writer refuses one built outside the parser.
fn block_extract_field(name: &str) -> Option<(&'static str, AttributeExtractFieldKind)> {
    use AttributeExtractFieldKind::{Character, Numeric};
    let upper = name.to_ascii_uppercase();
    let (canonical, kind) = match upper.as_str() {
        "NAME" => ("BL:NAME", Character),
        "LEVEL" => ("BL:LEVEL", Numeric),
        "X" => ("BL:X", Numeric),
        "Y" => ("BL:Y", Numeric),
        "Z" => ("BL:Z", Numeric),
        "NUMBER" => ("BL:NUMBER", Numeric),
        "HANDLE" => ("BL:HANDLE", Character),
        "LAYER" => ("BL:LAYER", Character),
        "ORIENT" => ("BL:ORIENT", Numeric),
        "XSCALE" => ("BL:XSCALE", Numeric),
        "YSCALE" => ("BL:YSCALE", Numeric),
        "ZSCALE" => ("BL:ZSCALE", Numeric),
        "XEXTRUDE" => ("BL:XEXTRUDE", Numeric),
        "YEXTRUDE" => ("BL:YEXTRUDE", Numeric),
        "ZEXTRUDE" => ("BL:ZEXTRUDE", Numeric),
        _ => return None,
    };
    Some((canonical, kind))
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

/// Format the selected `INSERT`s with a parsed template as CDF, SDF or DXF.
///
/// CDF/SDF emit one record per `INSERT` with every template field in template
/// order (`BL:` block fields and attribute tags mixed). DXF emits the bounded
/// ASCII DXF extraction subset: one `INSERT` record per selected `INSERT`, one
/// `ATTRIB` per attribute-tag template field in template order (missing tags
/// filled per the CDF/SDF fill rule) and a `SEQEND`.
///
/// Returns the complete file text or the first `attext.value` /
/// `attext.width` / `attext.template` refusal; no partial text is ever written
/// by the caller on `Err`.
pub fn write_attribute_extraction(
    format: AttributeExtractFormat,
    template: &AttributeExtractTemplate,
    inserts: &[AttributeExtractInsert],
) -> Result<String, String> {
    if format == AttributeExtractFormat::Dxf {
        return super::attribute_extract_dxf::write_dxf_extraction(Some(template), inserts);
    }
    write_delimited_extraction(format, template, inserts)
}

/// The template-free DXF extraction: every stored attribute of every selected
/// `INSERT` in stored order, in the bounded ASCII DXF extraction subset.
///
/// Refuses by name (`attext.value`) a non-finite block property and any emitted
/// text containing CR, LF or NUL; a single quote is ordinary DXF text.
pub fn write_attribute_dxf_default(inserts: &[AttributeExtractInsert]) -> Result<String, String> {
    super::attribute_extract_dxf::write_dxf_extraction(None, inserts)
}

/// What one template field resolves to for one `INSERT`.
pub(super) enum ExtractFieldValue {
    /// A character value; `None` is a missing attribute tag (the fill rule
    /// applies: spaces in CDF/SDF, empty text in DXF). A `BL:` character field
    /// is always `Some`.
    Text(Option<String>),
    /// A numeric block property (`BL:` numeric fields are always defined).
    Number(f64),
}

/// Render every template field of every `INSERT` as CDF or SDF text.
fn write_delimited_extraction(
    format: AttributeExtractFormat,
    template: &AttributeExtractTemplate,
    inserts: &[AttributeExtractInsert],
) -> Result<String, String> {
    let cdf = format == AttributeExtractFormat::Cdf;
    let quote = template.quote;
    let separator = match template.delim {
        Some(delimiter) => delimiter.to_string(),
        None => DEFAULT_CDF_FIELD_SEPARATOR.to_string(),
    };
    let mut out = String::new();
    for insert in inserts {
        let mut rendered_fields: Vec<String> = Vec::with_capacity(template.fields.len());
        for field in &template.fields {
            let value = extract_field_value(insert, field)?;
            let rendered = match (field.kind, value) {
                (AttributeExtractFieldKind::Character, ExtractFieldValue::Text(raw)) => {
                    let raw = raw.as_deref().unwrap_or("");
                    if raw
                        .chars()
                        .any(|character| matches!(character, '\r' | '\n' | '\0'))
                    {
                        return Err(format!(
                            "attext.value: {} (entity {}): value of `{}` contains a line \
                             break or NUL, which an extraction record cannot represent",
                            insert.block, insert.entity, field.tag
                        ));
                    }
                    if cdf {
                        if raw.contains(quote) {
                            return Err(format!(
                                "attext.value: {} (entity {}): value of `{}` contains the CDF \
                                 character-field quote character `{quote}`, which delimits CDF \
                                 character fields; use SDF or remove the quote",
                                insert.block, insert.entity, field.tag
                            ));
                        }
                        format!("{quote}{raw}{quote}")
                    } else {
                        pad_extract_field(raw, field, insert, false)?
                    }
                }
                (AttributeExtractFieldKind::Numeric, ExtractFieldValue::Text(raw)) => {
                    let number = match raw {
                        Some(text) => match text.trim().parse::<f64>() {
                            Ok(number) if number.is_finite() => number,
                            _ => {
                                return Err(format!(
                                    "attext.value: {} (entity {}): tag `{}` value `{text}` is \
                                     not a finite number for the numeric template field",
                                    insert.block, insert.entity, field.tag
                                ))
                            }
                        },
                        None => 0.0,
                    };
                    render_numeric_field(format, template, number, field, insert)?
                }
                (AttributeExtractFieldKind::Numeric, ExtractFieldValue::Number(number)) => {
                    render_numeric_field(format, template, number, field, insert)?
                }
                (AttributeExtractFieldKind::Character, ExtractFieldValue::Number(_)) => {
                    return Err(format!(
                        "attext.template: field `{}` is a numeric block property but the \
                         template field is C",
                        field.tag
                    ))
                }
            };
            rendered_fields.push(rendered);
        }
        if cdf {
            out.push_str(&rendered_fields.join(separator.as_str()));
        } else {
            for field in rendered_fields {
                out.push_str(&field);
            }
        }
        out.push_str("\r\n");
    }
    Ok(out)
}

/// Render one numeric value with the template's decimals, padded for SDF.
///
/// A CDF numeric field is never quoted, so a formatted number containing the
/// effective field delimiter (`C:DELIM`; the default comma never occurs in a
/// formatted number) is refused by name (`attext.value`): the official
/// contract requires the field delimiter not to be a character that can appear
/// in a numeric field.
fn render_numeric_field(
    format: AttributeExtractFormat,
    template: &AttributeExtractTemplate,
    number: f64,
    field: &AttributeExtractField,
    insert: &AttributeExtractInsert,
) -> Result<String, String> {
    let formatted = format!("{:.*}", field.decimals, number);
    if format != AttributeExtractFormat::Cdf {
        return pad_extract_field(&formatted, field, insert, true);
    }
    let delimiter = template.delim.unwrap_or(DEFAULT_CDF_FIELD_DELIMITER);
    if formatted.contains(delimiter) {
        return Err(format!(
            "attext.value: {} (entity {}): numeric field `{}` renders `{formatted}`, which \
             contains the CDF field delimiter `{delimiter}`; the field delimiter must not be a \
             character that can appear in a numeric field",
            insert.block, insert.entity, field.tag
        ));
    }
    Ok(formatted)
}

/// Resolve one template field for one `INSERT`: a `BL:` block property or the
/// first stored value of an attribute tag (ASCII case-insensitive).
pub(super) fn extract_field_value(
    insert: &AttributeExtractInsert,
    field: &AttributeExtractField,
) -> Result<ExtractFieldValue, String> {
    if is_block_extract_field(&field.tag) {
        return extract_block_field_value(insert, &field.tag, field.kind);
    }
    Ok(ExtractFieldValue::Text(
        attribute_value_for(insert, &field.tag).map(str::to_string),
    ))
}

/// Resolve one bounded `BL:` block-property field.
fn extract_block_field_value(
    insert: &AttributeExtractInsert,
    tag: &str,
    kind: AttributeExtractFieldKind,
) -> Result<ExtractFieldValue, String> {
    let Some((canonical, expected_kind)) = block_extract_field(tag.get(3..).unwrap_or("")) else {
        return Err(format!(
            "attext.template: block field `{tag}` is not supported; {BLOCK_FIELD_USAGE}"
        ));
    };
    if kind != expected_kind {
        let expected = match expected_kind {
            AttributeExtractFieldKind::Character => "C",
            AttributeExtractFieldKind::Numeric => "N",
        };
        return Err(format!(
            "attext.template: block field `{canonical}` uses the official `{expected}` format"
        ));
    }
    let text = |value: &str| -> Result<ExtractFieldValue, String> {
        Ok(ExtractFieldValue::Text(Some(value.to_string())))
    };
    let number = |value: f64| -> Result<ExtractFieldValue, String> {
        if value.is_finite() {
            Ok(ExtractFieldValue::Number(value))
        } else {
            Err(format!(
                "attext.value: {} (entity {}): block field `{canonical}` is not a finite number",
                insert.block, insert.entity
            ))
        }
    };
    match canonical {
        "BL:NAME" => text(&insert.block),
        "BL:HANDLE" => text(&insert.handle),
        "BL:LAYER" => text(&insert.layer),
        "BL:NUMBER" => number(1.0),
        "BL:LEVEL" => number(f64::from(insert.level)),
        "BL:X" => number(insert.insertion[0]),
        "BL:Y" => number(insert.insertion[1]),
        "BL:Z" => number(insert.insertion[2]),
        "BL:ORIENT" => number(insert.rotation),
        "BL:XSCALE" => number(insert.scale[0]),
        "BL:YSCALE" => number(insert.scale[1]),
        "BL:ZSCALE" => number(insert.scale[2]),
        "BL:XEXTRUDE" => number(insert.extrusion[0]),
        "BL:YEXTRUDE" => number(insert.extrusion[1]),
        "BL:ZEXTRUDE" => number(insert.extrusion[2]),
        _ => Err(format!(
            "attext.template: block field `{tag}` is not supported; {BLOCK_FIELD_USAGE}"
        )),
    }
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
