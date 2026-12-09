#![allow(unused_imports, unused_macros)]
use super::*;

mod ring;
pub(crate) use ring::{
    envelope, events_are_shared_by_arc_across_subscribers,
    exhausted_ring_delivers_committed_events_then_reports_at_the_tail,
    exhausted_ring_drains_lag_then_retained_events,
    final_batch_is_delivered_with_real_sequences_before_exhaustion,
    limit_zero_does_not_misreport_exhaustion_for_unread_events,
    poll_respects_limit_and_capacity_overwrites_oldest, publish_one,
    reserved_permits_never_oversell_and_release_unused,
    ring_lag_advances_cursor_to_oldest_then_delivers_real_events,
    sequence_exhaustion_is_permanent_and_poll_reports_it_at_the_tail,
    single_last_finished_event_is_delivered_before_exhaustion,
    subscribe_caps_at_thirty_two_and_unsubscribe_frees_a_slot,
    unknown_subscription_ids_are_explicit_errors, watermark_reports_oldest_tail_and_capacity,
};
mod admission;
pub(crate) use admission::{
    new_admission_refused_at_capacity_but_existing_permits_still_publish,
    publish_batch_rejects_atomically_without_partial_commit,
    reservation_cannot_exceed_sequence_headroom,
    trace_permit_cannot_publish_beyond_its_reservation,
};
