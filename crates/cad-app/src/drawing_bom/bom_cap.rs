#![allow(unused_imports, unused_macros)]
use super::*;

pub const BOM_CAP: usize = 64;
/// Catches a mistyped extra-column width.
pub const DEFAULT_EXTRA_WIDTH: f64 = 35.0;
/// The fixed paper width of one derived column.
pub const DEFAULT_DERIVED_WIDTH: f64 = 30.0;
/// Extra (document-defined) BOM columns.
pub const BOM_COLUMN_CAP: usize = 4;
/// One document-defined extra BOM column. Its `key` is what `BOMSET` names and
/// its `header` is what the paper table prints.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BomColumn {
    pub key: String,
    pub header: String,
}
impl BomColumn {
    pub fn validate(&self) -> Result<(), String> {
        let key = self.key.as_str();
        if key.is_empty()
            || key.len() > 16
            || !key
                .chars()
                .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_')
        {
            return Err(format!(
                "drawing.bom_column: {key:?} must be 1..=16 uppercase letters/digits/underscores"
            ));
        }
        if matches!(key, "ITEM" | "PART" | "QTY") {
            return Err(format!("drawing.bom_column: {key} is a built-in column"));
        }
        if !builtin_header_ok(&self.header) {
            return Err(format!(
                "drawing.bom_header: column {} needs 1..=24 bytes of printable text",
                self.key
            ));
        }
        Ok(())
    }

    pub fn to_json(&self) -> Value {
        json!({ "key": self.key, "header": self.header })
    }

    pub fn from_json(row: &Value) -> Result<Self, String> {
        let object = row
            .as_object()
            .ok_or_else(|| "drawing.bom_column: the row is not an object".to_string())?;
        for key in object.keys() {
            if !matches!(key.as_str(), "key" | "header") {
                return Err(format!("drawing.bom_column: unknown key {key:?}"));
            }
        }
        let column = Self {
            key: object
                .get("key")
                .and_then(Value::as_str)
                .ok_or_else(|| "drawing.bom_column: the row has no key".to_string())?
                .to_string(),
            header: object
                .get("header")
                .and_then(Value::as_str)
                .ok_or_else(|| "drawing.bom_column: the row has no header".to_string())?
                .to_string(),
        };
        column.validate()?;
        Ok(column)
    }
}
/// The payload of one `BOMDERIVED` edit.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BomDerivedInput {
    pub action: String,
    pub key: String,
    pub header: String,
    pub source: String,
}
/// A document-defined derived BOM column: `QTY x <numeric extra column>`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BomDerivedColumn {
    pub key: String,
    pub header: String,
    /// The extra column whose numeric value multiplies the quantity.
    pub source: String,
}
impl BomDerivedColumn {
    pub fn validate(&self) -> Result<(), String> {
        if self.key.is_empty()
            || self.key.len() > 16
            || !self
                .key
                .chars()
                .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_')
            || matches!(self.key.as_str(), "ITEM" | "PART" | "QTY")
        {
            return Err(format!(
                "drawing.bom_column: derived key {:?} must be 1..=16 uppercase letters/digits/underscores and not a built-in",
                self.key
            ));
        }
        if !builtin_header_ok(&self.header) {
            return Err("drawing.bom_header: a derived column needs 1..=24 bytes of header".into());
        }
        if self.source.is_empty()
            || self.source.len() > 16
            || !self
                .source
                .chars()
                .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_')
        {
            return Err("drawing.bom_source: the source must name an extra column".into());
        }
        Ok(())
    }

    pub fn to_json(&self) -> Value {
        json!({ "key": self.key, "header": self.header, "source": self.source })
    }

    pub fn from_json(row: &Value) -> Result<Self, String> {
        let object = row
            .as_object()
            .ok_or_else(|| "drawing.bom_derived_row: the row is not an object".to_string())?;
        let column = Self {
            key: object
                .get("key")
                .and_then(Value::as_str)
                .ok_or_else(|| "drawing.bom_derived_row: the row has no key".to_string())?
                .to_string(),
            header: object
                .get("header")
                .and_then(Value::as_str)
                .ok_or_else(|| "drawing.bom_derived_row: the row has no header".to_string())?
                .to_string(),
            source: object
                .get("source")
                .and_then(Value::as_str)
                .ok_or_else(|| "drawing.bom_derived_row: the row has no source".to_string())?
                .to_string(),
        };
        column.validate()?;
        Ok(column)
    }

    /// `QTY x source` when the extra-column value parses as a finite number.
    pub fn value(&self, row: &BomRow) -> Option<f64> {
        let source = row.values.get(&self.source)?.trim().parse::<f64>().ok()?;
        let value = row.quantity as f64 * source;
        value.is_finite().then_some(value)
    }
}
/// The payload of one `BOMTEMPLATESAVE|APPLY|DELETE` edit.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BomTemplatePresetInput {
    pub action: String,
    pub name: String,
}
/// One named document-level BOM template (a sheet's column format).
#[derive(Debug, Clone, PartialEq)]
pub struct BomTemplatePreset {
    pub name: String,
    pub template: BomTemplate,
}
impl BomTemplatePreset {
    pub fn validate(&self) -> Result<(), String> {
        let name = self.name.trim();
        if name.is_empty()
            || name.len() > 32
            || !name
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | '.'))
        {
            return Err(
                "drawing.bom_template_name: a template name needs 1..=32 letters/digits/_-.".into(),
            );
        }
        self.template.validate()
    }

    pub fn to_json(&self) -> Value {
        json!({
            "name": self.name,
            "headers": self.template.headers,
            "widths": self.template.widths,
            "extra_widths": self.template.extra_widths,
            "text_height": self.template.text_height,
        })
    }

    pub fn from_json(row: &Value) -> Result<Self, String> {
        let object = row
            .as_object()
            .ok_or_else(|| "drawing.bom_template_row: the row is not an object".to_string())?;
        let name = object
            .get("name")
            .and_then(Value::as_str)
            .ok_or_else(|| "drawing.bom_template_row: the row has no name".to_string())?
            .to_string();
        let headers = object
            .get("headers")
            .and_then(Value::as_array)
            .filter(|headers| headers.len() == 3)
            .ok_or_else(|| "drawing.bom_header: the template needs three headers".to_string())?;
        let mut decoded_headers: [String; 3] = Default::default();
        for (index, header) in headers.iter().enumerate() {
            decoded_headers[index] = header
                .as_str()
                .ok_or_else(|| format!("drawing.bom_header: header {index} is not a string"))?
                .to_string();
        }
        let widths = object
            .get("widths")
            .and_then(Value::as_array)
            .filter(|widths| widths.len() == 3)
            .ok_or_else(|| "drawing.bom_width: the template needs three widths".to_string())?;
        let mut decoded_widths = [0.0; 3];
        for (index, width) in widths.iter().enumerate() {
            decoded_widths[index] = width
                .as_f64()
                .ok_or_else(|| format!("drawing.bom_width: width {index} is not a number"))?;
        }
        let mut extra_widths = std::collections::BTreeMap::new();
        if let Some(extras) = object.get("extra_widths").and_then(Value::as_object) {
            for (key, width) in extras {
                extra_widths.insert(
                    key.clone(),
                    width
                        .as_f64()
                        .ok_or_else(|| format!("drawing.bom_width: {key} is not a number"))?,
                );
            }
        }
        let text_height = object
            .get("text_height")
            .and_then(Value::as_f64)
            .ok_or_else(|| "drawing.bom_text_height: the row has no text height".to_string())?;
        let preset = Self {
            name,
            template: BomTemplate {
                headers: decoded_headers,
                widths: decoded_widths,
                extra_widths,
                text_height,
            },
        };
        preset.validate()?;
        Ok(preset)
    }
}
/// The full paper width of a table, including extra and derived columns.
pub fn total_width(
    template: &BomTemplate,
    columns: &[BomColumn],
    derived: &[BomDerivedColumn],
) -> f64 {
    let extras: f64 = columns
        .iter()
        .map(|column| {
            template
                .extra_widths
                .get(&column.key)
                .copied()
                .unwrap_or(DEFAULT_EXTRA_WIDTH)
        })
        .sum();
    template.widths.iter().sum::<f64>() + extras + derived.len() as f64 * DEFAULT_DERIVED_WIDTH
}
pub(crate) fn builtin_header_ok(header: &str) -> bool {
    let header = header.trim();
    !header.is_empty() && header.len() <= 24 && !header.chars().any(char::is_control)
}
/// The payload of one `BOMSET` row edit.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BomSetInput {
    pub item: u32,
    pub field: String,
    pub value: String,
}
/// The payload of one `BOMTEMPLATE` column-formatting edit.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BomTemplateInput {
    pub field: String,
    pub slot: Option<String>,
    pub value: String,
}
/// The payload of one `BOMINSERT` row insertion.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BomInsertInput {
    pub part: String,
    pub quantity: u64,
}
/// The payload of one `BOMCOPY` row duplication.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BomCopyInput {
    pub item: u32,
    /// `None` keeps the source row's quantity; `Some(n)` overrides the copy.
    pub quantity: Option<u64>,
}
/// The payload of `BOMMOVEUP` / `BOMMOVEDOWN`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BomMoveInput {
    pub item: u32,
}
/// The field `BOMSORT` orders by.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BomSortField {
    Part,
    Quantity,
}
/// The payload of one `BOMSORT` reorder.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BomSortInput {
    pub field: BomSortField,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BomRow {
    pub item: u32,
    pub part: String,
    pub quantity: u64,
    /// Values for the document-defined extra columns, keyed by column key.
    pub values: std::collections::BTreeMap<String, String>,
}
/// The column template of one BOM table: three header labels, their widths in
/// paper millimetres and the cell text height.
#[derive(Debug, Clone, PartialEq)]
pub struct BomTemplate {
    pub headers: [String; 3],
    pub widths: [f64; 3],
    /// Per-column widths for the document-defined extra columns; absent keys
    /// use [`DEFAULT_EXTRA_WIDTH`].
    pub extra_widths: std::collections::BTreeMap<String, f64>,
    pub text_height: f64,
}
impl Default for BomTemplate {
    fn default() -> Self {
        Self {
            headers: ["ITEM".into(), "PART".into(), "QTY".into()],
            widths: [17.0, 103.0, 25.0],
            extra_widths: Default::default(),
            text_height: 3.0,
        }
    }
}
