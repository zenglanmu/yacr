//! `BOMROLLUP`: aggregate every sheet's BOM rows into a read-only table on the
//! active sheet.
//!
//! The aggregate sums `QTY` per part name across the non-roll-up tables and
//! renumbers items by part name. Document extra columns are rolled up only when
//! **every** source row of a part carries the same non-empty value (compared
//! after trimming, stored trimmed); a missing, blank or conflicting value drops
//! the key for that part, so the cell prints empty. Every dropped cell where the
//! source rows disagreed is reported by a `drawing.bom_rollup_conflict`
//! diagnostic listing up to eight `part/column (reason)` entries sorted by part
//! and column, with a `... (+N more)` suffix after the cap. The reason is
//! `values differ` when two source rows carry different non-empty values,
//! `column missing` when a source row has no entry for the column while
//! another row carries a value, and `blank cell` when a source row has the
//! column but its text is whitespace-only while another row carries a value.
//! When several source rows are missing or blank before any value appears, the
//! reason of the first such source row is kept (missing and blank rows without
//! any value never conflict with each other). A column that is missing or blank
//! on every source row is left blank without being reported as a conflict. The
//! success `drawing.bom_rollup_created` diagnostic stays first. Derived columns
//! store no value: the shared renderer computes `QTY x source` from the
//! rolled-up row, which equals the sum of the per-source products whenever the
//! sources agree. The table is read-only and persists as
//! `tables/bom-rollup.json` (minor 43) with its source sheets and each row's
//! optional `values` map so a reopen keeps the rolled-up extra values;
//! re-running the command refreshes it.

use crate::app_drawing::next_transaction_id;
use crate::*;

use cad_db::DbEntity;
use cad_history::{drawing_patch, DrawingPatch, DrawingUndoRecord};

fn invalid(code: &str, detail: impl std::fmt::Display) -> CadError {
    CadError::InvalidInput(format!("{code}: {detail}"))
}

/// A column key that can appear in a persisted roll-up row.
fn valid_column_key(key: &str) -> bool {
    !key.is_empty()
        && key.len() <= 16
        && key
            .chars()
            .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_')
}

/// Why an extra-column cell first disagreed across the source rows.
#[derive(Clone, Copy)]
enum ConflictReason {
    /// Two source rows carry different non-empty values.
    ValuesDiffer,
    /// A source row has no entry for the column while another row carries a
    /// value.
    ColumnMissing,
    /// A source row has the column but its text is whitespace-only while
    /// another row carries a value.
    BlankCell,
}

impl ConflictReason {
    fn label(self) -> &'static str {
        match self {
            Self::ValuesDiffer => "values differ",
            Self::ColumnMissing => "column missing",
            Self::BlankCell => "blank cell",
        }
    }
}

/// What one source row carries in an extra-column cell.
enum CellState {
    /// The cell carries a non-empty trimmed value.
    Value(String),
    /// The row has no entry for the column.
    Missing,
    /// The row has the column but its text is whitespace-only.
    Blank,
}

/// Classify one source row's extra-column cell as value, missing or blank.
fn cell_state(row: &crate::BomRow, key: &str) -> CellState {
    match row.values.get(key) {
        None => CellState::Missing,
        Some(text) if text.trim().is_empty() => CellState::Blank,
        Some(text) => CellState::Value(text.trim().to_string()),
    }
}

/// One roll-up grid row on the wire (`sources` is per table). A row's `values`
/// object is omitted when empty, like [`crate::DrawingBomTable::to_json`].
pub(crate) fn rollup_to_json(table: &crate::DrawingBomTable) -> serde_json::Value {
    serde_json::json!({
        "sheet": table.sheet.0,
        "sources": table.sources.iter().map(|layout| layout.0).collect::<Vec<_>>(),
        "rows": table
            .rows
            .iter()
            .map(|row| {
                let mut encoded = serde_json::json!({
                    "item": row.item,
                    "part": row.part,
                    "quantity": row.quantity,
                });
                if !row.values.is_empty() {
                    encoded["values"] = serde_json::json!(row.values);
                }
                encoded
            })
            .collect::<Vec<_>>(),
    })
}

pub(crate) fn rollup_from_json(row: &serde_json::Value) -> Result<crate::DrawingBomTable, String> {
    let object = row
        .as_object()
        .ok_or_else(|| "drawing.bom_rollup_row: the row is not an object".to_string())?;
    let sheet = object
        .get("sheet")
        .and_then(serde_json::Value::as_u64)
        .ok_or_else(|| "drawing.bom_rollup_row: the row has no sheet".to_string())?
        as u128;
    let sources = object
        .get("sources")
        .and_then(serde_json::Value::as_array)
        .map(|sources| {
            sources
                .iter()
                .filter_map(serde_json::Value::as_u64)
                .map(|id| LayoutId(id as u128))
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();
    let rows = object
        .get("rows")
        .and_then(serde_json::Value::as_array)
        .ok_or_else(|| "drawing.bom_rollup_row: the row has no rows".to_string())?;
    let mut bom_rows = Vec::with_capacity(rows.len());
    for (index, entry) in rows.iter().enumerate() {
        let item = entry
            .get("item")
            .and_then(serde_json::Value::as_u64)
            .and_then(|value| u32::try_from(value).ok())
            .ok_or_else(|| format!("drawing.bom_rollup_row: row {index} has no item"))?;
        let part = entry
            .get("part")
            .and_then(serde_json::Value::as_str)
            .ok_or_else(|| format!("drawing.bom_rollup_row: row {index} has no part"))?
            .to_string();
        let quantity = entry
            .get("quantity")
            .and_then(serde_json::Value::as_u64)
            .ok_or_else(|| format!("drawing.bom_rollup_row: row {index} has no quantity"))?;
        let mut values = std::collections::BTreeMap::new();
        if let Some(encoded) = entry.get("values") {
            let encoded = encoded.as_object().ok_or_else(|| {
                format!("drawing.bom_rollup_row: row {index} values is not an object")
            })?;
            for (key, value) in encoded {
                let text = value.as_str().ok_or_else(|| {
                    format!("drawing.bom_rollup_row: row {index} value {key:?} is not a string")
                })?;
                if !valid_column_key(key) || text.len() > 128 || text.chars().any(char::is_control)
                {
                    return Err(format!(
                        "drawing.bom_rollup_row: row {index} value {key:?} is invalid"
                    ));
                }
                if !text.is_empty() {
                    values.insert(key.clone(), text.to_string());
                }
            }
        }
        bom_rows.push(crate::BomRow {
            item,
            part,
            quantity,
            values,
        });
    }
    let mut table = crate::DrawingBomTable::new(LayoutId(sheet), bom_rows)?;
    table.rollup = true;
    table.sources = sources;
    Ok(table)
}

impl Application {
    /// `BOMROLLUP`: aggregate every other sheet's rows onto the active sheet.
    pub(crate) fn bom_rollup(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        crate::app_utility::require_none_payload(command, "BOMROLLUP")?;
        let SpaceId::Paper(layout) = session.active_space else {
            return Err(invalid(
                "drawing.no_sheet",
                "BOMROLLUP writes onto the active paper sheet; switch to a sheet first",
            ));
        };
        if session
            .drawing_bom
            .iter()
            .any(|table| table.sheet == layout)
        {
            return Err(invalid(
                "drawing.bom_exists",
                "the active sheet already has a BOM table; add a new sheet for the roll-up",
            ));
        }
        let sources: Vec<LayoutId> = session
            .drawing_bom
            .iter()
            .filter(|table| !table.rollup && table.sheet != layout)
            .map(|table| table.sheet)
            .collect();
        if sources.is_empty() {
            return Err(invalid(
                "drawing.bom_rollup_sources",
                "BOMROLLUP needs at least one other sheet with an inserted BOM",
            ));
        }
        let column_keys: Vec<String> = session
            .bom_columns
            .iter()
            .map(|column| column.key.clone())
            .collect();
        struct PartGroup {
            quantity: u64,
            /// Extra-column state every source row so far agreed on: a trimmed
            /// value, or the first missing/blank kind seen while no value has
            /// appeared. A key is removed when it conflicts.
            cells: std::collections::BTreeMap<String, CellState>,
            /// Extra columns whose source rows disagreed, with the reason the
            /// first disagreement was classified under; a conflict is sticky.
            conflicts: std::collections::BTreeMap<String, ConflictReason>,
        }
        let mut groups: std::collections::BTreeMap<String, PartGroup> = Default::default();
        for table in session
            .drawing_bom
            .iter()
            .filter(|table| !table.rollup && table.sheet != layout)
        {
            for row in &table.rows {
                if let Some(group) = groups.get_mut(&row.part) {
                    group.quantity = group.quantity.saturating_add(row.quantity);
                    for key in &column_keys {
                        // Once a key is missing, blank or different on a later
                        // source row it is dropped for this part for good and
                        // reported as a conflict. A value that meets a missing
                        // or blank agreement is classified by the kind of the
                        // first missing/blank row; missing and blank rows with
                        // no value yet agree and keep that first kind.
                        if group.conflicts.contains_key(key) {
                            continue;
                        }
                        let incoming = cell_state(row, key);
                        let reason = match (group.cells.get(key), &incoming) {
                            (Some(CellState::Value(left)), CellState::Value(right))
                                if left == right =>
                            {
                                None
                            }
                            (Some(CellState::Value(_)), CellState::Value(_)) => {
                                Some(ConflictReason::ValuesDiffer)
                            }
                            (Some(CellState::Value(_)), CellState::Missing) => {
                                Some(ConflictReason::ColumnMissing)
                            }
                            (Some(CellState::Value(_)), CellState::Blank) => {
                                Some(ConflictReason::BlankCell)
                            }
                            (Some(CellState::Missing), CellState::Value(_)) => {
                                Some(ConflictReason::ColumnMissing)
                            }
                            (Some(CellState::Blank), CellState::Value(_)) => {
                                Some(ConflictReason::BlankCell)
                            }
                            (
                                Some(CellState::Missing | CellState::Blank),
                                CellState::Missing | CellState::Blank,
                            ) => None,
                            (None, _) => continue,
                        };
                        if let Some(reason) = reason {
                            group.conflicts.insert(key.clone(), reason);
                            group.cells.remove(key);
                        }
                    }
                } else {
                    let mut cells = std::collections::BTreeMap::new();
                    for key in &column_keys {
                        cells.insert(key.clone(), cell_state(row, key));
                    }
                    groups.insert(
                        row.part.clone(),
                        PartGroup {
                            quantity: row.quantity,
                            cells,
                            conflicts: Default::default(),
                        },
                    );
                }
            }
        }
        if groups.len() > crate::drawing_bom::BOM_CAP {
            return Err(invalid(
                "drawing.bom_cap",
                format!(
                    "the roll-up has {} parts, over the {} row budget",
                    groups.len(),
                    crate::drawing_bom::BOM_CAP
                ),
            ));
        }
        // Sorted by part (BTreeMap order) then column key (BTreeMap order).
        let conflict_cells: Vec<(String, String, ConflictReason)> = groups
            .iter()
            .flat_map(|(part, group)| {
                group
                    .conflicts
                    .iter()
                    .map(move |(key, reason)| (part.clone(), key.clone(), *reason))
            })
            .collect();
        let rows: Vec<crate::BomRow> = groups
            .into_iter()
            .enumerate()
            .map(|(index, (part, group))| crate::BomRow {
                item: index as u32 + 1,
                part,
                quantity: group.quantity,
                values: group
                    .cells
                    .into_iter()
                    .filter_map(|(key, state)| match state {
                        CellState::Value(text) => Some((key, text)),
                        CellState::Missing | CellState::Blank => None,
                    })
                    .collect(),
            })
            .collect();
        let mut table = crate::DrawingBomTable::new(layout, rows).map_err(CadError::Unsupported)?;
        table.rollup = true;
        table.sources = sources.clone();
        table.validate().map_err(CadError::Unsupported)?;
        let row_count = table.rows.len();
        let extra_count = session.bom_columns.len();
        let derived_count = session.bom_derived.len();
        let document_id = command.document;
        let drawing = self.drawing(document_id)?.clone();
        let mut candidate = drawing;
        let transaction = next_transaction_id();
        // Rolled-up rows carry only the extra values every source agreed on;
        // derived cells are computed by the same renderer as ordinary tables.
        let entities: Vec<DbEntity> = crate::app_drawing_bom::render_rows(
            &mut candidate,
            layout,
            &table.rows,
            &table.template,
            &session.bom_columns,
            &session.bom_derived,
        );
        let change_set = candidate.apply_drawing_changes_with_blocks_display_layers_and_layouts(
            "bomrollup",
            transaction,
            &[],
            entities
                .iter()
                .map(|entity| (entity.id, Some(entity.clone())))
                .collect::<Vec<_>>(),
            &[],
            &[],
            &[],
        )?;
        let patches: Vec<DrawingPatch> = entities
            .iter()
            .map(|entity| drawing_patch(entity.id, None, Some(entity.clone())))
            .collect();
        self.publish_candidate(
            document_id,
            candidate,
            DrawingUndoRecord::entity_only(transaction, "bomrollup", patches),
        )?;
        session.drawing_bom.push(table);
        let mut diagnostics = vec![Diagnostic {
            object: None,
            code: "drawing.bom_rollup_created".into(),
            message: format!(
                "BOMROLLUP: aggregated {} source sheet(s) into {} read-only rows on layout {}; \
                 {} extra column(s) rolled up where every source row agrees and {} derived \
                 column(s) rendered",
                sources.len(),
                row_count,
                layout.0,
                extra_count,
                derived_count
            ),
        }];
        if !conflict_cells.is_empty() {
            const LIST_CAP: usize = 8;
            let listed = conflict_cells
                .iter()
                .take(LIST_CAP)
                .map(|(part, key, reason)| format!("{part}/{key} ({})", reason.label()))
                .collect::<Vec<_>>()
                .join(", ");
            let mut message = format!(
                "BOMROLLUP: {} extra-column cell(s) left blank because source rows disagree: {}",
                conflict_cells.len(),
                listed
            );
            if conflict_cells.len() > LIST_CAP {
                message.push_str(&format!(
                    ", ... (+{} more)",
                    conflict_cells.len() - LIST_CAP
                ));
            }
            diagnostics.push(Diagnostic {
                object: None,
                code: "drawing.bom_rollup_conflict".into(),
                message,
            });
        }
        Ok(CommandOutcome {
            objects: entities
                .iter()
                .map(|entity| ObjectId(entity.id.0))
                .collect(),
            changes: Some(Arc::new(change_set)),
            diagnostics,
            measurement: None,
            point_report: None,
        })
    }
}
