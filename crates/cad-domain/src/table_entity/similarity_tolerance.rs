#![allow(unused_imports, unused_macros)]
use super::*;

/// Similarity tolerance for the table transform (the same ratio rule every
/// other similarity-only display entity uses).
pub(crate) const SIMILARITY_TOLERANCE: f64 = 1e-9;
/// The largest border lineweight a DXF record can carry, in 1/100 mm (group
/// 275-279 range `0..=211`, i.e. 0.00-2.11 mm). A larger stored value would be
/// written back truncated, so the model refuses it instead.
pub const MAX_BORDER_LINEWEIGHT_HUNDREDTHS: u16 = 211;
/// The fallback cell text height when neither the cell/row/table style nor the
/// content supplies a positive value.
///
/// Verbatim from the pre-table-entity importer: a missing or non-positive
/// source height becomes 2.5 drawing units. The importer uses this one
/// constant too, so the value has a single definition.
pub const DEFAULT_CELL_TEXT_HEIGHT: f64 = 2.5;

// ---------------------------------------------------------------------------
// The table definition.
// ---------------------------------------------------------------------------
/// The table's plane frame: the DXF insertion point, the horizontal direction
/// (group 11) and the normal (group 210), both stored normalised.
///
/// The vertical direction is always `normalize(cross(normal, horizontal))`, so
/// the frame is right-handed with the same convention the importer used. It is
/// derived, never stored twice.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TableFrame {
    pub origin: Point3,
    /// Unit horizontal direction (the table's +u axis).
    pub horizontal: Point3,
    /// Unit plane normal (the table's +w axis).
    pub normal: Point3,
}
impl Default for TableFrame {
    fn default() -> Self {
        TableFrame {
            origin: Point3 {
                x: 0.0,
                y: 0.0,
                z: 0.0,
            },
            horizontal: Point3 {
                x: 1.0,
                y: 0.0,
                z: 0.0,
            },
            normal: Point3 {
                x: 0.0,
                y: 0.0,
                z: 1.0,
            },
        }
    }
}
impl TableFrame {
    /// The unit vertical direction `normalize(cross(normal, horizontal))`.
    pub fn vertical(&self) -> Point3 {
        normalize(cross(self.normal, self.horizontal))
    }
}
/// Visibility, colour, lineweight, line type and double-line spacing of one cell
/// edge.
#[derive(Debug, Clone, PartialEq)]
pub struct TableBorder {
    /// Whether the edge is drawn at all (`CellBorder.invisible` inverted).
    pub visible: bool,
    /// Inward offset of the second line of a double border; `0.0` is a single
    /// line.
    pub double_spacing: f64,
    /// The edge's own sRGB colour (DXF groups 65-69 of a cell record, 64-69 of a
    /// `TABLESTYLE` row record). `None` means "no override": the edge is drawn in
    /// the entity's resolved colour, exactly as every table border was before a
    /// per-edge colour existed. `Some` is stored and written back verbatim.
    pub color: Option<[u8; 3]>,
    /// The edge's own lineweight in **1/100 mm** (DXF groups 275-279, the DXF
    /// unit). `None` keeps the entity's resolved lineweight. The renderer draws
    /// every line one pixel wide, so a stored weight reaches the batch but no
    /// wider stroke (`render.lineweight_not_drawn`).
    pub lineweight_hundredths: Option<u16>,
    /// The edge's line type **name**, resolved from the source DXF/DWG line-type
    /// handle (a cell `GRIDFORMAT` group 340 or a `TABLESTYLE` grid record's
    /// handle). `None` means the source carries no named line type (the
    /// null/ByBlock default), so an ordinary border keeps its earlier shape.
    /// The display does not draw dashes yet (`per-border line type is not
    /// drawn`), but the name is stored and written back as the matching
    /// document line-type handle on export.
    pub linetype: Option<String>,
}
impl Default for TableBorder {
    fn default() -> Self {
        TableBorder {
            visible: true,
            double_spacing: 0.0,
            color: None,
            lineweight_hundredths: None,
            linetype: None,
        }
    }
}
impl TableBorder {
    /// An invisible edge.
    pub const HIDDEN: TableBorder = TableBorder {
        visible: false,
        double_spacing: 0.0,
        color: None,
        lineweight_hundredths: None,
        linetype: None,
    };

    /// A visible single edge with no colour/lineweight override.
    pub const VISIBLE: TableBorder = TableBorder {
        visible: true,
        double_spacing: 0.0,
        color: None,
        lineweight_hundredths: None,
        linetype: None,
    };
}
/// The four resolved edges of one cell's effective style.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct TableCellBorders {
    pub top: TableBorder,
    pub right: TableBorder,
    pub bottom: TableBorder,
    pub left: TableBorder,
}
/// One cell: its first content's text, text-style identity, merge span and the
/// two formatting fields this build can draw.
///
/// Only the first content is modelled (the importer has always drawn only the
/// first content). `text` is the stored raw string (the source's
/// `formatted_value` when it has one, otherwise its raw value text); an empty
/// string means "no drawn text" and emits no `Text` child once the stored
/// format is applied. The derived display renders `text` through `format`
/// (`TableCellGeometry::display_text`): the supported data types show the
/// formatted value, and every other value/type falls back to `text` verbatim.
/// `text` itself is never rewritten by the display derivation.
#[derive(Debug, Clone, PartialEq)]
pub struct TableCellGeometry {
    pub text: String,
    /// Effective text height the display uses. It must be finite and positive;
    /// the import path substitutes [`DEFAULT_CELL_TEXT_HEIGHT`] when every
    /// source level stores a non-positive value, and [`TableGeometry::new`]
    /// rejects a non-positive height consistently.
    pub text_height: f64,
    /// The effective text style name (DXF group 7 equivalent), resolved from the
    /// cell/row/base/table style and finally the content.
    pub style_name: String,
    /// The resolved text style identity the display `Text` carries.
    ///
    /// Kept alongside `style_name` because the display needs the numeric id
    /// (which only the import's style table can resolve) and the export needs
    /// the name.
    pub style: StyleId,
    /// The style's font resource key, when known.
    pub font: Option<String>,
    /// Horizontal/vertical text placement inside the cell (DXF cell-alignment
    /// code, group 170). [`TableCellAlignment::DEFAULT`] is centre/middle: the
    /// placement every cell had before alignment was modelled.
    pub alignment: TableCellAlignment,
    /// Text rotation in radians **relative to the table frame** (DXF group 145
    /// of the cell record). `0.0` is the neutral value and keeps the frame
    /// rotation the display has always used.
    pub rotation: f64,
    /// Number of columns this cell spans (including itself); `>= 1`.
    pub merge_width: u32,
    /// Number of rows this cell spans (including itself); `>= 1`.
    pub merge_height: u32,
    pub borders: TableCellBorders,
    /// The cell's own text (content) colour, sRGB (DXF cell group 64). `None`
    /// means "no override": the cell text is drawn in the entity's resolved
    /// colour, which is what every table did before a per-cell colour existed.
    ///
    /// The importer stores the **resolved** value (cell style, then row style,
    /// then the table's base style, then the `TABLESTYLE` row set), so a cell
    /// whose value equals its row's is still an inheriting cell.
    pub text_color: Option<[u8; 3]>,
    /// The cell's background fill colour, sRGB (DXF groups 63 + 283). `None`
    /// means "no background": no filled primitive is derived for the cell.
    pub fill_color: Option<[u8; 3]>,
    /// The cell's stored data format triple (`data_type` / `unit_type` /
    /// `format_string`). Defaults to `General` / `Unitless` / empty, which is
    /// the pre-format state and what every cell carried before the format engine
    /// was persisted; a default triple is omitted from `.ymodel` and does not
    /// raise the format minor.
    pub format: TableCellFormat,
    /// The cell's state byte (content/format locking and the recorded linked
    /// flags). Defaults to [`TableCellState::NONE`].
    pub state: TableCellState,
}
/// One table row.
#[derive(Debug, Clone, PartialEq)]
pub struct TableRowGeometry {
    pub height: f64,
    /// The row's cells, in source column order. A merged range's covered cells
    /// remain present; only the anchor contributes display and text.
    pub cells: Vec<TableCellGeometry>,
}
/// One table column.
#[derive(Debug, Clone, PartialEq)]
pub struct TableColumnGeometry {
    pub width: f64,
    pub name: String,
}
/// The parts accepted by [`TableGeometry::from_import`] and
/// [`TableGeometry::new`].
///
/// A named struct keeps the import call readable without a long positional
/// constructor (the clippy `too_many_arguments` limit).
#[derive(Debug, Clone, PartialEq)]
pub struct TableParts {
    pub frame: TableFrame,
    pub columns: Vec<TableColumnGeometry>,
    pub rows: Vec<TableRowGeometry>,
    /// The table style name, when the source names one.
    pub style_name: String,
    /// Linked table-data name (DXF group 1).
    pub name: String,
    /// Linked table-data description.
    pub description: String,
}
/// A first-class TABLE entity.
///
/// All fields are private; the only writers are [`Self::new`],
/// [`Self::from_import`], [`Self::from_import_with_style`],
/// [`Self::transformed`], [`Self::with_cell_text`], [`Self::with_cell_texts`],
/// [`Self::with_merge`], [`Self::with_unmerge`], [`Self::with_cell_styles`],
/// [`Self::with_cell_format`], [`Self::with_style_resolved`] and
/// [`Self::with_style_name`]. `display` is derived from the other fields.
#[derive(Debug, Clone, PartialEq)]
pub struct TableGeometry {
    pub(crate) frame: TableFrame,
    pub(crate) columns: Vec<TableColumnGeometry>,
    pub(crate) rows: Vec<TableRowGeometry>,
    /// The table style snapshot (`TABLESTYLE`): the name, the data-row values
    /// and (when a row type is distinguished) the title/header row values.
    pub(crate) style: TableStyleValues,
    /// The sparse per-cell `GRIDFORMAT` margin overrides. A cell that sets no
    /// margin has no entry, so a table without margins stores nothing and emits
    /// no `CELLMARGIN` block ([`TableCellMargins`]).
    pub(crate) margins: CellMarginTable,
    pub(crate) name: String,
    pub(crate) description: String,
    pub(crate) display: display::TableDisplay,
}
