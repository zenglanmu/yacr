#![allow(unused_imports, unused_macros)]
use super::*;

// --- P3 gate remediation: public sync guard / config stale / epoch ordering ---

mod public_command_and_execute_are_busy_while_queued;
mod sync_drain_open_and_external_open_share_the_term;
pub(crate) use public_command_and_execute_are_busy_while_queued::{
    async_publish_advances_the_epoch_even_when_post_steps_fail,
    coordinate_requests_with_an_old_config_revision_are_stale,
    deliver_external_open_async_returns_unit_and_marks_loading,
    deliver_external_open_failure_does_not_publish_or_advance_epoch,
    deliver_external_open_is_busy_during_active_work,
    deliver_external_open_replaces_and_stales_old_queued_requests,
    external_open_ends_a_pending_picker_and_reports_opened_terminal,
    external_open_failure_reports_a_failed_terminal, failed_open_does_not_advance_the_epoch,
    public_command_and_execute_are_busy_while_queued_without_side_effects,
    same_document_id_replacement_still_advances_the_epoch,
    sync_service_callback_reentry_is_busy_without_panicking,
    with_sync_request_is_busy_while_queued_without_side_effects,
    with_sync_request_runs_the_action_under_the_guard_without_probe_side_effects,
};
pub(crate) use sync_drain_open_and_external_open_share_the_term::{
    new_sync_terminal_is_not_masked_by_an_ineligible_old_async_terminal,
    old_async_terminal_does_not_mask_a_new_open_attempt,
    sync_drain_open_and_external_open_share_the_terminal_snapshot,
    worker_running_snapshot_wins_over_any_sync_terminal,
};
