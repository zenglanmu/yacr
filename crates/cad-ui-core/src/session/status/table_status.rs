//! The selected table's projections: its style snapshot (`cad_status.tableStyle`)
//! and the current cell (`cad_status.tableCell`).
//!
//! Split out of `cad_status.rs` for the code-size gate. Both blocks are additive
//! and optional: an older host omits them and the chrome then behaves exactly as
//! before (no style dialog row, every cell-addressed ribbon row stays pending).
//!
//! `tableCell` is **not** derived from the selection here. The host resolves the
//! cell at the click (the one pick funnel, see `cad_app::table_cell`) and stores
//! it as session state; this module only copies that state and the grid
//! dimensions the address was validated against.

use serde::Serialize;

/// One row value set of the selected table's style snapshot.
///
/// Additive optional block (`cad_status.tableStyle`): copied verbatim from the
/// selected `TableGeometry`'s `TableStyleValues`; per-row colours/borders stay
/// on the model and are not projected here.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CadTableStyleRowStatus {
    /// Row text height in drawing units.
    pub text_height: f64,
    /// Row text style name.
    pub text_style_name: String,
    /// Canonical alignment code (`TL`..`BR`).
    pub alignment: String,
}

/// The selected TABLE's style snapshot (`cad_status.tableStyle`).
///
/// Present only when exactly one directly addressable table is selected; the
/// Table Style dialog writes it back through the existing `TABLESTYLE` command.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CadTableStyleStatus {
    /// Selected table entity id as a decimal string.
    pub table_id: String,
    /// Stored style name.
    pub name: String,
    /// Stored style description.
    pub description: String,
    /// Horizontal cell margin in drawing units.
    pub horizontal_margin: f64,
    /// Vertical cell margin in drawing units.
    pub vertical_margin: f64,
    /// Data-row value set (always present).
    pub data_row: CadTableStyleRowStatus,
    /// Title-row value set when distinct from the data row (`None` means linked).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title_row: Option<CadTableStyleRowStatus>,
    /// Header-row value set when distinct from the data row (`None` means linked).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub header_row: Option<CadTableStyleRowStatus>,
    /// Whether the title row is suppressed.
    pub title_suppressed: bool,
    /// Whether the header row is suppressed.
    pub header_suppressed: bool,
}

impl CadTableStyleRowStatus {
    pub(crate) fn from_row(row: &cad_domain::TableRowStyle) -> Self {
        Self {
            text_height: row.text_height,
            text_style_name: row.text_style_name.clone(),
            alignment: row.alignment.label().to_string(),
        }
    }
}

/// The current table cell (`cad_status.tableCell`), or absent when none is picked.
///
/// The address is **1-based**, exactly the grammar `TABLEDIT <row> <col> …` and
/// `MATCHCELL <src_row> <src_col> …` take, so the chrome splices it into a
/// command line with no conversion. `entityId` is the selected table's decimal
/// entity id, and `rows`/`cols` are that table's grid dimensions — the real ones
/// the address was validated against, never a UI-side guess; an older host omits
/// them, and the chrome then keeps any address whose neighbours it cannot prove
/// in range as a pending row.
///
/// The block is present only while the session's stored cell still belongs to the
/// **current** single selection: replacing the selection drops it, so a window
/// selection of the same table cannot resurrect an address nobody pointed at.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CadTableCellStatus {
    /// The table entity id as a decimal string.
    pub entity_id: String,
    /// 1-based row of the current cell.
    pub row: u32,
    /// 1-based column of the current cell.
    pub col: u32,
    /// The table's row count, when the projection could read the grid.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rows: Option<u32>,
    /// The table's column count, when the projection could read the grid.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cols: Option<u32>,
    /// The cell's stored state byte (`TableCellState` bits: content/format lock
    /// and the recorded linked flags), when any bit is set. Optional: an older
    /// host omits it and an unlocked cell carries no block, so the chrome treats
    /// "not reported" and "state 0" the same and never invents a lock.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub state: Option<u8>,
    /// The cell's stored data-format triple, verbatim from the database cell.
    ///
    /// New hosts always project it (the default cell carries
    /// `General` / `Unitless` / empty); an older host omits the key and the
    /// chrome then keeps the format dialog entry disabled instead of guessing
    /// a default triple for a cell whose real format it cannot see.
    pub format: CadTableCellFormatStatus,
}

/// One table cell's stored data-format triple (`cad_status.tableCell.format`).
///
/// The three strings are the database cell's own `TableCellFormat` fields,
/// copied verbatim (no normalisation, no rendering): `dataType`, `unitType` and
/// `formatString`. The format dialog parses them for editing and the preview
/// mirrors `TableCellFormat::render`'s implemented subset; a token this build
/// cannot render is still reported as stored, never rewritten here.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CadTableCellFormatStatus {
    /// Stored data-type token, verbatim.
    pub data_type: String,
    /// Stored unit-type token, verbatim.
    pub unit_type: String,
    /// Stored format string, verbatim.
    pub format_string: String,
}
