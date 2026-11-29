#![allow(unused_imports, unused_macros)]
use super::*;

// --- P3 bounded request queue contracts -------------------------------------

mod pump_step_budget_bounds_a_pass_with_a_controlled;
mod queue_completes_a_submitted_request_and_wakes_on;
pub(crate) use pump_step_budget_bounds_a_pass_with_a_controlled::{
    clock_and_business_callbacks_reenter_as_busy_without_panicking,
    pump_refuses_non_finite_or_negative_clock_samples,
    pump_rejects_a_backwards_clock_after_preserving_completed_work,
    pump_step_budget_bounds_a_pass_with_a_controlled_clock,
    pump_time_budget_spans_requests_not_a_single_request,
    pump_without_a_clock_needs_no_clock_when_idle_and_refuses_pending,
    set_request_clock_refuses_an_invalid_first_sample_without_installing,
    waker_runs_with_borrows_released_and_rearms_only_while_queued,
};
pub(crate) use queue_completes_a_submitted_request_and_wakes_on::{
    a_direct_stale_pointer_up_clears_pointer_life, config_write_is_busy_while_queue_pending,
    dispatch_is_busy_while_queued_but_not_for_completions_only,
    document_replacement_makes_a_queued_request_stale,
    ordinary_edit_does_not_make_a_queued_command_stale,
    queue_completes_a_submitted_request_and_wakes_once,
    stale_pointer_up_clears_pointer_life_without_navigating,
    submit_rejects_gesture_commands_without_allocating, tick_does_not_implicitly_pump_the_queue,
    tool_metrics_and_config_staleness_are_checked,
};
