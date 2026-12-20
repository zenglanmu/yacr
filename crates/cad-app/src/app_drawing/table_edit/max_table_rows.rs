#![allow(unused_imports, unused_macros)]
use super::*;

/// The maximum number of rows a `TABLE` command creates.
pub const MAX_TABLE_ROWS: u32 = 1000;
/// The maximum number of columns a `TABLE` command creates.
pub const MAX_TABLE_COLS: u32 = 1000;
/// The maximum total cell count (`rows * cols`) a `TABLE` command creates.
pub const MAX_TABLE_CELLS: u32 = 100_000;
impl Application {
    /// Dispatch one table command (Work-only).
    pub(crate) fn table_edit(
        &mut self,
        session: &SessionState,
        command: &Command,
        ext: ExtendedCommandId,
    ) -> CadResult<CommandOutcome> {
        match ext {
            ExtendedCommandId::TableCreate => self.table_create(session, command, false),
            ExtendedCommandId::DashTable => self.table_create(session, command, true),
            ExtendedCommandId::TableEdit => {
                // The cell-text form keeps its own payload; the merge forms carry
                // the shared table payload, so the two never mix.
                match &command.payload {
                    CommandPayload::Table(_) => self.table_ops(session, command, ext),
                    _ => self.table_edit_cell(session, command),
                }
            }
            ExtendedCommandId::MatchCell | ExtendedCommandId::TableStyleList => {
                self.table_ops(session, command, ext)
            }
            other => Err(CadError::Invariant(format!(
                "not a table command: {other:?}"
            ))),
        }
    }

    /// `TABLE <rows> <cols> <col_width> <row_height> <x> <y>`.
    ///
    /// Builds one empty table grid and inserts it through the shared create
    /// funnel, so it lands on the active layer in model space in one transaction
    /// / one undo step. Every named refusal is checked before that transaction.
    fn table_create(
        &mut self,
        session: &SessionState,
        command: &Command,
        dash: bool,
    ) -> CadResult<CommandOutcome> {
        let CommandPayload::TableCreate(payload) = &command.payload else {
            return Err(table_refusal(
                "table.payload",
                "TABLE needs a TableCreate payload (rows, cols, col_width, row_height, origin)",
            ));
        };
        let TableCreateCommand {
            rows,
            cols,
            col_width,
            row_height,
            origin,
        } = *payload.as_ref();
        if rows == 0 || cols == 0 {
            return Err(table_refusal(
                "table.invalid_dimensions",
                format!("a table needs at least one row and one column, got {rows} x {cols}"),
            ));
        }
        if rows > MAX_TABLE_ROWS || cols > MAX_TABLE_COLS {
            return Err(table_refusal(
                "table.create_too_large",
                format!(
                    "the table is {rows} x {cols}; this build creates at most \
                     {MAX_TABLE_ROWS} x {MAX_TABLE_COLS} rows/columns"
                ),
            ));
        }
        let cells = u64::from(rows) * u64::from(cols);
        if cells > u64::from(MAX_TABLE_CELLS) {
            return Err(table_refusal(
                "table.create_too_large",
                format!(
                    "the table has {cells} cells; this build creates at most \
                     {MAX_TABLE_CELLS}"
                ),
            ));
        }
        if !is_finite_point(origin) {
            return Err(table_refusal(
                "table.invalid_origin",
                format!("the table origin {origin:?} is not finite"),
            ));
        }
        if !col_width.is_finite() || col_width <= 0.0 {
            return Err(table_refusal(
                "table.invalid_size",
                format!("the column width must be finite and positive, got {col_width}"),
            ));
        }
        if !row_height.is_finite() || row_height <= 0.0 {
            return Err(table_refusal(
                "table.invalid_size",
                format!("the row height must be finite and positive, got {row_height}"),
            ));
        }
        let total_width = f64::from(cols) * col_width;
        let total_height = f64::from(rows) * row_height;
        if !total_width.is_finite() || !total_height.is_finite() {
            return Err(table_refusal(
                "table.invalid_size",
                format!(
                    "the total extent {total_width} x {total_height} is not finite; reduce the \
                     cell size or the table dimensions"
                ),
            ));
        }
        let geometry = TableGeometry::new(table_parts(rows, cols, col_width, row_height, origin))?;
        let label = if dash {
            "create table (-TABLE)"
        } else {
            "create table"
        };
        let mut outcome = self.commit_new_entity(
            session,
            command,
            SemanticGeometry::Table(Box::new(geometry)),
            label,
        )?;
        let code = if dash {
            "-table.created"
        } else {
            "table.created"
        };
        let name = if dash { "-TABLE" } else { "TABLE" };
        outcome.diagnostics.push(Diagnostic {
            object: outcome.objects.first().copied(),
            code: code.into(),
            message: format!(
                "{name}: created a {rows} x {cols} table at ({}, {}, {}) with column width \
                 {col_width} and row height {row_height} (total {total_width} x {total_height}); \
                 all cells are empty with the Standard style and single visible borders, and no \
                 merge spans. Cell text: `TABLEDIT <row> <col> <text>`; merged ranges: \
                 `TABLEDIT MERGE|UNMERGE`; another style: `TABLESTYLE <name> [<field> <value> ...]` \
                 (block content and fields stay named refusals)",
                origin.x, origin.y, origin.z
            ),
        });
        Ok(outcome)
    }

    /// `TABLEDIT <row> <col> [text...]`.
    ///
    /// Pre-selection: exactly one selected, directly addressable `Table` entity.
    /// The cell address is **1-based**; the text is the remainder of the typed
    /// line (leading whitespace already trimmed by the parser). An empty text
    /// clears the cell and an identical string is a no-op.
    fn table_edit_cell(
        &mut self,
        session: &SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let CommandPayload::TableEdit(payload) = &command.payload else {
            return Err(table_refusal(
                "tabledit.payload",
                "TABLEDIT needs a TableEdit payload (row, col, text)",
            ));
        };
        let TableEditCommand { row, col, text } = payload.as_ref();
        let selection = select_table(self, session, command, "tabledit")?;
        let table = &selection.table;
        // The payload is 1-based; the grid is 0-based. Zero is outside the
        // 1-based address space, so it is the same `out_of_range` refusal.
        let row_index = row.checked_sub(1);
        let column_index = col.checked_sub(1);
        let Some((row_index, column_index)) = row_index
            .zip(column_index)
            .map(|(r, c)| (r as usize, c as usize))
        else {
            return Err(table_out_of_range(row, col, table));
        };
        let Some(cell) = table.cell(row_index, column_index) else {
            return Err(table_out_of_range(row, col, table));
        };
        if cell.state.blocks_content_edit() {
            return Err(table_refusal(
                "tabledit.content_locked",
                format!(
                    "cell ({row}, {col}) of table {} has a locked or read-only content state \
                     ({}) and TABLEDIT does not change its text",
                    selection.before.id.0,
                    cell.state.label()
                ),
            ));
        }
        if cell.text == *text {
            return Ok(CommandOutcome {
                objects: Vec::new(),
                changes: None,
                diagnostics: vec![Diagnostic {
                    object: Some(ObjectId(selection.before.id.0)),
                    code: "tabledit.unchanged".into(),
                    message: format!(
                        "TABLEDIT: cell ({row}, {col}) of table {} already holds `{text}`; nothing \
                         was written",
                        selection.before.id.0
                    ),
                }],
                measurement: None,
                point_report: None,
            });
        }
        let updated = table.with_cell_text(row_index, column_index, text)?;
        commit_table_geometry(
            self,
            command.document,
            &selection,
            updated,
            "edit table cell",
            "tabledit.cell",
            format!(
                "TABLEDIT: set cell (row {row}, column {col}) of table {} to `{text}`; one \
                 transaction / one undo step",
                selection.before.id.0
            ),
        )
    }
}
/// The one selected table a table edit addresses, already resolved.
///
/// `before` is the stored entity and `table` its definition, both cloned out of
/// the document so the caller can take `&mut self` for the commit without holding
/// a borrow of the workspace.
pub(crate) struct TableSelection {
    pub before: DbEntity,
    pub table: TableGeometry,
}
/// Resolve the pre-selection every table edit shares.
///
/// Exactly one selected reference, directly addressable (no block instance, no
/// sub-element), in the command's document, and existing with a `Table`
/// geometry. `prefix` is the command's stable code prefix (`tabledit`,
/// `matchcell`, `tablestyle`), so the same rule answers the same shape of code
/// for every table command:
///
/// * `{prefix}.no_selection` — nothing selected;
/// * `{prefix}.multiple` — more than one reference;
/// * `{prefix}.not_table` — a block member, a sub-element, a foreign document or
///   a non-table geometry.
pub(crate) fn select_table(
    app: &Application,
    session: &SessionState,
    command: &Command,
    prefix: &str,
) -> CadResult<TableSelection> {
    let references = session.selection.refs();
    let reference = match references {
        [] => {
            return Err(table_refusal(
                format!("{prefix}.no_selection"),
                "this command needs exactly one selected table; nothing is selected",
            ));
        }
        [one] => one,
        many => {
            return Err(table_refusal(
                format!("{prefix}.multiple"),
                format!(
                    "this command edits exactly one table; {} entities are selected",
                    many.len()
                ),
            ));
        }
    };
    if reference.document != command.document
        || !reference.instance.0.is_empty()
        || reference.sub_element.is_some()
    {
        return Err(table_refusal(
            format!("{prefix}.not_table"),
            format!(
                "entity {} is not a directly addressable table in this document",
                reference.entity.0
            ),
        ));
    }
    let document = app
        .workspace
        .documents
        .get(&command.document)
        .ok_or_else(|| CadError::InvalidInput("document not open".into()))?;
    let before = document
        .drawing
        .entity(reference.entity)
        .cloned()
        .ok_or_else(|| {
            table_refusal(
                format!("{prefix}.not_table"),
                format!(
                    "entity {} does not exist in this drawing",
                    reference.entity.0
                ),
            )
        })?;
    let table = match &before.geometry {
        SemanticGeometry::Table(table) => table.as_ref().clone(),
        other => {
            return Err(table_refusal(
                format!("{prefix}.not_table"),
                format!(
                    "entity {} is a {}, not a table",
                    before.id.0,
                    class_name(other)
                ),
            ))
        }
    };
    Ok(TableSelection { before, table })
}
/// Stage one table definition change: one `update_entity` in one transaction /
/// one undo step, with the same before/after patches every other edit records.
#[allow(clippy::too_many_arguments)]
pub(crate) fn commit_table_geometry(
    app: &mut Application,
    document_id: DocumentId,
    selection: &TableSelection,
    updated: TableGeometry,
    label: &str,
    code: &str,
    message: String,
) -> CadResult<CommandOutcome> {
    let mut candidate = {
        let document = app
            .workspace
            .documents
            .get(&document_id)
            .ok_or_else(|| CadError::InvalidInput("document not open".into()))?;
        document.drawing.as_ref().clone()
    };
    let mut after = selection.before.clone();
    after.geometry = SemanticGeometry::Table(Box::new(updated));
    let transaction = next_transaction_id();
    let change_set = {
        let mut staged = candidate.begin_drawing_transaction(label, transaction)?;
        staged.update_entity(after)?;
        staged.commit()?
    };
    let stored = candidate
        .entity(selection.before.id)
        .cloned()
        .ok_or_else(|| CadError::Invariant(format!("{code}: the table vanished after commit")))?;
    app.publish_candidate(
        document_id,
        candidate,
        DrawingUndoRecord {
            transaction: change_set.transaction,
            label: label.into(),
            patches: vec![drawing_patch(
                selection.before.id,
                Some(selection.before.clone()),
                Some(stored),
            )],
            block_patches: Vec::new(),
            layer_patches: Vec::new(),
            style_patches: Vec::new(),
            dim_style_patches: Vec::new(),
            mleader_style_patches: Vec::new(),
            layout_patches: Vec::new(),
            merge_key: None,
        },
    )?;
    Ok(CommandOutcome {
        objects: vec![ObjectId(selection.before.id.0)],
        changes: Some(Arc::new(change_set)),
        diagnostics: vec![Diagnostic {
            object: Some(ObjectId(selection.before.id.0)),
            code: code.into(),
            message,
        }],
        measurement: None,
        point_report: None,
    })
}
