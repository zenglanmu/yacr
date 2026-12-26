//! Payload for `DESIGNTABLEIMPORT <path.csv>` (the typed design-table CSV
//! import).
//!
//! The session layer owns the path grammar, the host file read and the RFC 4180
//! CSV syntax; the application layer validates every row against the open
//! document (parameter names, base values, configuration names/cap) and applies
//! the resulting configuration table/overrides atomically in one revision.
//! `configs` holds the trimmed header configuration names in column order and
//! each row's `cells` has exactly one value per configuration column; `base` is
//! the row's `BASE` column, checked against the document's current base value
//! (never written).

/// One parameter row of an imported design table.
#[derive(Debug, Clone, PartialEq)]
pub struct DesignTableImportRow {
    /// Trimmed parameter name, matched against the document's base rows.
    pub parameter: String,
    /// The CSV `BASE` column; must equal the document's current base value.
    pub base: f64,
    /// One cell per header configuration column, in header order.
    pub cells: Vec<f64>,
}

/// One parsed `DESIGNTABLEIMPORT <path.csv>` table.
#[derive(Debug, Clone, PartialEq)]
pub struct DesignTableImportCommand {
    /// Trimmed configuration names in header column order.
    pub configs: Vec<String>,
    /// Parameter rows in file order.
    pub rows: Vec<DesignTableImportRow>,
}
