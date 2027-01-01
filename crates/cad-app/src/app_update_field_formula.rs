//! Table-cell formula (`AcExpr`) resolution for `UPDATEFIELD`.
//!
//! The resolver now lives in the connector's shared
//! `cad_connector_acadrust::field_eval::FieldTableEngine` (module
//! `field_table_ref`), so the same engine serves:
//!
//! * a table cell's own formula cell (`is_formula_cell_row`: the single
//!   `AcExpr` child of a `%<\_FldIdx 0>%` template) — the referenced formula
//!   cell contributes its full-precision result, a plain numeric cell its
//!   parsed number (upstream `cell_value`; anything else is `Blank`), a
//!   non-formula field row is `Unresolved`;
//! * a cross-table `table(%<\_ObjIdx n>%).evaluate(...)` operand — the formula
//!   field's resolved `object_refs` name the imported target `TABLE`, whose
//!   cells (plain numbers or formula cells) are read through the same engine;
//! * cycle detection across tables: the visiting set is keyed by
//!   `(table entity, row, column)`, so A↔B cycles resolve to
//!   `Unresolved("circular cell reference")` instead of recursing.
//!
//! Missing target tables, non-TABLE targets, out-of-grid cells and markers with
//! no resolved object reference stay named unresolved sources (the caller keeps
//! the cached text and reports `updatefield.not_evaluated`); nothing is guessed.
//!
//! `UPDATEFIELD` constructs one engine per run over the drawing database, so
//! the memo and the visiting set are shared by every selected host and every
//! cross-table operand, and a target formula cell is recomputed at most once.

pub(super) use cad_connector_acadrust::field_eval::FieldTableEngine as TableFormulas;
