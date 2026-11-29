//! The editable drawing BOM rows projected on `cad_status`.

use serde::Serialize;

/// One editable drawing BOM row on the status wire.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CadBomRow {
    pub item: u32,
    pub part: String,
    pub quantity: u64,
    /// Derived-column values (formatted `QTY x source`), keyed by column key.
    #[serde(skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub derived: std::collections::BTreeMap<String, String>,
    /// Extra-column values keyed by column key; empty keys are omitted.
    #[serde(skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub values: std::collections::BTreeMap<String, String>,
}

/// One document-defined extra BOM column and its active-sheet width.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CadBomDerivedColumn {
    pub key: String,
    pub header: String,
    pub width: f64,
    pub source: String,
}

/// One document-defined extra BOM column and its active-sheet width.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CadBomColumn {
    pub key: String,
    pub header: String,
    pub width: f64,
}

/// The active sheet's editable BOM rows.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CadDrawingBom {
    pub sheet: u128,
    pub rows: Vec<CadBomRow>,
    /// The three header labels, in ITEM/PART/QTY column order.
    pub headers: [String; 3],
    /// The three column widths in paper millimetres.
    pub widths: [f64; 3],
    /// The cell text height in paper millimetres.
    pub text_height: f64,
    /// Document-defined extra columns, in table order.
    pub extra_columns: Vec<CadBomColumn>,
    /// Document-defined derived columns, in table order.
    pub derived_columns: Vec<CadBomDerivedColumn>,
    /// Names of the document's saved column templates.
    pub templates: Vec<String>,
    /// Whether this table is a read-only cross-sheet roll-up.
    pub rollup: bool,
    /// Source sheet count for a roll-up (0 for a normal table).
    pub sources: usize,
}
