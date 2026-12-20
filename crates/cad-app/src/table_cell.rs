//! The **current table cell** selection (`cad_status.tableCell`).
//!
//! The table model is deliberately one entity: `TABLE` builds a fixed grid and
//! every cell edit is addressed by a **1-based** `(row, column)` pair typed on
//! the command line (`TABLEDIT <row> <col> …`, `TABLEDIT MERGE|UNMERGE <row>
//! <col> …`, `MATCHCELL <src_row> <src_col> <dst_row> <dst_col> …`). A click on
//! a table names only the *entity*, so nothing in the document says which cell
//! the user meant. This module is the one place that answers it: it resolves a
//! clicked model-space point against the table's own plane frame and grid, and
//! the host stores the answer as session state ([`SessionState::set_table_cell`])
//! so the chrome can address that cell without guessing.
//!
//! # What a pick resolves to
//!
//! * The row/column **index** is the half-open grid interval the point falls in
//!   (`u` along the frame's horizontal, `v` along `normalize(cross(normal,
//!   horizontal))`, exactly the axes the derived display draws its grid on). A
//!   point on an interior grid line therefore belongs to the cell *after* the
//!   line, deterministically, and a zero-width column/row can never win.
//! * A point inside a **merged span** resolves to the span's anchor
//!   ([`TableGeometry::merge_anchor`]), which is the address the model treats as
//!   the cell and the one `TABLEDIT UNMERGE` names.
//! * Any point outside the grid is a **refusal** (`tablecell.out_of_range`), never
//!   a clamped neighbour: a click on the outer frame's far edge would otherwise
//!   silently edit a cell the user did not point at.
//!
//! # What is refused
//!
//! `tablecell.not_table` covers every reference this model cannot address — a
//! block instance member, a sub-element, a foreign document, a missing entity or
//! a non-table geometry. `tablecell.not_finite` refuses a non-finite pick point.
//! All three happen before the state changes, so a refusal leaves the previous
//! cell untouched (the host writes the result only on `Ok`).
//!
//! # Scope
//!
//! Session-only: this is "where the user is pointing", not document data, so it
//! is never persisted, never bumps a revision and creates no history entry. Row
//! and column insertion/deletion (`TABLEDIT INSERTROW|DELETEROW|INSERTCOL|
//! DELETECOL`) are anchored on this current cell; a structural edit can shift
//! or remove the stored address, and the status projection re-validates it
//! against the live grid (dropping it when the grid can no longer hold it,
//! never clamping it to a neighbour).

use cad_db::DrawingDatabase;
use cad_domain::*;

use crate::SessionState;

/// One table cell picked in the drawing: the table entity plus its **1-based**
/// address.
///
/// `row`/`column` are 1-based to match the typed command grammar exactly, so the
/// chrome can splice them into a command line without an off-by-one conversion.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TableCellSelection {
    /// The table entity the cell belongs to.
    pub entity: EntityId,
    /// 1-based row, top to bottom in the frame's vertical direction.
    pub row: u32,
    /// 1-based column, left to right in the frame's horizontal direction.
    pub column: u32,
}

impl TableCellSelection {
    /// One cell address on one table (both coordinates 1-based).
    pub const fn new(entity: EntityId, row: u32, column: u32) -> Self {
        Self {
            entity,
            row,
            column,
        }
    }
}

impl SessionState {
    /// The current table cell, or `None` when no cell is selected.
    pub fn table_cell(&self) -> Option<TableCellSelection> {
        self.table_cell
    }

    /// Install (or clear) the current table cell.
    ///
    /// The caller resolves the address through [`table_cell_at`], which owns the
    /// range rule; this setter is the plain session write, so a cleared cell and
    /// "never picked" are the same state.
    pub fn set_table_cell(&mut self, cell: Option<TableCellSelection>) {
        self.table_cell = cell;
    }
}

/// Resolve the 1-based cell under `point` on the table `reference` names.
///
/// The refusals are the named returns documented on the module; a `Ok` value is
/// always inside the table's grid, so a caller can name the cell in a command
/// line without a second range check.
pub fn table_cell_at(
    drawing: &DrawingDatabase,
    document: DocumentId,
    reference: &SelectionRef,
    point: Point3,
) -> CadResult<TableCellSelection> {
    if reference.document != document {
        return Err(refusal(
            "tablecell.not_table",
            format!(
                "the picked object belongs to document {}, not the open document {}",
                reference.document.0, document.0
            ),
        ));
    }
    if !reference.instance.0.is_empty() || reference.sub_element.is_some() {
        return Err(refusal(
            "tablecell.not_table",
            "a table cell is addressed on a directly selectable table, not on a block member \
             or a sub-element",
        ));
    }
    let entity = drawing.entity(reference.entity).ok_or_else(|| {
        refusal(
            "tablecell.not_table",
            format!(
                "entity {} is not in the drawing any more",
                reference.entity.0
            ),
        )
    })?;
    let SemanticGeometry::Table(table) = &entity.geometry else {
        return Err(refusal(
            "tablecell.not_table",
            format!("entity {} is not a table", reference.entity.0),
        ));
    };
    if !is_finite_point(point) {
        return Err(refusal(
            "tablecell.not_finite",
            format!("the picked point {point:?} is not finite"),
        ));
    }
    let frame = table.frame();
    let vertical = frame.vertical();
    let offset = sub(point, frame.origin);
    let u = dot(offset, frame.horizontal);
    let v = dot(offset, vertical);
    let column = index_along(
        u,
        table.columns().iter().map(|column| column.width),
        "column",
    )?;
    // `Down` stores row 0 at the top, so the row nearest the origin along the
    // frame's +vertical axis is the last stored row; `Up` stores row 0 at the
    // bottom and ascending v maps directly.
    let row = match table.style().direction {
        cad_domain::TableDirection::Up => {
            index_along(v, table.rows().iter().map(|row| row.height), "row")?
        }
        cad_domain::TableDirection::Down => {
            let mut extents: Vec<f64> = table.rows().iter().map(|row| row.height).collect();
            extents.reverse();
            let visual = index_along(v, extents.into_iter(), "row")?;
            table.rows().len() - 1 - visual
        }
    };
    // A point inside a merged span names the span's anchor: that is the cell the
    // model stores the text on and the one `TABLEDIT UNMERGE` resolves.
    let (row, column) = table.merge_anchor(row, column).unwrap_or((row, column));
    Ok(TableCellSelection {
        entity: reference.entity,
        row: row as u32 + 1,
        column: column as u32 + 1,
    })
}

/// The index of the half-open interval `value` falls in across `extents`.
///
/// A value below zero or at/after the total extent is `tablecell.out_of_range`
/// naming the axis; a zero-length extent can never contain a point, so it is
/// skipped rather than winning a tie.
fn index_along(value: f64, extents: impl Iterator<Item = f64>, axis: &str) -> CadResult<usize> {
    let mut start = 0.0;
    let mut total = 0.0;
    let mut index = 0usize;
    for extent in extents {
        let extent = if extent.is_finite() && extent > 0.0 {
            extent
        } else {
            0.0
        };
        total += extent;
        if extent > 0.0 && value >= start && value < start + extent {
            return Ok(index);
        }
        start += extent;
        index += 1;
    }
    Err(refusal(
        "tablecell.out_of_range",
        format!("the picked point is {axis} {value}, outside the table's {total} extent"),
    ))
}

/// A stable refusal code plus its detail (the `tabledit.*` shape every table
/// command uses).
fn refusal(code: impl std::fmt::Display, detail: impl std::fmt::Display) -> CadError {
    CadError::InvalidInput(format!("{code}: {detail}"))
}

fn is_finite_point(point: Point3) -> bool {
    point.x.is_finite() && point.y.is_finite() && point.z.is_finite()
}

fn sub(a: Point3, b: Point3) -> Point3 {
    Point3 {
        x: a.x - b.x,
        y: a.y - b.y,
        z: a.z - b.z,
    }
}

fn dot(a: Point3, b: Point3) -> f64 {
    a.x * b.x + a.y * b.y + a.z * b.z
}
