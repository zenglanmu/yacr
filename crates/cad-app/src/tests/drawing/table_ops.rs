//! `TABLEDIT MERGE|UNMERGE`, `MATCHCELL` and `TABLESTYLE` contracts.
//!
//! All three are the pre-selection table writes: exactly one directly
//! addressable table, one transaction / one undo step, and every named refusal
//! happens before the transaction (no revision, no undo entry, no stored change).
//! The style write is the one that must also reach the cells that inherit the
//! style, which is what makes `TABLESTYLE` a real style table rather than a
//! relabelling.

#![allow(unused_imports, unused_macros)]
use super::*;
use cad_history::History;

use cad_domain::{
    TableCellBorders, TableCellGeometry, TableColumnGeometry, TableFrame, TableGeometry,
    TableParts, TableRowGeometry,
};

use crate::app_drawing::table_payload::{
    TableCellAddress, TablePayload, TableRowStyleCommand, TableStyleCommand, TableStyleEdge,
    TableStyleRowScope,
};
use crate::command_payload::TableCreateCommand;

mod tablestyle_reports_without_writing_and_writes_th;
mod undo_depth;
pub(crate) use tablestyle_reports_without_writing_and_writes_th::{
    a_tabledit_format_refusal_writes_nothing, a_tablestyle_refusal_writes_nothing,
    a_tablestyle_row_scope_writes_only_that_row_value_set,
    tabledit_format_sets_alignment_and_rotation_in_one_undo_step,
    tablestyle_reports_without_writing_and_writes_the_style_once,
    the_post_creation_table_commands_need_one_selected_table,
};
pub(crate) use undo_depth::{
    a_merge_refusal_writes_nothing, a_table_edit_payload_on_the_wrong_command_is_refused, address,
    assert_no_write, cell_parts, create_table,
    matchcell_copies_the_source_cell_style_to_every_target_in_one_step,
    matchcell_refuses_a_missing_target_or_an_out_of_range_cell, plain_cell, stored_table_of,
    table_with_explicit_cell_app, tabledit_merge_is_one_undo_step_and_unmerge_reverses_it,
    tabledit_style_assigns_the_snapshot_through_the_same_write, undo_depth,
};
