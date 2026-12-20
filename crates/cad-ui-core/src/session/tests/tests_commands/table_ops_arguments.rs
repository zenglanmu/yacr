//! The post-creation table grammars and `TABLEEXPORT`'s host write half.
//!
//! Two groups:
//!
//! * the **grammars** (`TABLEDIT MERGE|UNMERGE`, `MATCHCELL`, `TABLESTYLE`) are
//!   pure parsers, so they are pinned without a host at all — a malformed line is
//!   refused before IPC and changes nothing;
//! * `TABLEEXPORT <path.csv>` is the **host write**: the session resolves the one
//!   selected table, serializes the grid and asks the resource strategy to write
//!   it, exactly as `HATCHEDIT PATTERNFILE` asks it to read. These tests pin a
//!   real write through the platform carrier, the browser's
//!   `unsupported-runtime: table-export` marker, the "a refusal writes nothing"
//!   rule, and the Viewer gate that runs before any write.

#![allow(unused_imports, unused_macros)]
use super::super::super::*;
use super::super::test_support::*;

use cad_app::AppMode;
use cad_host::HostResources;
use cad_platform::NamedFileError;
use std::path::{Path, PathBuf};

use crate::session::commands::{
    parse_matchcell_argument, parse_tabledit_option_argument, parse_tablestyle_argument,
    tabledit_format_refusal, ARGUMENT_SELECTORS, MATCHCELL_SELECTOR, TABLEDIT_SELECTOR,
    TABLEEXPORT_SELECTOR, TABLESTYLE_SELECTOR,
};
use cad_app::{
    TableCellAddress, TableCellBorderCommand, TableColorValue, TableLineweightValue,
    TableMarginValue, TablePayload, TableStyleCommand, TableStyleEdge, TableStyleRowScope,
};
use cad_domain::{TableCellAlignment, TableCellMargins, TableRowKind};

// ---------------------------------------------------------------------------
// Grammars.
// ---------------------------------------------------------------------------

mod table_cell_format_lock_arguments;
mod tabledit_format_parses_alignment_and_rotation_in;
mod tabledit_merge_and_unmerge_parse_a_1_based_span;
pub(crate) use table_cell_format_lock_arguments::{
    tabledit_format_parses_datatype_unit_and_fmt_to_eol,
    tabledit_format_refuses_unknown_or_repeated_data_format_fields,
    tabledit_lock_and_unlock_parse_the_cell_scope_and_default_all,
};
pub(crate) use tabledit_format_parses_alignment_and_rotation_in::{
    format_border, format_margin, tabledit_format_parses_alignment_and_rotation_in_degrees,
    tabledit_format_parses_the_cell_appearance_fields,
    tabledit_format_parses_the_cell_border_type_and_margins,
    tablestyle_border_accepts_the_explicit_single_state,
    tablestyle_parses_the_row_scoped_appearance_fields,
    tablestyle_refuses_a_bad_row_scope_or_alignment,
    the_border_line_type_is_the_one_named_format_refusal,
};
pub(crate) use tabledit_merge_and_unmerge_parse_a_1_based_span::{
    a_browser_runtime_answers_the_stable_unsupported_marker,
    a_malformed_merge_line_is_not_a_payload, a_table_export_of_a_non_table_is_refused_by_name,
    a_table_export_to_a_missing_directory_is_refused_by_name,
    a_table_export_with_nothing_selected_is_refused_by_name,
    a_table_export_without_a_csv_extension_is_refused_and_writes_nothing,
    a_table_export_writes_the_csv_through_the_host_channel,
    a_viewer_can_export_because_the_drawing_is_not_written,
    a_viewer_cannot_write_table_style_or_match_a_cell, drawing_revision,
    matchcell_needs_a_source_and_at_least_one_destination_pair, select_only_table, session_with,
    session_with_selected_table, tabledit_merge_and_unmerge_parse_a_1_based_span,
    tablestyle_description_takes_the_rest_of_the_line,
    tablestyle_keeps_the_current_name_when_the_line_starts_with_a_field,
    tablestyle_parses_a_name_and_its_fields, tablestyle_refuses_unknown_words_and_bad_values,
    tablestyle_scopes_fields_to_the_row_after_row, temp_dir,
    the_post_creation_table_selectors_are_argument_forms, BrowserFiles, NativeFiles,
};
