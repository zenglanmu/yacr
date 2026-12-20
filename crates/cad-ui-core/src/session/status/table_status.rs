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

/// One stored table-style colour override (`cad_status.tableStyle.*.textColor`,
/// `fillColor` or `borders.*.color`).
///
/// The model stores only the sRGB triple; `aci` is the canonical (lowest) ACI
/// index whose triple equals `rgb`, and `None` for a true colour the typed
/// `TABLESTYLE … COLOR/FILL/BORDERCOLOR <aci|BYLAYER|NONE>` grammar cannot
/// express. The dialog keeps such a colour while it is unchanged and never
/// invents an index for it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CadTableStyleColorStatus {
    /// Stored sRGB triple.
    pub rgb: [u8; 3],
    /// Canonical ACI index (`1..=255`) of `rgb`, or `None` for a true colour.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub aci: Option<u16>,
}

impl CadTableStyleColorStatus {
    pub(crate) fn from_rgb(rgb: [u8; 3]) -> Self {
        Self {
            rgb,
            aci: cad_app::property_value::canonical_aci_index(rgb),
        }
    }
}

/// One border edge of one row value set (`cad_status.tableStyle.*.borders.*`).
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CadTableStyleBorderStatus {
    /// Whether the edge is drawn at all.
    pub visible: bool,
    /// Inward offset of the second line of a double border, drawing units;
    /// `0.0` is a single line.
    pub double_spacing: f64,
    /// The edge's own colour override; absent means the entity's resolved colour.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub color: Option<CadTableStyleColorStatus>,
    /// The edge's own lineweight in 1/100 mm; absent means the entity's
    /// resolved lineweight.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lineweight_hundredths: Option<u16>,
}

impl CadTableStyleBorderStatus {
    pub(crate) fn from_border(border: &cad_domain::TableBorder) -> Self {
        Self {
            visible: border.visible,
            double_spacing: border.double_spacing,
            color: border.color.map(CadTableStyleColorStatus::from_rgb),
            lineweight_hundredths: border.lineweight_hundredths,
        }
    }
}

/// The four resolved edges of one row value set's border
/// (`cad_status.tableStyle.*.borders`).
///
/// Additive: an older host omits the whole `borders` block, and the chrome then
/// keeps border editing on the model defaults instead of guessing a hidden or
/// dashed state. A new host always projects all four edges.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CadTableStyleBordersStatus {
    pub top: CadTableStyleBorderStatus,
    pub right: CadTableStyleBorderStatus,
    pub bottom: CadTableStyleBorderStatus,
    pub left: CadTableStyleBorderStatus,
}

impl CadTableStyleBordersStatus {
    pub(crate) fn from_borders(borders: &cad_domain::TableCellBorders) -> Self {
        Self {
            top: CadTableStyleBorderStatus::from_border(&borders.top),
            right: CadTableStyleBorderStatus::from_border(&borders.right),
            bottom: CadTableStyleBorderStatus::from_border(&borders.bottom),
            left: CadTableStyleBorderStatus::from_border(&borders.left),
        }
    }
}

/// One row value set of the selected table's style snapshot.
///
/// Additive block (`cad_status.tableStyle`): copied from the selected
/// `TableGeometry`'s `TableStyleValues` — the row's text height, text style,
/// alignment, text colour, fill, and four border edges (visibility, double-line
/// spacing, colour and lineweight). The optional colour blocks are omitted for
/// "no override" (ByLayer / no fill); `borders` is always present on a new host
/// and optional for an older one.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CadTableStyleRowStatus {
    /// Row text height in drawing units.
    pub text_height: f64,
    /// Row text style name.
    pub text_style_name: String,
    /// Canonical alignment code (`TL`..`BR`).
    pub alignment: String,
    /// Row text colour override; absent inherits the entity colour.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text_color: Option<CadTableStyleColorStatus>,
    /// Row background fill; absent means the row enables no fill.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fill_color: Option<CadTableStyleColorStatus>,
    /// The row's four border edges.
    pub borders: CadTableStyleBordersStatus,
    /// The row's data format triple (groups 90/91/1). New hosts always project
    /// it (the default row is `General`/`Unitless`/empty); an older host omits
    /// the key and the chrome keeps the default triple.
    pub format: CadTableCellFormatStatus,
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
    /// The table's flow direction token (`down` or `up`). New hosts always
    /// project it; an older host omits the field and the chrome treats the
    /// direction as the official default `down`.
    pub direction: String,
}

impl CadTableStyleRowStatus {
    pub(crate) fn from_row(row: &cad_domain::TableRowStyle) -> Self {
        Self {
            text_height: row.text_height,
            text_style_name: row.text_style_name.clone(),
            alignment: row.alignment.label().to_string(),
            text_color: row.text_color.map(CadTableStyleColorStatus::from_rgb),
            fill_color: row.fill_color.map(CadTableStyleColorStatus::from_rgb),
            borders: CadTableStyleBordersStatus::from_borders(&row.borders),
            format: CadTableCellFormatStatus {
                data_type: row.format.data_type.clone(),
                unit_type: row.format.unit_type.clone(),
                format_string: row.format.format_string.clone(),
            },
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
