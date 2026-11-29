//! Contract tests for the React Linux host platform contracts.
//!
//! Split out of `platform.rs` to keep every code file under the repository's
//! 1000-line ceiling. No GUI: choosers are dependency-injected and the atomic
//! write runs against real temp directories.

#![allow(unused_imports, unused_macros)]
use super::*;
use std::time::Duration;

mod tests_temp_path;
mod tests_write_atomic_writes_exact_bytes_and_leaves_no_te;
pub(crate) use tests_temp_path::{
    blocking_chooser, blocking_save_chooser, cancelled_chooser_is_a_cancel_not_a_success,
    cancelled_open, cancelled_save_is_a_cancel_with_the_save_purpose,
    consumed_terminal_does_not_unlock_a_new_pending_open,
    dxf_save_chooser_returns_the_chosen_target, failed_chooser_reports_its_localized_reason,
    failed_save_reports_the_chooser_reason, files_with, files_with_save,
    labels_come_from_the_i18n_catalogue, missing_target_is_rejected_while_an_open_is_pending,
    missing_target_reports_an_error_event, open_is_rejected_while_a_save_is_in_flight,
    opened_target_reads_real_bytes, plot_save_chooser_returns_the_chosen_target,
    recording_save_path, save_labels_come_from_the_i18n_catalogue,
    save_without_an_injected_chooser_fails_explicitly,
    second_open_is_rejected_until_the_queued_result_is_polled,
    second_save_is_rejected_while_one_is_in_flight, temp_leftovers, temp_path,
    terminal_slot_capacity_is_bounded_to_one, wait_event, SaveCall,
};
pub(crate) use tests_write_atomic_writes_exact_bytes_and_leaves_no_te::{
    config_absent_unreadable_and_persist_roundtrip,
    export_over_an_existing_file_keeps_the_previous_bytes_in_a_bak,
    non_persistent_store_refuses_persistence_explicitly, open_chooser_globs_cover_the_importer_set,
    surface_metrics_set_and_clear, the_previous_file_is_kept_as_a_backup_before_the_replacement,
    the_recent_location_is_the_parent_directory_and_feeds_the_chooser,
    wgpu_backend_preference_reads_the_durable_store,
    write_atomic_into_a_missing_directory_is_an_explicit_error,
    write_atomic_writes_exact_bytes_and_leaves_no_temp_file,
};
