//! Contract tests for `YACR_PROBE_UI_DIALOGS`.
//!
//! They pin the parts an external evidence run depends on and that cannot be
//! checked without a display: the env gate and its parsing, the scheduled
//! timeline, the exact log-line prefixes, and the log bodies built from real
//! `cad_status` reads. Nothing here claims a GUI run happened.

#![allow(unused_imports, unused_macros)]
use std::collections::BTreeSet;

use cad_ui_core::session::{
    CadCommandLogEntry, CadCommandLogKind, CadCommandLogPoint, CadMeasurementEcho, CadSelection,
    CadSelectionRow,
};

use super::super::ui_dialogs_report::{
    command_log_line, decode_payload, flat, measurement_value, selection_detail,
    selection_rows_complete, xid_detail, Evidence,
};
use super::*;

// ---------------------------------------------------------------- env gate ----

mod env_gate_is_off_by_default_and_accepts_only_docu;
mod summary_lists_only_the_parts_that_really_happene;
pub(crate) use env_gate_is_off_by_default_and_accepts_only_docu::{
    command_log_line_carries_the_measurement_echo, command_log_line_carries_the_point_echo,
    command_log_line_shows_dashes_where_an_entry_has_no_echo,
    decode_payload_unquotes_the_eval_callback_payload,
    env_gate_is_off_by_default_and_accepts_only_documented_values,
    hold_seconds_accepts_a_longer_explicit_hold, hold_seconds_defaults_to_thirty,
    hold_seconds_is_floored_so_the_popup_handle_read_and_grab_have_a_window,
    hold_seconds_reports_an_unparseable_value, labels_are_distinct_and_greppable,
    measurement_value_uses_the_chromes_four_decimals, row,
    selection_detail_lists_the_seven_palette_rows,
    selection_detail_marks_an_absent_row_a_mixed_value_and_flattens_whitespace,
    selection_detail_reports_an_empty_selection_honestly, single_line_selection,
    start_seconds_accepts_zero_and_positive_seconds,
    start_seconds_reports_an_unparseable_value_instead_of_hiding_it,
    start_seconds_uses_the_default_when_unset_or_blank, step_lines_all_share_the_driver_prefix,
    timeline_close_follows_the_hold_after_the_options_open,
    timeline_describe_names_every_scheduled_second, timeline_is_strictly_increasing,
    xid_detail_keeps_the_popup_evidence_shape,
};
pub(crate) use summary_lists_only_the_parts_that_really_happene::{
    a_closed_first_popup_read_is_not_a_failure_because_one_retry_is_scheduled,
    a_degraded_run_cannot_read_as_a_pass,
    palette_absence_a_wrong_selection_and_a_null_popup_are_recorded_as_failures,
    summary_lists_only_the_parts_that_really_happened, verified_list,
};
