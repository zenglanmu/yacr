//! `TABLE` / `-TABLE` creation and `TABLEDIT` cell-text editing contracts.
//!
//! Creation builds one real empty table through the shared create funnel (active
//! layer, model space, one transaction / one undo step) and exports/re-imports as
//! an `ACAD_TABLE`. `TABLEDIT` is the pre-selection 1-based cell-text edit: one
//! transaction / one undo step, an identical string is a no-op, and every named
//! refusal writes nothing.

#![allow(unused_imports, unused_macros)]
use super::*;
use cad_history::History;

use crate::command_payload::{TableCreateCommand, TableEditCommand};
use cad_connector_acadrust::export::{
    export, AcisVersion, DxfTarget, ExportFormat, ExportLimits, ExportRequest, ExportSpace,
};
use cad_connector_acadrust::{AcadrustImporter, ImportLimits, ImportRequest, Importer};

mod row_column;
mod tabledit_sets_one_cell_with_spaces_in_one_undo_s;
mod undo_depth;
pub(crate) use tabledit_sets_one_cell_with_spaces_in_one_undo_s::{
    tabledit_refusals_write_nothing, tabledit_sets_one_cell_with_spaces_in_one_undo_step,
    tabledit_with_the_same_text_is_a_no_op, tabledit_without_text_clears_the_cell,
};
pub(crate) use undo_depth::{
    a_created_table_exports_and_reimports_with_the_same_sizes, assert_no_write, create_payload,
    create_table, dash_table_uses_the_dash_diagnostic_code, edit_payload, stored_table_of,
    table_create_builds_the_exact_grid_in_one_undo_step, table_create_refusals_write_nothing,
    undo_depth,
};
