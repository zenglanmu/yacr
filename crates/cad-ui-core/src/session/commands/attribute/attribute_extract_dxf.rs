//! Bounded ASCII DXF extraction writer for `ATTEXT` / `-EATTEXT` / `EATTEXT`
//! (Round 62).
//!
//! # Format decision
//!
//! The official `ATTEXT` DXF option "produces a subset of the AutoCAD Drawing
//! Interchange File format containing only block reference, attribute, and
//! end-of-sequence objects" (Autodesk command reference; DXF extraction needs
//! no template and AutoCAD writes it with the `.dxx` extension). A classic
//! AutoCAD `.dxx` file is a bare entity stream: `0 INSERT` with group 5 handle,
//! `100 AcDbEntity`, group 8 layer, `66 = 1`, `100 AcDbBlockReference`, group 2
//! block name, 10/20/30 insertion point, 41/42/43 scales, 50 rotation;
//! `0 ATTRIB` with `100 AcDbAttribute`, group 1 value, group 2 tag, `70` flags;
//! `0 SEQEND` with `100 AcDbSequenceEnd`; ending in `0 EOF` (no `SECTION`
//! wrapper).
//!
//! This build writes those same record types inside a valid ASCII DXF file —
//! an `AC1015` `HEADER` section and an `ENTITIES` section holding only
//! `INSERT` / `ATTRIB` / `SEQEND` records — so a DXF reader can read the
//! records back. This is a documented bounded format, not an AutoCAD `.dxx`
//! byte-compatibility claim: no block definitions, tables or objects are
//! written, and the `SECTION`/`ENTITIES` wrapper is added.
//!
//! * Group 5 and `BL:HANDLE` are the INSERT's stored DXF source handle when the
//!   drawing carries one, otherwise the decimal stable entity id (a bounded
//!   mapping, not an AutoCAD handle registry).
//! * `ATTRIB` and `SEQEND` omit group 5 (their handles are not carried by the
//!   extraction model); `ATTRIB` omits group 8 (a reader defaults it to `0`)
//!   and always writes attribute flags `70 = 0`.
//! * Every emitted text (block name, handle, layer, tag, value) must be one
//!   line: CR, LF or NUL is refused as `attext.value`. A single quote is
//!   ordinary text (DXF has no character-field quote delimiter). The CDF
//!   template directives `C:QUOTE`/`C:DELIM` are validated by the template
//!   parser and ignored here: DXF writes group pairs with no quote character
//!   or field delimiter.
//! * A non-finite block property (insertion point, scale, rotation) is
//!   `attext.value`.
//! * CRLF line endings and a three-character right-aligned group code, exactly
//!   like the DXF text format.

use super::attribute_extract::{
    extract_field_value, is_block_extract_field, AttributeExtractField, AttributeExtractFieldKind,
    AttributeExtractInsert, AttributeExtractTemplate, ExtractFieldValue,
};

/// Write the bounded ASCII DXF extraction subset: an `AC1015` `HEADER`
/// section and an `ENTITIES` section holding, per selected `INSERT`, one
/// `INSERT` record, the `ATTRIB` records and a `SEQEND`, then `ENDSEC` and
/// `EOF`. CRLF line endings and three-character right-aligned group codes.
pub(super) fn write_dxf_extraction(
    template: Option<&AttributeExtractTemplate>,
    inserts: &[AttributeExtractInsert],
) -> Result<String, String> {
    let mut out = String::new();
    push_dxf_pair(&mut out, 0, "SECTION");
    push_dxf_pair(&mut out, 2, "HEADER");
    push_dxf_pair(&mut out, 9, "$ACADVER");
    push_dxf_pair(&mut out, 1, "AC1015");
    push_dxf_pair(&mut out, 0, "ENDSEC");
    push_dxf_pair(&mut out, 0, "SECTION");
    push_dxf_pair(&mut out, 2, "ENTITIES");
    for insert in inserts {
        push_dxf_insert_record(&mut out, insert)?;
        match template {
            Some(template) => {
                for field in &template.fields {
                    if is_block_extract_field(&field.tag) {
                        continue;
                    }
                    let value = dxf_attribute_value(insert, field)?;
                    let value = dxf_line_value(insert, "an attribute value", &value)?;
                    let tag = dxf_line_value(insert, "an attribute tag", &field.tag)?;
                    push_dxf_attrib(&mut out, tag, value);
                }
            }
            None => {
                for (tag, value) in &insert.attributes {
                    let tag = dxf_line_value(insert, "an attribute tag", tag)?;
                    let value = dxf_line_value(insert, "an attribute value", value)?;
                    push_dxf_attrib(&mut out, tag, value);
                }
            }
        }
        push_dxf_pair(&mut out, 0, "SEQEND");
        push_dxf_pair(&mut out, 100, "AcDbEntity");
        push_dxf_pair(&mut out, 100, "AcDbSequenceEnd");
    }
    push_dxf_pair(&mut out, 0, "ENDSEC");
    push_dxf_pair(&mut out, 0, "EOF");
    Ok(out)
}

/// Append one `INSERT` record with the block-reference data this build carries.
fn push_dxf_insert_record(out: &mut String, insert: &AttributeExtractInsert) -> Result<(), String> {
    let handle = dxf_line_value(insert, "the block handle", &insert.handle)?;
    let layer = dxf_line_value(insert, "the block layer", &insert.layer)?;
    let block = dxf_line_value(insert, "the block name", &insert.block)?;
    push_dxf_pair(out, 0, "INSERT");
    push_dxf_pair(out, 5, handle);
    push_dxf_pair(out, 100, "AcDbEntity");
    push_dxf_pair(out, 8, layer);
    push_dxf_pair(out, 66, "1");
    push_dxf_pair(out, 100, "AcDbBlockReference");
    push_dxf_pair(out, 2, block);
    push_dxf_real(out, insert, 10, insert.insertion[0])?;
    push_dxf_real(out, insert, 20, insert.insertion[1])?;
    push_dxf_real(out, insert, 30, insert.insertion[2])?;
    push_dxf_real(out, insert, 41, insert.scale[0])?;
    push_dxf_real(out, insert, 42, insert.scale[1])?;
    push_dxf_real(out, insert, 43, insert.scale[2])?;
    push_dxf_real(out, insert, 50, insert.rotation)?;
    Ok(())
}

/// Append one `ATTRIB` record: value (group 1), tag (group 2), flags `0`
/// (group 70). The attribute layer and handle are not carried by the
/// extraction model, so those optional groups are omitted.
fn push_dxf_attrib(out: &mut String, tag: &str, value: &str) {
    push_dxf_pair(out, 0, "ATTRIB");
    push_dxf_pair(out, 100, "AcDbEntity");
    push_dxf_pair(out, 100, "AcDbAttribute");
    push_dxf_pair(out, 1, value);
    push_dxf_pair(out, 2, tag);
    push_dxf_pair(out, 70, "0");
}

/// Render the DXF value of one attribute-tag template field: the stored value
/// (or the fill rule for a missing tag); numeric fields are formatted with the
/// template's decimals and must be finite numbers.
fn dxf_attribute_value(
    insert: &AttributeExtractInsert,
    field: &AttributeExtractField,
) -> Result<String, String> {
    match (field.kind, extract_field_value(insert, field)?) {
        (AttributeExtractFieldKind::Character, ExtractFieldValue::Text(raw)) => {
            Ok(raw.unwrap_or_default())
        }
        (AttributeExtractFieldKind::Numeric, ExtractFieldValue::Text(raw)) => match raw {
            Some(text) => match text.trim().parse::<f64>() {
                Ok(number) if number.is_finite() => Ok(format!("{:.*}", field.decimals, number)),
                _ => Err(format!(
                    "attext.value: {} (entity {}): tag `{}` value `{text}` is not a finite \
                     number for the numeric template field",
                    insert.block, insert.entity, field.tag
                )),
            },
            None => Ok(format!("{:.*}", field.decimals, 0.0)),
        },
        (AttributeExtractFieldKind::Numeric, ExtractFieldValue::Number(number)) => {
            Ok(format!("{:.*}", field.decimals, number))
        }
        (AttributeExtractFieldKind::Character, ExtractFieldValue::Number(_)) => Err(format!(
            "attext.template: field `{}` is a numeric block property but the template field is C",
            field.tag
        )),
    }
}

/// Refuse CR, LF or NUL in one emitted DXF group value (`attext.value`).
fn dxf_line_value<'a>(
    insert: &AttributeExtractInsert,
    label: &str,
    value: &'a str,
) -> Result<&'a str, String> {
    if value
        .chars()
        .any(|character| matches!(character, '\r' | '\n' | '\0'))
    {
        return Err(format!(
            "attext.value: {} (entity {}): {label} contains a line break or NUL, which a DXF \
             group value cannot represent",
            insert.block, insert.entity
        ));
    }
    Ok(value)
}

/// Append one `(group code, value)` pair: the code right-aligned in a
/// three-character field, then CRLF, then the value and CRLF.
fn push_dxf_pair(out: &mut String, code: i32, value: &str) {
    out.push_str(&format!("{code:>3}\r\n{value}\r\n"));
}

/// Append one DXF real value (group code, finite number).
fn push_dxf_real(
    out: &mut String,
    insert: &AttributeExtractInsert,
    code: i32,
    value: f64,
) -> Result<(), String> {
    if !value.is_finite() {
        return Err(format!(
            "attext.value: {} (entity {}): block property for DXF group {code} is not a finite \
             number",
            insert.block, insert.entity
        ));
    }
    push_dxf_pair(out, code, &format_dxf_real(value));
    Ok(())
}

/// One DXF real value: shortest decimal form with a decimal point (`0.0`,
/// `1.0`, `90.0`, `33.035638`); negative zero is normalised to `0.0`.
fn format_dxf_real(value: f64) -> String {
    let value = if value == 0.0 { 0.0 } else { value };
    let text = format!("{value}");
    if text.contains('.') || text.contains('e') || text.contains('E') {
        text
    } else {
        format!("{text}.0")
    }
}
