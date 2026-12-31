//! First-class TABLE (`ACAD_TABLE`) entity: the grid frame, the column/row
//! definition with per-cell content, the resolved borders and the derived
//! display geometry.
//!
//! [`TableGeometry`] is the single builder of a table's display: it is derived
//! from `frame + columns + rows` by the private `display::build`, and the
//! only writers are [`TableGeometry::new`] (creation path),
//! [`TableGeometry::from_import`] (import path, which never rejects),
//! [`TableGeometry::transformed`], [`TableGeometry::with_cell_text`] and
//! [`TableGeometry::with_cell_texts`]. This mirrors
//! `HatchGeometry`/`MultiLeaderGeometry`, so a caller cannot store a display
//! that disagrees with the definition.
//!
//! The display derivation is a **verbatim move** of the pre-table-entity
//! importer's `cad-connector-acadrust::entity::table` cell-grid synthesis: one
//! `Line` per visible cell edge (a double border adds a second, inward-offset
//! line) and one `Text` per anchoring cell with content. The acceptance for that
//! migration was display equivalence with the old `Compound` output; the two
//! formatting fields added since — [`TableCellAlignment`] and the per-cell text
//! rotation — default to the old drawing exactly (centre/middle, frame rotation),
//! so a table that never sets them still derives the pre-formatting display.
//!
//! Honest boundary: the display carries a **per-primitive appearance** channel
//! ([`TableDisplayAppearance`]): a cell's text colour, its background fill (a
//! filled quad behind the text) and each border edge's colour and lineweight are
//! stored, drawn and written back to DXF. A cell that sets none of them emits
//! [`TableDisplayAppearance::NONE`] for every primitive, so its draw is exactly
//! what it was before the channel existed. The cell's `GRIDFORMAT` **margins** are
//! a second, sparse channel ([`TableCellMargins`]): an override insets the cell's
//! text anchor, and a cell that sets none draws at the anchor it always had.
//! Cell text in the derived display is rendered through the cell's stored
//! [`TableCellFormat`] for the supported data types (`General`, `Text`,
//! `Decimal Number`, `Whole Number`) and falls back to the stored raw text with
//! a reported refusal otherwise ([`TableCellDisplayText`],
//! [`TableGeometry::cell_format_fallbacks`]); the stored raw text itself is
//! never rewritten.
//! What still cannot be drawn: a **border linetype** name (stored from the source
//! `GRIDFORMAT`/`TABLESTYLE` line-type handle and written back to the matching
//! document `LINETYPE` handle, but the fragment expansion has no per-primitive
//! dash source, so no dashed border is drawn; the table commands do not offer
//! editing it), and the renderer draws every line one pixel wide, so a stored
//! border lineweight reaches the batch but no wider stroke
//! (`render.lineweight_not_drawn`). A merged range
//! is stored as the anchor cell's `merge_width`/`merge_height`; covered cells are
//! still present in [`TableRowGeometry::cells`] (as the source stores them) and
//! contribute no display.

#![allow(unused_imports, unused_macros)]
use crate::dimension_synthesis::{is_finite_point, length, normalize};
use crate::{CadError, CadResult, Point3, SemanticGeometry, StyleId, Transform3};

pub use appearance::{TableCellAppearanceEdit, TableDisplayAppearance, TableFieldEdit};
pub use cell_format::{
    TableCellDataType, TableCellFormat, TableCellValue, TableFormatError, TableFormatReason,
    TableUnitType, FORMAT_CONFLICT_CODE,
};
pub use cell_format_display::{
    render_cell_display_text, TableCellDisplayText, TableCellFormatFallback,
};
pub use cell_state::TableCellState;
pub use format::{
    TableCellAlignH, TableCellAlignV, TableCellAlignment, TableDirection, TableRowKind,
    TableRowStyle,
};
pub use grid::{TableCellMargins, TableCellMarginsEdit};
pub use style::{TableStyleValues, DEFAULT_TABLE_MARGIN, DEFAULT_TABLE_STYLE_NAME};

use grid::CellMarginTable;

mod appearance;
mod cell_format;
mod cell_format_display;
mod cell_state;
mod csv;
mod display;
mod edit;
mod format;
mod grid;
#[cfg(test)]
mod grid_tests;
// The persisted restore constructor (ADR-0037 D8), split out for the code-size
// gate; a child module can reach the private fields without widening them.
mod persist;
mod style;

#[cfg(test)]
mod appearance_tests;
mod new;
mod similarity_tolerance;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod tests_support;
mod validate_parts;
pub(crate) use new::{cross, normalize_frame, scale_border, uniform_scale, validate_border};
pub(crate) use similarity_tolerance::SIMILARITY_TOLERANCE;
pub use similarity_tolerance::{
    TableBorder, TableCellBorders, TableCellGeometry, TableColumnGeometry, TableFrame,
    TableGeometry, TableParts, TableRowGeometry, DEFAULT_CELL_TEXT_HEIGHT,
    MAX_BORDER_LINEWEIGHT_HUNDREDTHS,
};
pub(crate) use validate_parts::validate_parts;
