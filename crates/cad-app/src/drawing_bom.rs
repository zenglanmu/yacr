//! Editable drawing bill-of-materials state (`tables/drawing-bom.json`).
//!
//! `DRAWBOM` derives the first table from the model's block references. Once
//! inserted, the table is a small document-owned row set: `BOMSET` changes one
//! row's quantity or part name and `BOMDELETE` removes a row. The paper geometry
//! is regenerated from these rows in one transaction; the table itself is
//! session metadata written at the snapshot boundary (like mates), so an undo of
//! the paper geometry does not undo the row edit (documented limitation).
//!
//! The table also carries a small column template (`BOMTEMPLATE`): the three
//! header labels, their column widths and the cell text height. A non-default
//! template is written to `tables/drawing-bom-template.json` (minor 40) so an
//! older document keeps its 39 tier.

use cad_domain::LayoutId;
use serde_json::{json, Value};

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

fn builtin_header_ok(header: &str) -> bool {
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

impl BomTemplate {
    pub fn validate(&self) -> Result<(), String> {
        let mut total = 0.0;
        for (index, header) in self.headers.iter().enumerate() {
            let header = header.trim();
            if header.is_empty() || header.len() > 24 {
                return Err(format!(
                    "drawing.bom_header: column {index} needs 1..=24 bytes of header text"
                ));
            }
            if header.chars().any(char::is_control) {
                return Err(format!(
                    "drawing.bom_header: column {index} header has control characters"
                ));
            }
        }
        for (index, width) in self.widths.iter().enumerate() {
            if !(8.0..=200.0).contains(width) {
                return Err(format!(
                    "drawing.bom_width: column {index} width must be within 8..=200 mm"
                ));
            }
            total += width;
        }
        if total > 400.0 {
            return Err(format!(
                "drawing.bom_width: column widths total {total} mm exceed the 400 mm budget"
            ));
        }
        for (key, width) in &self.extra_widths {
            if !(8.0..=200.0).contains(width) {
                return Err(format!(
                    "drawing.bom_width: column {key} width must be within 8..=200 mm"
                ));
            }
        }
        if !(1.5..=12.0).contains(&self.text_height) {
            return Err("drawing.bom_text_height: text height must be within 1.5..=12 mm".into());
        }
        Ok(())
    }

    /// The JSON row for `tables/drawing-bom-template.json`.
    pub fn to_json(&self, sheet: LayoutId) -> Value {
        json!({
            "sheet": sheet.0,
            "headers": self.headers,
            "widths": self.widths,
            "extra_widths": self.extra_widths,
            "text_height": self.text_height,
        })
    }

    pub fn from_json(row: &Value) -> Result<(LayoutId, Self), String> {
        let object = row
            .as_object()
            .ok_or_else(|| "drawing.bom_template_row: the row is not an object".to_string())?;
        for key in object.keys() {
            if !matches!(
                key.as_str(),
                "sheet" | "headers" | "widths" | "extra_widths" | "text_height"
            ) {
                return Err(format!("drawing.bom_template_row: unknown key {key:?}"));
            }
        }
        let sheet = object
            .get("sheet")
            .and_then(Value::as_u64)
            .ok_or_else(|| "drawing.bom_template_row: the row has no sheet".to_string())?;
        let headers = object
            .get("headers")
            .and_then(Value::as_array)
            .filter(|headers| headers.len() == 3)
            .ok_or_else(|| {
                "drawing.bom_header: the template needs exactly three headers".to_string()
            })?;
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
        if let Some(extras) = object.get("extra_widths") {
            let extras = extras
                .as_object()
                .ok_or_else(|| "drawing.bom_width: extra_widths is not an object".to_string())?;
            for (key, width) in extras {
                extra_widths.insert(
                    key.clone(),
                    width.as_f64().ok_or_else(|| {
                        format!("drawing.bom_width: column {key} width is not a number")
                    })?,
                );
            }
        }
        let text_height = object
            .get("text_height")
            .and_then(Value::as_f64)
            .ok_or_else(|| "drawing.bom_text_height: the row has no text height".to_string())?;
        let template = Self {
            headers: decoded_headers,
            widths: decoded_widths,
            extra_widths,
            text_height,
        };
        template.validate()?;
        Ok((LayoutId(sheet as u128), template))
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct DrawingBomTable {
    pub sheet: LayoutId,
    pub rows: Vec<BomRow>,
    pub template: BomTemplate,
    /// A cross-sheet roll-up: read-only, aggregate-only (no extra columns).
    pub rollup: bool,
    /// The sheets a roll-up aggregated (empty for a normal table).
    pub sources: Vec<LayoutId>,
}

impl DrawingBomTable {
    pub fn new(sheet: LayoutId, rows: Vec<BomRow>) -> Result<Self, String> {
        let table = Self {
            sheet,
            rows,
            template: BomTemplate::default(),
            rollup: false,
            sources: Vec::new(),
        };
        table.validate()?;
        Ok(table)
    }

    pub fn with_template(mut self, template: BomTemplate) -> Result<Self, String> {
        self.template = template;
        self.validate()?;
        Ok(self)
    }

    pub fn validate(&self) -> Result<(), String> {
        if self.rows.is_empty() {
            return Err("drawing.bom_empty: a BOM table needs at least one row".into());
        }
        if self.rows.len() > BOM_CAP {
            return Err(format!(
                "drawing.bom_cap: {} rows exceed the {BOM_CAP} budget",
                self.rows.len()
            ));
        }
        let mut items = std::collections::BTreeSet::new();
        for row in &self.rows {
            if row.item == 0 || !items.insert(row.item) {
                return Err(format!(
                    "drawing.bom_item: item {} is zero or duplicated",
                    row.item
                ));
            }
            if row.part.trim().is_empty() || row.part.len() > 128 {
                return Err(format!(
                    "drawing.bom_part: item {} has an empty/oversized part name",
                    row.item
                ));
            }
            if row.quantity > 1_000_000 {
                return Err(format!(
                    "drawing.bom_quantity: item {} exceeds the quantity budget",
                    row.item
                ));
            }
        }
        self.template.validate()
    }

    pub fn to_json(&self) -> Vec<Value> {
        self.rows
            .iter()
            .map(|row| {
                let mut encoded = json!({
                    "sheet": self.sheet.0,
                    "item": row.item,
                    "part": row.part,
                    "quantity": row.quantity,
                });
                if !row.values.is_empty() {
                    encoded["values"] = json!(row.values);
                }
                encoded
            })
            .collect()
    }

    /// Decode every sheet's rows from the shared table (rows name their sheet).
    pub fn from_json_all(rows: &[Value]) -> Result<Vec<Self>, String> {
        let mut grouped: std::collections::BTreeMap<u128, Vec<Value>> = Default::default();
        for (index, row) in rows.iter().enumerate() {
            let sheet = row
                .as_object()
                .and_then(|object| object.get("sheet"))
                .and_then(Value::as_u64)
                .ok_or_else(|| format!("drawing.bom_row: row {index} has no sheet"))?
                as u128;
            grouped.entry(sheet).or_default().push(row.clone());
        }
        grouped
            .into_values()
            .map(|rows| Self::from_json(&rows))
            .collect()
    }

    pub fn from_json(rows: &[Value]) -> Result<Self, String> {
        if rows.is_empty() {
            return Err("drawing.bom_empty: the table has no rows".into());
        }
        let mut sheet: Option<u128> = None;
        let mut decoded = Vec::with_capacity(rows.len());
        for (index, row) in rows.iter().enumerate() {
            let object = row
                .as_object()
                .ok_or_else(|| format!("drawing.bom_row: row {index} is not an object"))?;
            for key in object.keys() {
                if !matches!(
                    key.as_str(),
                    "sheet" | "item" | "part" | "quantity" | "values"
                ) {
                    return Err(format!(
                        "drawing.bom_row: row {index} has unknown key {key:?}"
                    ));
                }
            }
            let row_sheet = object
                .get("sheet")
                .and_then(Value::as_u64)
                .ok_or_else(|| format!("drawing.bom_row: row {index} has no sheet"))?
                as u128;
            match sheet {
                Some(existing) if existing != row_sheet => {
                    return Err("drawing.bom_sheet: rows name different sheets".into())
                }
                None => sheet = Some(row_sheet),
                _ => {}
            }
            let item = object
                .get("item")
                .and_then(Value::as_u64)
                .and_then(|value| u32::try_from(value).ok())
                .ok_or_else(|| format!("drawing.bom_row: row {index} has no item"))?;
            let part = object
                .get("part")
                .and_then(Value::as_str)
                .ok_or_else(|| format!("drawing.bom_row: row {index} has no part"))?
                .to_string();
            let quantity = object
                .get("quantity")
                .and_then(Value::as_u64)
                .ok_or_else(|| format!("drawing.bom_row: row {index} has no quantity"))?;
            let mut values = std::collections::BTreeMap::new();
            if let Some(encoded) = object.get("values") {
                let encoded = encoded.as_object().ok_or_else(|| {
                    format!("drawing.bom_row: row {index} values is not an object")
                })?;
                for (key, value) in encoded {
                    let valid_key = !key.is_empty()
                        && key.len() <= 16
                        && key
                            .chars()
                            .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_');
                    let text = value.as_str().unwrap_or("");
                    if !valid_key || text.len() > 128 || text.chars().any(char::is_control) {
                        return Err(format!(
                            "drawing.bom_column: row {index} value {key:?} is invalid"
                        ));
                    }
                    if !text.is_empty() {
                        values.insert(key.clone(), text.to_string());
                    }
                }
            }
            decoded.push(BomRow {
                item,
                part,
                quantity,
                values,
            });
        }
        Self::new(LayoutId(sheet.unwrap_or(0)), decoded)
    }

    /// Renumber items after a deletion while preserving row order.
    pub fn renumber(&mut self) {
        for (index, row) in self.rows.iter_mut().enumerate() {
            row.item = index as u32 + 1;
        }
    }

    pub fn row_mut(&mut self, item: u32) -> Option<&mut BomRow> {
        self.rows.iter_mut().find(|row| row.item == item)
    }

    /// The column index a header slot names, or `None` for an unknown slot.
    pub fn slot_index(slot: &str) -> Option<usize> {
        match slot.to_ascii_uppercase().as_str() {
            "ITEM" => Some(0),
            "PART" => Some(1),
            "QTY" => Some(2),
            _ => None,
        }
    }
}
