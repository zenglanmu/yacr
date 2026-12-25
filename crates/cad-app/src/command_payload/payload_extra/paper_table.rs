//! One paper-table placement: the bottom-left sheet coordinate the table writer
//! consumes. The table kind is the command id, so the coordinate is the only
//! payload data a table command carries.

/// The bottom-left paper coordinate of one static table.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PaperTableInput {
    pub x: f64,
    pub y: f64,
}

/// Which static paper table one [`PaperTableInput`] places.
///
/// The four paper-table commands are one payload family; grouping their inputs
/// under one [`crate::CommandPayload::PaperTable`] variant keeps the payload enum
/// inside the code-size gate without changing any command's semantics.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum PaperTablePayload {
    /// `WELDCUTLIST <x> <y>`: one paper weldment cut-list table.
    WeldCutList(PaperTableInput),
    /// `SHEETLIST <x> <y>`: one paper sheet index.
    SheetList(PaperTableInput),
    /// `MATLIST <x> <y>`: one paper material list.
    MatList(PaperTableInput),
    /// `BIMTABLE <x> <y>`: one paper BIM component schedule.
    BimTable(PaperTableInput),
    /// `REVISIONTABLE <x> <y>`: one static paper revision table listing the
    /// document's revision rows.
    RevisionTable(PaperTableInput),
}
