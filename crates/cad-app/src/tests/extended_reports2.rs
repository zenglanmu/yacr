//! Wave 2 read-only report contracts: `SYSVARMONITOR`, `SYSVDLG`, `VTOPTIONS`,
//! `ALIASEDIT`, `WHOHAS`, `ACADINFO`, `PTYPE`, `SCALELISTEDIT`.
//!
//! Every handler is a pure read: no transaction, no revision bump, no undo step
//! and no `ChangeSet`. Each test also pins the diagnostics that name the missing
//! sources, so a report can never silently invent a value.

#![allow(unused_imports, unused_macros)]
use super::*;

mod execute;
mod vtopitions_declares_view_transitions_are_not_tra;
pub(crate) use execute::{
    count_code, diagnostic, execute, revision, sysvar_dialog_applies_header_and_session_values,
    sysvar_dialog_lists_every_exposed_variable_and_marks_the_rest_not_tracked,
    sysvar_dialog_reads_one_variable_and_refuses_an_unknown_name,
    sysvar_dialog_refuses_a_viewer_apply_and_model_space_cvport,
    sysvar_dialog_rejects_the_whole_apply_before_any_write,
    sysvar_dialog_restores_header_values_in_one_revision,
    sysvarmonitor_adds_lists_and_reports_a_real_change,
    sysvarmonitor_refuses_an_unknown_variable_by_name,
};
pub(crate) use vtopitions_declares_view_transitions_are_not_tra::{
    a_report_payload_is_refused_and_changes_nothing,
    acadinfo_file_snapshot_is_versioned_and_reads_the_live_document,
    acadinfo_reports_real_product_and_document_counts_only,
    aliasedit_lists_every_canonical_alias_row_without_editing,
    ptype_reports_the_point_display_style_read_only,
    scalelistedit_reports_the_page_and_the_real_write_grammar,
    vtopitions_declares_view_transitions_are_not_tracked, whohas_reports_a_single_document_build,
};
