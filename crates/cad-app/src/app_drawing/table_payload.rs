//! The typed payloads of the post-creation table commands (`TABLEDIT`'s merge
//! and format forms, `MATCHCELL`, `TABLESTYLE`).
//!
//! Grouped behind one [`crate::CommandPayload::Table`] variant so the command
//! enum itself stays inside the file-size budget — the same decision
//! `draw2_payload.rs` records for the 2026-11-07 draw/modify batch. Every payload
//! here is plain data: validation, refusals, the drawing read and the single
//! transaction belong to `app_drawing::table_ops`.
//!
//! Addressing is **1-based** on the wire and in these payloads (AutoCAD's table
//! cell addressing), because that is what the typed lines carry; the command
//! converts to the 0-based grid once, with the same `checked_sub` rule `TABLEDIT`
//! already uses (`0` is outside the address space and becomes the ordinary
//! out-of-range refusal).

use cad_domain::{
    TableCellAlignment, TableCellDataType, TableCellFormat, TableDirection, TableRowKind,
    TableUnitType,
};

use crate::table_entity::TableGridOperation;

/// One colour a typed table command assigns.
///
/// The typed grammar spells the same two states for every colour field: an ACI
/// index (the form a DXF cell/row record carries) or the symbolic "no colour"
/// token, which means `BYLAYER` for `COLOR` (inherit the entity colour) and
/// `NONE` for `FILL` (no background). Both clear the stored override, so one
/// value type covers both fields.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TableColorValue {
    /// An AutoCAD Color Index, `1..=255`.
    Aci(u8),
    /// No colour: `COLOR BYLAYER` / `FILL NONE`.
    None,
}

/// One border lineweight a typed table command assigns.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum TableLineweightValue {
    /// A weight in millimetres as typed (`TABLEDIT FORMAT … LINEWEIGHT 0.35`).
    ///
    /// The command maps it onto the canonical AutoCAD weight list
    /// ([`canonical_lineweight_hundredths`]) — exactly the set the DXF 1/100 mm
    /// groups can carry — and refuses anything else, so the stored integer and
    /// the value written back are the same number with no rounding.
    Millimetres(f32),
    /// `BYLAYER`: no override (the entity's resolved lineweight).
    ByLayer,
}

/// One 1-based cell address.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TableCellAddress {
    pub row: u32,
    pub col: u32,
}

impl TableCellAddress {
    /// The 0-based `(row, column)` grid address, or `None` for a zero address.
    pub fn zero_based(self) -> Option<(usize, usize)> {
        let row = self.row.checked_sub(1)?;
        let col = self.col.checked_sub(1)?;
        Some((row as usize, col as usize))
    }
}

/// One cell `GRIDFORMAT` margin assignment (`TABLEDIT FORMAT … MARGIN …`).
///
/// `Inherit` clears the cell's override (the cell goes back to the placement it
/// had before margins existed); `Values` stores the four insets in drawing
/// units, in left/top/right/bottom order — the order the typed line writes them.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum TableMarginValue {
    /// `MARGIN INHERIT`: no override.
    Inherit,
    /// `MARGIN <left> <top> <right> <bottom>`.
    Values(cad_domain::TableCellMargins),
}

/// One cell border **type** assignment (`TABLEDIT FORMAT … BORDER …`).
///
/// The DXF record's border type is derived from the double-line spacing (a
/// spacing above zero *is* `Double`), so the two typed words map onto these two
/// optional fields: `ON`/`OFF` set the visibility, `SINGLE` sets the spacing to
/// zero, and `DOUBLE [<spacing>]` sets it (keeping the stored spacing when the
/// line carries none).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TableCellBorderCommand {
    pub visible: Option<bool>,
    pub spacing: Option<f64>,
}

/// Which of a cell's two lock classes `TABLEDIT LOCK|UNLOCK` reaches.
///
/// The two classes are strictly separate: `Content` locks only content edits
/// (cell text) and `Format` locks only format edits (alignment, appearance,
/// margins and the data-format triple). `All` sets or clears both lock bits;
/// unlock never clears the read-only or linked status bits.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TableCellLockScope {
    Content,
    Format,
    All,
}

impl TableCellLockScope {
    /// The typed token (`CONTENT`, `FORMAT`, `ALL`).
    pub fn label(self) -> &'static str {
        match self {
            TableCellLockScope::Content => "CONTENT",
            TableCellLockScope::Format => "FORMAT",
            TableCellLockScope::All => "ALL",
        }
    }

    /// Parse one scope token case-insensitively; `None` for anything else (the
    /// parser refuses an unknown scope rather than defaulting it).
    pub fn parse(token: &str) -> Option<Self> {
        if token.eq_ignore_ascii_case("CONTENT") {
            Some(TableCellLockScope::Content)
        } else if token.eq_ignore_ascii_case("FORMAT") {
            Some(TableCellLockScope::Format)
        } else if token.eq_ignore_ascii_case("ALL") {
            Some(TableCellLockScope::All)
        } else {
            None
        }
    }
}

/// The data-format assignment of `TABLEDIT FORMAT … DATATYPE <type>
/// [UNIT <unit>] [FMT <to-EOL>]`.
///
/// Every field is optional so "not written" stays distinguishable from a
/// written value; `format_string: Some("")` clears the format string. The
/// parser converts the typed data-type/unit tokens into the canonical domain
/// enums, so an unknown token is refused before the command sees it.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct TableDataFormatCommand {
    pub data_type: Option<TableCellDataType>,
    pub unit_type: Option<TableUnitType>,
    pub format_string: Option<String>,
}

impl TableDataFormatCommand {
    /// Whether the command carries any field.
    pub fn is_empty(&self) -> bool {
        self.data_type.is_none() && self.unit_type.is_none() && self.format_string.is_none()
    }
}

/// Which edge of a table-style cell border an assignment addresses.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TableStyleEdge {
    Top,
    Right,
    Bottom,
    Left,
    /// All four edges (the shorthand the typed grammar accepts).
    All,
}

/// Which of a style's three row value sets an assignment reaches.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TableStyleRowScope {
    /// One row type (`TABLESTYLE ROW TITLE …`).
    One(TableRowKind),
    /// All three value sets: the default, so a plain `TABLESTYLE HEIGHT 3` keeps
    /// every row consistent with the pre-row-style behaviour.
    All,
}

impl TableStyleRowScope {
    /// The row types this scope reaches.
    pub fn kinds(self) -> &'static [TableRowKind] {
        const ALL: [TableRowKind; 3] = [
            TableRowKind::Data,
            TableRowKind::Title,
            TableRowKind::Header,
        ];
        const DATA: [TableRowKind; 1] = [TableRowKind::Data];
        const TITLE: [TableRowKind; 1] = [TableRowKind::Title];
        const HEADER: [TableRowKind; 1] = [TableRowKind::Header];
        match self {
            TableStyleRowScope::All => &ALL,
            TableStyleRowScope::One(TableRowKind::Data) => &DATA,
            TableStyleRowScope::One(TableRowKind::Title) => &TITLE,
            TableStyleRowScope::One(TableRowKind::Header) => &HEADER,
        }
    }
}

/// One row-scoped group of `TABLESTYLE` assignments.
///
/// Every field is `Option` (or an empty list) so "not written" and "written with
/// this value" stay distinguishable: the command starts from the current
/// snapshot and only the present fields are replaced.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct TableRowStyleCommand {
    /// Which row value sets this group writes.
    pub scope: Option<TableStyleRowScope>,
    pub text_height: Option<f64>,
    pub text_style_name: Option<String>,
    pub alignment: Option<TableCellAlignment>,
    /// `(edge, visible, double-line spacing)` border assignments.
    pub borders: Vec<(TableStyleEdge, bool, Option<f64>)>,
    /// The row's cell text colour (`TABLESTYLE [ROW k] COLOR`).
    pub text_color: Option<TableColorValue>,
    /// The row's cell background fill (`TABLESTYLE [ROW k] FILL`).
    pub fill_color: Option<TableColorValue>,
    /// All four border edges' colour (`TABLESTYLE [ROW k] BORDERCOLOR`).
    pub border_color: Option<TableColorValue>,
    /// All four border edges' lineweight (`TABLESTYLE [ROW k] LINEWEIGHT`).
    pub border_lineweight: Option<TableLineweightValue>,
    /// The row's data format (`TABLESTYLE [ROW k] FORMAT DATATYPE … [UNIT …]
    /// [FMT …]`); replaces the row value set's whole triple.
    pub format: Option<TableCellFormat>,
}

impl TableRowStyleCommand {
    /// Whether this group carries any row-scoped value.
    pub fn is_empty(&self) -> bool {
        self.text_height.is_none()
            && self.text_style_name.is_none()
            && self.alignment.is_none()
            && self.borders.is_empty()
            && self.text_color.is_none()
            && self.fill_color.is_none()
            && self.border_color.is_none()
            && self.border_lineweight.is_none()
            && self.format.is_none()
    }
}

/// One typed assignment of a `TABLESTYLE` write.
///
/// The style-level fields (`name`, `description`, margins, row suppression) and
/// the row-scoped groups are separate: the first change the `TABLESTYLE` object
/// itself, the second change one or more of its three row value sets.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct TableStyleCommand {
    /// The style name. `None` means "keep the table's current style name".
    pub name: Option<String>,
    pub description: Option<String>,
    pub horizontal_margin: Option<f64>,
    pub vertical_margin: Option<f64>,
    /// Row-scoped field groups, in typed order.
    pub rows: Vec<TableRowStyleCommand>,
    pub title_suppressed: Option<bool>,
    pub header_suppressed: Option<bool>,
    /// The table's flow direction (`TABLESTYLE DIRECTION DOWN|UP`).
    pub direction: Option<TableDirection>,
}

impl TableStyleCommand {
    /// Whether any field would be written (an empty write is refused by name
    /// instead of bumping a revision for nothing).
    pub fn is_empty(&self) -> bool {
        self.name.is_none()
            && self.description.is_none()
            && self.horizontal_margin.is_none()
            && self.vertical_margin.is_none()
            && self.rows.iter().all(TableRowStyleCommand::is_empty)
            && self.title_suppressed.is_none()
            && self.header_suppressed.is_none()
            && self.direction.is_none()
    }
}

/// One post-creation table command's payload.
#[derive(Debug, Clone, PartialEq)]
pub enum TablePayload {
    /// `TABLEDIT MERGE <row> <col> <height> <width>`: merge the range anchored at
    /// the 1-based cell into `height` rows x `width` columns.
    Merge {
        anchor: TableCellAddress,
        height: u32,
        width: u32,
    },
    /// `TABLEDIT UNMERGE <row> <col>`: split the range covering the cell.
    Unmerge { cell: TableCellAddress },
    /// `TABLEDIT INSERTROW ABOVE|BELOW`, `TABLEDIT DELETEROW`,
    /// `TABLEDIT INSERTCOL LEFT|RIGHT`, `TABLEDIT DELETECOL`: one row/column
    /// grid edit anchored on the current `tableCell` of the selected table.
    ///
    /// The payload carries only the pure [`TableGridOperation`]; the command
    /// resolves the anchor from the session's current cell (`tabledit.no_cell`
    /// when there is none), applies the pure operator to the stored table and
    /// writes the result in one transaction / one undo step.
    Grid(TableGridOperation),
    /// `TABLEDIT FORMAT <row> <col> [ALIGN <code>] [ROTATION <degrees>]
    /// [COLOR <aci|BYLAYER>] [FILL <aci|NONE>] [LINEWEIGHT <mm|BYLAYER>]
    /// [BORDERCOLOR <aci|BYLAYER>] [BORDER <ON|OFF|SINGLE|DOUBLE> [<spacing>]]
    /// [MARGIN <l> <t> <r> <b>|INHERIT] [DATATYPE <type> [UNIT <unit>]
    /// [FMT <to-EOL>]]`: set the cell's own alignment, text
    /// rotation and appearance (text colour, background fill, border
    /// colour/lineweight/visibility/type on all four edges) plus its
    /// `GRIDFORMAT` margins.
    Format {
        cell: TableCellAddress,
        alignment: Option<TableCellAlignment>,
        /// Degrees, converted to the model's radians by the parser.
        rotation: Option<f64>,
        /// The cell's text (content) colour.
        color: Option<TableColorValue>,
        /// The cell's background fill.
        fill: Option<TableColorValue>,
        /// All four border edges' lineweight.
        lineweight: Option<TableLineweightValue>,
        /// All four border edges' colour.
        border_color: Option<TableColorValue>,
        /// All four border edges' visibility/double-line spacing (the border
        /// **type**).
        border: Option<TableCellBorderCommand>,
        /// The cell's `GRIDFORMAT` margin override.
        margin: Option<TableMarginValue>,
        /// The cell's stored data-format triple (`DATATYPE` / `UNIT` / `FMT`).
        data_format: Option<TableDataFormatCommand>,
    },
    /// `TABLEDIT LOCK|UNLOCK <row> <col> [CONTENT|FORMAT|ALL]`: set or clear
    /// one cell's content/format lock bit(s).
    Lock {
        cell: TableCellAddress,
        lock: bool,
        scope: TableCellLockScope,
    },
    /// `MATCHCELL <src_row> <src_col> <dst_row> <dst_col> [...]`: copy the first
    /// cell's format onto every other cell.
    MatchCell {
        source: TableCellAddress,
        targets: Vec<TableCellAddress>,
    },
    /// `TABLESTYLE [<name>] [<field> <value> ...]`: assign the table's style.
    Style(Box<TableStyleCommand>),
}

/// The canonical sRGB triple of an ACI index, from the crate's **one** palette
/// table (`crate::property_value`), so a table cell colour and an entity colour
/// can never disagree about what `aci:30` looks like.
///
/// `None` for `0`/`256`, which are the symbolic `ByBlock`/`ByLayer` variants
/// rather than colours; the payload never carries them as an index.
pub fn aci_srgb(index: u8) -> Option<[u8; 3]> {
    crate::property_value::rgb_for_aci(u16::from(index))
}

/// The 1/100 mm integer of a **canonical** AutoCAD lineweight, from the crate's
/// one weight list.
///
/// Only the canonical values are accepted: a weight the DXF record cannot carry
/// exactly (the groups are 1/100 mm integers) is refused, never snapped, so the
/// stored value and the value written back are the same number.
pub fn canonical_lineweight_hundredths(millimetres: f32) -> Option<u16> {
    if !millimetres.is_finite() {
        return None;
    }
    crate::property_value::LINEWEIGHTS_MM
        .into_iter()
        .find(|canonical| (canonical - millimetres).abs() < 1e-4)
        .map(|canonical| (canonical * 100.0).round() as u16)
}
