#![allow(unused_imports, unused_macros)]
use super::*;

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
    /// A cross-sheet roll-up: read-only, aggregates quantities and equal
    /// non-empty extra-column values; derived columns are computed at render.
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
