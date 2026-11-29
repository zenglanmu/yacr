#![allow(unused_imports, unused_macros)]
use super::*;

// --- P4: origin dispatch, API routing and bounded event trace ----------------

mod api_commit_is_one_transaction_and_the_entities_e;
mod dispatch_external_with_origin_preflight_rejects;
pub(crate) use api_commit_is_one_transaction_and_the_entities_e::{
    api_commit_is_one_transaction_and_the_entities_event_shares_the_change_arc,
    coalesced_superseded_finishes_at_submit_without_polling_completions,
    failed_api_write_emits_no_entity_event_and_keeps_the_revision,
    public_command_emits_a_real_command_lifecycle, stale_queued_request_publishes_only_a_finished,
    subscriptions_watermark_and_unknown_ids_are_real,
    sync_and_queued_requests_allocate_distinct_ids_and_rejects_leak_no_permit,
};
pub(crate) use dispatch_external_with_origin_preflight_rejects::{
    confirm_surfaces_its_trace_changeset_as_an_entities_event_sharing_the_arc,
    dispatch_external_with_origin_preflight_rejects_without_action_or_id,
    dispatch_external_with_origin_runs_a_real_traced_switch_backend,
};
