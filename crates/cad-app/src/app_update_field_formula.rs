//! Table-cell formula (`AcExpr`) resolution for `UPDATEFIELD`.
//!
//! A table cell's field row is a formula cell when its template is exactly
//! `%<\_FldIdx 0>%` and its single child is an `AcExpr` field — the same rule
//! acadrust 0.7.0's `cell_value` applies when another formula references the
//! cell. A referencing cell contributes:
//!
//! * its full-precision formula result when it is a formula cell (evaluated
//!   recursively, so a formula that references a later cell still sees the
//!   recomputed value);
//! * its parsed number when it is a plain cell (an integer or float text, as
//!   upstream `cell_value`; anything else is blank: skipped in a range and
//!   invalid as a direct operand);
//! * `Unresolved` when it holds any other field row (upstream `CellNum::Unknown`)
//!   or its formula cannot be evaluated. A formula cell that is already being
//!   evaluated (a circular reference) resolves to `Unresolved("circular cell
//!   reference")`, so the caller keeps the cached text and reports
//!   `updatefield.not_evaluated` with that reason.
//!
//! Cross-table references (`table(%<\_ObjIdx n>%).evaluate(...)`) are outside
//! the modeled subset: a `FieldRow` carries no object handles. A formula cell
//! in another table is simply not visible from the host table here.

use cad_connector_acadrust::field_eval::{
    evaluate_ac_expr, AcExprCell, AcExprContext, AcExprFailure, FieldEvalSource,
};
use cad_db::DocumentMetadata;
use cad_domain::{FieldRow, TableGeometry};
use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};

/// Whether `row` is a table formula cell: the single `AcExpr` child of a
/// `%<\_FldIdx 0>%` template (acadrust `cell_value`'s formula-cell rule).
pub(super) fn is_formula_cell_row(row: &FieldRow) -> bool {
    row.template.trim() == "%<\\_FldIdx 0>%"
        && row.fields.len() == 1
        && row.fields[0].evaluator == "AcExpr"
}

/// Memoized cell resolution for one selected `TABLE` during one `UPDATEFIELD`.
///
/// `memo` holds every cell value a formula asked for; `visiting` holds the
/// formula cells currently on the recursion stack so a cycle resolves to
/// `Unresolved` instead of recursing forever. Interior mutability lets the
/// connector's immutable cell resolver recurse without borrowing the table
/// state mutably.
pub(super) struct TableFormulas<'a, 's> {
    table: &'a TableGeometry,
    rows: &'a BTreeMap<(usize, usize), FieldRow>,
    metadata: &'a DocumentMetadata,
    now_julian: f64,
    source: &'a FieldEvalSource<'s>,
    memo: RefCell<BTreeMap<(usize, usize), AcExprCell>>,
    visiting: RefCell<BTreeSet<(usize, usize)>>,
}

impl<'a, 's> TableFormulas<'a, 's> {
    pub(super) fn new(
        table: &'a TableGeometry,
        rows: &'a BTreeMap<(usize, usize), FieldRow>,
        metadata: &'a DocumentMetadata,
        now_julian: f64,
        source: &'a FieldEvalSource<'s>,
    ) -> Self {
        Self {
            table,
            rows,
            metadata,
            now_julian,
            source,
            memo: RefCell::new(BTreeMap::new()),
            visiting: RefCell::new(BTreeSet::new()),
        }
    }

    /// The value an A1 cell reference in `(column, row)` reads.
    pub(super) fn cell_value(&self, column: usize, row: usize) -> AcExprCell {
        // The host map (and every memo/visiting key) is indexed `(row, column)`;
        // an A1 cell reference arrives as `(column, row)`.
        let key = (row, column);
        if let Some(value) = self.memo.borrow().get(&key) {
            return value.clone();
        }
        let value = match self.rows.get(&key) {
            None => self.plain_cell_value(column, row),
            Some(cell_row) if is_formula_cell_row(cell_row) => {
                if !self.visiting.borrow_mut().insert(key) {
                    return AcExprCell::Unresolved("circular cell reference".into());
                }
                let result = {
                    // A referenced formula cell is evaluated without its own
                    // row context (upstream `cell_value` passes `ctx: None`), so
                    // a `%<\_FldIdx N>%` operand inside it — including one naming
                    // the formula's modeled nested children — is unresolved.
                    // The cell itself still evaluates its own nested children
                    // when `UPDATEFIELD` reaches it as a host.
                    let children: [Option<String>; 1] = [None];
                    let resolver = |c: usize, r: usize| self.cell_value(c, r);
                    let context = AcExprContext {
                        children: &children,
                        self_index: Some(0),
                        in_table: true,
                        cell: Some(&resolver as &dyn Fn(usize, usize) -> AcExprCell),
                        nested: &[],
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
        };
        self.memo.borrow_mut().insert(key, value.clone());
        value
    }

    /// A cell without a field row: an integer then float parse of its trimmed
    /// text (upstream `cell_value`'s plain-cell branch); anything else is blank.
    fn plain_cell_value(&self, column: usize, row: usize) -> AcExprCell {
        let Some(cell) = self.table.cell(row, column) else {
            return AcExprCell::Blank;
        };
        let text = cell.text.trim();
        if let Ok(n) = text.parse::<i32>() {
            return AcExprCell::Number(n as f64);
        }
        match text.parse::<f64>() {
            Ok(n) => AcExprCell::Number(n),
            Err(_) => AcExprCell::Blank,
        }
    }
}
