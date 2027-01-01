//! Cross-table `AcExpr` references: `table(%<\_ObjIdx n>%).evaluate(...)`.
//!
//! acadrust 0.7.0's `AcExpr` formula parser accepts
//!
//! * `table(%<\_ObjIdx n>%).evaluate(<expr>)` — evaluate `<expr>` against the
//!   `TABLE` named by entry `n` of the formula FIELD's referenced-object list;
//! * `table(%<\_ObjIdx n>%).A1` — the same table's cell as a lone operand.
//!
//! This module models the two halves the product needs:
//!
//! * the object-reference side: a [`cad_domain::FieldObjectRef`] records the
//!   imported entity one `%<\_ObjIdx n>%` marker resolved to (import maps the
//!   FIELD's referenced-object handle through the importer's source-handle →
//!   entity-id map); a marker without a resolved reference is `NotEvaluated`,
//!   never a guessed table;
//! * the evaluation side: [`FieldTableEngine`] resolves A1 cells of any imported
//!   `TABLE` against the drawing database, recursively evaluating a target
//!   table's formula cells through the same bounded `AcExpr` evaluator with a
//!   per-`(table, row, column)` visiting set, so a cycle across two tables
//!   resolves to `Unresolved("circular cell reference")` instead of recursing.
//!
//! Product boundaries mirror the same-table path: a missing/unaddressable
//! target table, a target that is not a `TABLE`, a cell outside the grid and a
//! missing object reference are all named unresolved sources (the caller
//! reports `updatefield.not_evaluated` and keeps the cached text); a plain
//! blank/non-numeric cell stays upstream `Blank` (skipped in a range, invalid as
//! a direct operand); a target formula that parses but fails is upstream
//! `Blank`; a target formula that cannot resolve is `Unresolved`. Nothing here
//! writes `####` or returns a fabricated zero.

use super::field_expr::{evaluate_ac_expr, AcExprCell, AcExprContext, AcExprFailure};
use super::FieldEvalSource;
use cad_db::{DocumentMetadata, DrawingDatabase};
use cad_domain::{EntityId, FieldObjectRef, FieldRow, SemanticGeometry, TableGeometry};
use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};
use std::rc::Rc;

/// A `%<\_ObjIdx N>%` object reference drafted while modeling a field row,
/// before every source handle has an imported entity id.
///
/// The connector resolves the handles once every entity has been pushed
/// (`entity_by_handle` is only complete then), so the modeled row keeps these
/// pending entries beside it until install. A marker whose target is missing,
/// not a `TABLE` or a block member never enters `entries`; `issues` records the
/// named `import.field_object_ref_unsupported` reasons instead.
#[derive(Default)]
pub(crate) struct PendingFieldObjectRefs {
    /// One `(field path, marker index, source handle value)` per marker that
    /// names a `TABLE` entity in the source document. The path is
    /// `[direct index, nested index, …]`.
    pub(crate) entries: Vec<(Vec<usize>, usize, u64)>,
    /// Named import issues found while drafting.
    pub(crate) issues: Vec<String>,
}

/// Resolves the `table(%<\_ObjIdx n>%)` object references of one `AcExpr`
/// formula field to target tables and their cells.
///
/// The formula passes its own field's resolved object references
/// (`FieldObjectRef` list) and the marker's `n`; an implementation answers
/// whether `n` names an addressable `TABLE`, and reads one A1 cell of it. Every
/// `Err(reason)` is a named unresolved source (never a guessed value).
pub trait AcExprTableSource {
    /// Validate that marker index `object_index` names an addressable `TABLE`.
    fn table_ready(&self, refs: &[FieldObjectRef], object_index: usize) -> Result<(), String>;
    /// Read the `(column, row)` A1 cell of the table named by marker
    /// `object_index`.
    fn table_cell(
        &self,
        refs: &[FieldObjectRef],
        object_index: usize,
        column: usize,
        row: usize,
    ) -> Result<AcExprCell, String>;
}

/// Resolve a marker index through one field's object references.
pub fn object_ref_target(refs: &[FieldObjectRef], object_index: usize) -> Result<EntityId, String> {
    match refs
        .iter()
        .find(|reference| reference.index == object_index)
    {
        Some(reference) => Ok(reference.entity),
        None => Err(format!(
            "the formula has no resolved object reference for %<\\_ObjIdx {object_index}>% (the \
             field row carries no imported TABLE at that index)"
        )),
    }
}

/// Every `%<\_ObjIdx N>%` marker index in a field code, first occurrence order.
pub fn object_index_markers(code: &str) -> Vec<usize> {
    const KEY: &str = "%<\\_ObjIdx ";
    let mut out = Vec::new();
    let mut rest = code;
    while let Some(at) = rest.find(KEY) {
        let after = &rest[at + KEY.len()..];
        let Some(end) = after.find(">%") else {
            break;
        };
        if let Ok(index) = after[..end].trim().parse::<usize>() {
            if !out.contains(&index) {
                out.push(index);
            }
        }
        rest = &after[end + 2..];
    }
    out
}

/// The `%<\_ObjIdx N>%` indices written inside `table(...)` operands of a field
/// code (the markers the importer maps to referenced objects). Markers of an
/// inline `AcObjProp` operand are not table references and are skipped.
pub fn table_object_indices(code: &str) -> Vec<usize> {
    const TABLE: &str = "table(";
    const MARKER: &str = "%<\\_ObjIdx ";
    let lower = code.to_ascii_lowercase();
    let mut out = Vec::new();
    let mut from = 0usize;
    while from + TABLE.len() <= lower.len() {
        let Some(at) = lower[from..].find(TABLE) else {
            break;
        };
        let start = from + at + TABLE.len();
        let rest = code[start..].trim_start_matches(' ');
        if let Some(after) = rest.strip_prefix(MARKER) {
            if let Some(end) = after.find(">%") {
                if let Ok(index) = after[..end].trim().parse::<usize>() {
                    if !out.contains(&index) {
                        out.push(index);
                    }
                }
            }
        }
        from = start;
    }
    out
}

/// Whether `row` is a table formula cell: the single `AcExpr` child of a
/// `%<\_FldIdx 0>%` template (acadrust `cell_value`'s formula-cell rule).
pub fn is_formula_cell_row(row: &FieldRow) -> bool {
    row.template.trim() == "%<\\_FldIdx 0>%"
        && row.fields.len() == 1
        && row.fields[0].evaluator == "AcExpr"
}

/// Apply resolved object references to a field row by field-index path (empty
/// path entries are ignored). Each path is `[direct index, nested index, …]`.
pub fn apply_object_refs(row: &mut FieldRow, resolved: &[(Vec<usize>, usize, EntityId)]) {
    for (path, index, entity) in resolved {
        let Some((first, rest)) = path.split_first() else {
            continue;
        };
        let Some(span) = row.fields.get_mut(*first) else {
            continue;
        };
        if rest.is_empty() {
            span.object_refs.push(FieldObjectRef {
                index: *index,
                entity: *entity,
            });
        } else {
            apply_at_children(&mut span.children, rest, *index, *entity);
        }
    }
    for span in &mut row.fields {
        normalize_object_refs(&mut span.object_refs);
        normalize_children(&mut span.children);
    }
}

fn apply_at_children(
    children: &mut Vec<cad_domain::FieldChild>,
    path: &[usize],
    index: usize,
    entity: EntityId,
) {
    let Some((first, rest)) = path.split_first() else {
        return;
    };
    let Some(child) = children.get_mut(*first) else {
        return;
    };
    if rest.is_empty() {
        child.object_refs.push(FieldObjectRef { index, entity });
    } else {
        apply_at_children(&mut child.children, rest, index, entity);
    }
}

fn normalize_object_refs(refs: &mut Vec<FieldObjectRef>) {
    refs.sort_by_key(|reference| reference.index);
    refs.dedup_by_key(|reference| reference.index);
}

fn normalize_children(children: &mut [cad_domain::FieldChild]) {
    for child in children {
        normalize_object_refs(&mut child.object_refs);
        normalize_children(&mut child.children);
    }
}

/// A drawing-wide resolver for cross-table `AcExpr` operands.
///
/// One engine is created per `UPDATEFIELD` run. `memo` caches every resolved
/// cell (keyed by `(table, row, column)`, so two tables never alias) and
/// `visiting` holds the formula cells on the current recursion stack; a cycle
/// through any number of tables resolves to `Unresolved("circular cell
/// reference")` instead of recursing. The row map of each table is cached once
/// and shared cheaply (`Rc`) so recursion never holds a `RefCell` borrow.
pub struct FieldTableEngine<'a, 's> {
    drawing: &'a DrawingDatabase,
    metadata: &'a DocumentMetadata,
    now_julian: f64,
    source: &'a FieldEvalSource<'s>,
    memo: RefCell<BTreeMap<(EntityId, usize, usize), AcExprCell>>,
    visiting: RefCell<BTreeSet<(EntityId, usize, usize)>>,
    rows: RefCell<BTreeMap<EntityId, Rc<BTreeMap<(usize, usize), FieldRow>>>>,
}

impl<'a, 's> FieldTableEngine<'a, 's> {
    /// Build an engine over one drawing snapshot.
    pub fn new(
        drawing: &'a DrawingDatabase,
        metadata: &'a DocumentMetadata,
        now_julian: f64,
        source: &'a FieldEvalSource<'s>,
    ) -> Self {
        Self {
            drawing,
            metadata,
            now_julian,
            source,
            memo: RefCell::new(BTreeMap::new()),
            visiting: RefCell::new(BTreeSet::new()),
            rows: RefCell::new(BTreeMap::new()),
        }
    }

    fn rows_of(&self, table: EntityId) -> Rc<BTreeMap<(usize, usize), FieldRow>> {
        if let Some(rows) = self.rows.borrow().get(&table) {
            return rows.clone();
        }
        let mut map = BTreeMap::new();
        for (position, row) in self.drawing.table_cell_field_rows(table) {
            map.insert(position, row);
        }
        let rows = Rc::new(map);
        self.rows.borrow_mut().insert(table, rows.clone());
        rows
    }

    fn table_geometry(&self, table: EntityId) -> Option<&'a TableGeometry> {
        match &self.drawing.entity(table)?.geometry {
            SemanticGeometry::Table(geometry) => Some(geometry.as_ref()),
            _ => None,
        }
    }

    /// The value an A1 cell reference `(column, row)` reads from `table`.
    ///
    /// A plain cell contributes its parsed number (anything else is upstream
    /// `Blank`); a formula cell is evaluated recursively through the same
    /// bounded `AcExpr` evaluator; a cell outside the table's grid is a named
    /// unresolved source.
    pub fn cell_value(&self, table: EntityId, column: usize, row: usize) -> AcExprCell {
        let key = (table, row, column);
        if let Some(value) = self.memo.borrow().get(&key) {
            return value.clone();
        }
        let value = self.compute_cell(table, column, row);
        self.memo.borrow_mut().insert(key, value.clone());
        value
    }

    fn compute_cell(&self, table: EntityId, column: usize, row: usize) -> AcExprCell {
        let Some(geometry) = self.table_geometry(table) else {
            return AcExprCell::Unresolved(format!(
                "entity {} is not an addressable TABLE",
                table.0
            ));
        };
        let Some(cell) = geometry.cell(row, column) else {
            return AcExprCell::Unresolved(format!(
                "cell (row {row}, column {column}) is outside the referenced TABLE entity {}",
                table.0
            ));
        };
        let rows = self.rows_of(table);
        match rows.get(&(row, column)) {
            Some(cell_row) if is_formula_cell_row(cell_row) => {
                let key = (table, row, column);
                if !self.visiting.borrow_mut().insert(key) {
                    return AcExprCell::Unresolved("circular cell reference".into());
                }
                let result = {
                    // A referenced formula cell is evaluated without its own
                    // row context (upstream `cell_value` passes `ctx: None`), so
                    // a `%<\_FldIdx N>%` operand inside it is unresolved. Its
                    // own `%<\_ObjIdx N>%` references stay the field's own.
                    let children: [Option<String>; 1] = [None];
                    let resolver = |c: usize, r: usize| self.cell_value(table, c, r);
                    let context = AcExprContext {
                        children: &children,
                        self_index: Some(0),
                        in_table: true,
                        cell: Some(&resolver as &dyn Fn(usize, usize) -> AcExprCell),
                        nested: &[],
                        object_refs: &cell_row.fields[0].object_refs,
                        tables: Some(self as &dyn AcExprTableSource),
                    };
                    evaluate_ac_expr(
                        &cell_row.fields[0].code,
                        self.metadata,
                        self.now_julian,
                        self.source,
                        &context,
                    )
                };
                self.visiting.borrow_mut().remove(&key);
                match result {
                    Ok(value) => AcExprCell::Number(value.number),
                    // Upstream `cell_value`: a formula that parses but fails is
                    // a blank cell; one that cannot resolve is unknown.
                    Err(AcExprFailure::Invalid(_)) => AcExprCell::Blank,
                    Err(AcExprFailure::Unresolved(reason)) => AcExprCell::Unresolved(reason),
                }
            }
            Some(_) => AcExprCell::Unresolved(
                "the cell holds a field row that is not a single AcExpr formula".into(),
            ),
            None => plain_cell_value(&cell.text),
        }
    }
}

impl AcExprTableSource for FieldTableEngine<'_, '_> {
    fn table_ready(&self, refs: &[FieldObjectRef], object_index: usize) -> Result<(), String> {
        let target = object_ref_target(refs, object_index)?;
        if self.table_geometry(target).is_some() {
            return Ok(());
        }
        match self.drawing.entity(target) {
            Some(_) => Err(format!(
                "entity {} named by %<\\_ObjIdx {object_index}>% is not a TABLE",
                target.0
            )),
            None => Err(format!(
                "the TABLE entity {} named by %<\\_ObjIdx {object_index}>% does not exist",
                target.0
            )),
        }
    }

    fn table_cell(
        &self,
        refs: &[FieldObjectRef],
        object_index: usize,
        column: usize,
        row: usize,
    ) -> Result<AcExprCell, String> {
        self.table_ready(refs, object_index)?;
        let target = object_ref_target(refs, object_index)?;
        Ok(self.cell_value(target, column, row))
    }
}

/// A cell without a field row: an integer then float parse of its trimmed text
/// (upstream `cell_value`'s plain-cell branch); anything else is blank.
fn plain_cell_value(text: &str) -> AcExprCell {
    let text = text.trim();
    if let Ok(n) = text.parse::<i32>() {
        return AcExprCell::Number(n as f64);
    }
    match text.parse::<f64>() {
        Ok(n) => AcExprCell::Number(n),
        Err(_) => AcExprCell::Blank,
    }
}

impl super::field_expr::ExprParser<'_, '_> {
    /// `table(%<\_ObjIdx n>%).evaluate(<expr>)` or `table(%<\_ObjIdx n>%).A1`.
    ///
    /// `n` is an index into the formula FIELD's referenced-object list, which
    /// the modeled field stores as its resolved object references. The marker
    /// is validated against the caller's table source before the operand is
    /// parsed; the operand then reads that table's A1 cells (and its aggregate
    /// functions) until the operand ends. Upstream keeps the same objects list
    /// for nested operands, which this mirrors: a nested `table(...)` inside
    /// `evaluate(...)` resolves through the same field references.
    pub(super) fn parse_table_ref(&mut self) -> super::field_expr::ExprResult {
        use super::field_expr::ExprError;
        self.skip_ws();
        let rest = std::str::from_utf8(&self.s[self.i..])
            .map_err(|_| ExprError::Invalid("a table marker is not valid UTF-8".into()))?;
        let Some(end) = rest.find(">%") else {
            return Err(ExprError::Invalid(
                "a table reference marker is missing its closing '%>'".into(),
            ));
        };
        let marker = &rest[..end];
        let object_index = if let Some(n) = marker.strip_prefix("%<\\_ObjIdx ") {
            n.trim().parse::<usize>().map_err(|_| {
                ExprError::Invalid(format!(
                    "table(%<\\_ObjIdx …>%) has a non-numeric object index {:?}",
                    n.trim()
                ))
            })?
        } else if marker.starts_with("%<\\_ObjId ") {
            return Err(ExprError::Unresolved(
                "table(%<\\_ObjId N>%) names a raw object handle; the modeled subset resolves \
                 table references only through the field's %<\\_ObjIdx N>% object references"
                    .into(),
            ));
        } else {
            return Err(ExprError::Invalid(format!(
                "table(...) needs a %<\\_ObjIdx N>% object-reference marker, found %<{marker}>%"
            )));
        };
        self.i += end + 2;
        if !self.eat(b')') || !self.eat(b'.') {
            return Err(ExprError::Invalid(
                "table(%<\\_ObjIdx N>%) must be followed by ').' and an evaluate(...) call or a \
                 cell reference"
                    .into(),
            ));
        }
        let Some(tables) = self.ctx.tables else {
            return Err(ExprError::Unresolved(format!(
                "the AcExpr table(%<\\_ObjIdx {object_index}>%) cross-table reference needs a \
                 table object-reference resolver this context does not provide"
            )));
        };
        tables
            .table_ready(self.ctx.object_refs, object_index)
            .map_err(ExprError::Unresolved)?;
        let saved_scope = self.table_scope;
        let saved_host_cells = self.host_cells;
        self.table_scope = Some(object_index);
        self.host_cells = false;
        let evaluate = self
            .s
            .get(self.i..)
            .and_then(|rest| rest.get(..9))
            .is_some_and(|word| word.eq_ignore_ascii_case(b"evaluate("));
        let result = if evaluate {
            self.i += 9;
            self.parse_expr().and_then(|value| {
                if self.eat(b')') {
                    Ok(value)
                } else {
                    Err(ExprError::Invalid(
                        "table(...).evaluate(...) is missing its closing ')'".into(),
                    ))
                }
            })
        } else {
            self.parse_name()
        };
        self.table_scope = saved_scope;
        self.host_cells = saved_host_cells;
        result
    }
}
