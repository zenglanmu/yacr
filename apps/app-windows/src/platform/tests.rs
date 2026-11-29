//! Contract tests for the Windows host file/platform seams.
//!
//! Split out of `platform.rs` to keep every code file under the repository's
//! 1000-line ceiling. No GUI: choosers are dependency-injected and the atomic
//! write runs against real temp directories, so these run on the development
//! host even though the crate's Win32 host layer is Windows-only.

#![allow(unused_imports, unused_macros)]
use super::*;
use std::time::Duration;

mod tests_a_failed_save_reports_the_reason_and_writes_noth;
mod tests_temp_path;
pub(crate) use tests_a_failed_save_reports_the_reason_and_writes_noth::{
    a_failed_save_reports_the_reason_and_writes_nothing,
    a_failed_write_leaves_the_target_untouched,
    a_save_without_a_chooser_fails_explicitly_instead_of_inventing_a_path,
    write_atomic_keeps_the_previous_bytes_in_a_bak_and_replaces_the_target,
};
pub(crate) use tests_temp_path::{
    a_cancelled_save_reports_cancelled_and_writes_nothing, blocking_chooser,
    cancelled_chooser_is_a_cancel_not_a_success, cancelled_open,
    config_absent_unreadable_and_persist_roundtrip,
    consumed_terminal_does_not_unlock_a_new_pending_open,
    failed_chooser_reports_its_localized_reason, files_with, files_with_save, fresh_dir,
    labels_come_from_the_i18n_catalogue, missing_target_reports_an_error_event,
    non_persistent_store_refuses_persistence_explicitly, open_filter_spec_lists_the_importer_set,
    opened_target_reads_real_bytes, recording_save_path,
    save_ymodel_prefills_the_default_name_and_offers_only_ymodel,
    second_open_is_rejected_until_the_queued_result_is_polled,
    set_source_is_bookkeeping_since_overwriting_is_allowed, surface_metrics_set_and_clear,
    temp_leftovers, temp_path, terminal_slot_capacity_is_bounded_to_one, wait_event,
    wgpu_backend_preference_reads_the_durable_store, SaveCall,
};
