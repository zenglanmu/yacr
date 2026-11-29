#![allow(unused_imports, unused_macros)]
use super::*;
use crate::protocol::InteractionOutcome;
use cad_app::interaction::{Modifiers, PointInput, PointerId, PointerKind};
use cad_domain::{DocumentId, Point3, ViewportId};

mod ctx;
mod normal_limit_caps_continuous_coalescing_and_rese;
pub(crate) use ctx::{
    allocate_sync_id_is_busy_while_queued_or_executing,
    allocate_sync_id_uses_the_checked_allocator_without_quota, cancel,
    coalesce_merges_only_adjacent_move_cursor_with_equal_context,
    coalesce_requires_every_context_field_to_match, coalesce_requires_the_same_origin, confirm,
    ctx, id_exhaustion_is_an_explicit_error_without_mutation_or_panic,
    last_usable_id_is_max_minus_one_then_exhausts_atomically, move_cursor, moved,
    outstanding_quota_counts_queued_executing_and_unclaimed_completions, pointer_cancel,
    pointer_up, reserve_admits_each_of_the_four_interrupt_kinds,
    reserve_admits_only_interrupt_requests_and_rejects_at_capacity_atomically,
    submit_with_origin_effects_failed_admission_changes_nothing,
    submit_with_origin_effects_reports_superseded_metadata_and_keeps_completion,
    submit_with_origin_effects_without_coalesce_has_no_superseded, world,
};
pub(crate) use normal_limit_caps_continuous_coalescing_and_rese::{
    execution_guard_blocks_nested_work_and_dropping_records_failure,
    normal_limit_caps_continuous_coalescing_and_reserve_stays_sixteen,
    pump_budget_uses_steps_and_injected_time_without_sleeping,
    report_pending_is_queued_based_not_outstanding,
    unknown_or_non_running_completion_is_refused_without_mutation,
    wake_and_rearm_track_queued_work_only_never_completions,
};
