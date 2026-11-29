#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn normal_limit_caps_continuous_coalescing_and_reserve_stays_sixteen() {
    let queue = RequestQueue::new();
    // Fill the normal quota with distinct contexts so nothing coalesces; the
    // last entry is a MoveCursor we then try to coalesce onto.
    for i in 0..240u64 {
        queue.submit(ctx(i), move_cursor()).unwrap();
    }
    assert_eq!(queue.outstanding(), 240);
    assert_eq!(queue.completion_count(), 0);
    let next_before = queue.state.borrow().next_id;
    let tail_before = queue.state.borrow().queued.back().map(|entry| entry.id);

    // A coalescing MoveCursor at the normal boundary is rejected atomically:
    // no id, no Superseded completion, unchanged tail.
    assert!(matches!(
        queue.submit(ctx(239), move_cursor()),
        Err(RequestError::QueueFull)
    ));
    assert_eq!(queue.outstanding(), 240);
    assert_eq!(queue.completion_count(), 0, "no superseded completion");
    assert_eq!(queue.state.borrow().next_id, next_before, "no id consumed");
    assert_eq!(
        queue.state.borrow().queued.back().map(|entry| entry.id),
        tail_before,
        "tail unchanged"
    );

    // The four reserved terminal kinds may still use the extra 16 up to 256.
    for _ in 0..16 {
        queue.submit(ctx(0), confirm()).unwrap();
    }
    assert_eq!(queue.outstanding(), 256);
    assert!(matches!(
        queue.submit(ctx(0), pointer_cancel()),
        Err(RequestError::QueueFull)
    ));
    assert_eq!(queue.outstanding(), 256);
}
#[test]
pub(crate) fn execution_guard_blocks_nested_work_and_dropping_records_failure() {
    let queue = RequestQueue::new();
    queue.submit(ctx(0), move_cursor()).unwrap();
    let mut exec = queue.begin().unwrap();
    assert_eq!(exec.id(), RequestId(0));

    // Nested work is refused while the guard is alive.
    assert!(matches!(
        queue.submit(ctx(1), move_cursor()),
        Err(RequestError::Busy)
    ));
    assert!(queue.begin().is_none());
    assert!(exec.take_request().is_some());

    // Dropping without a completion records an explicit invariant failure.
    drop(exec);
    assert_eq!(queue.outstanding(), 1);
    let done = queue.poll_completions(4);
    assert_eq!(done.len(), 1);
    assert!(matches!(
        done[0].result,
        Err(RequestError::Execution(CadError::Invariant(_)))
    ));
}
#[test]
pub(crate) fn unknown_or_non_running_completion_is_refused_without_mutation() {
    let queue = RequestQueue::new();
    queue.submit(ctx(0), move_cursor()).unwrap();
    // Not begun yet: completing the queued id must not fake success.
    assert!(matches!(
        queue.complete(RequestId(0), moved()),
        Err(RequestError::Execution(CadError::Invariant(_)))
    ));
    // An id that was never accepted is likewise refused.
    assert!(matches!(
        queue.complete(RequestId(99), moved()),
        Err(RequestError::Execution(CadError::Invariant(_)))
    ));
    assert_eq!(queue.outstanding(), 1);
    assert_eq!(queue.completion_count(), 0);
    assert_eq!(queue.executing_id(), None);
}
#[test]
pub(crate) fn pump_budget_uses_steps_and_injected_time_without_sleeping() {
    let mut budget = PumpBudget::new();
    for _ in 0..PUMP_STEPS {
        assert!(budget.allow(0.0));
        budget.record();
    }
    assert_eq!(budget.steps(), PUMP_STEPS);
    assert!(budget.is_exhausted(0.0), "step budget stops the pass");

    let mut timed = PumpBudget::with_limits(PUMP_STEPS, PUMP_MILLIS);
    assert!(timed.allow(PUMP_MILLIS - 0.1));
    assert!(!timed.allow(PUMP_MILLIS), "time budget stops the pass");
    timed.record();
    assert_eq!(timed.steps(), 1);
    assert!(timed.allow(PUMP_MILLIS - 0.1));
}
#[test]
pub(crate) fn wake_and_rearm_track_queued_work_only_never_completions() {
    let queue = RequestQueue::new();
    assert!(!queue.pending());
    assert!(!queue.take_wake());

    queue.submit(ctx(0), move_cursor()).unwrap();
    assert!(queue.pending());
    assert!(queue.take_wake(), "queued empty-to-nonempty wakes once");
    assert!(!queue.take_wake(), "the edge is consumed");

    // A submission into an already non-empty queue is not a new edge.
    queue.submit(ctx(1), move_cursor()).unwrap();
    assert!(!queue.take_wake());

    // Run both queued requests: now queued is empty and only completions
    // remain. Completion-only state is neither pending nor a wake source.
    let exec = queue.begin().unwrap();
    exec.complete(moved());
    let exec = queue.begin().unwrap();
    exec.complete(moved());
    assert_eq!(queue.queued(), 0);
    assert_eq!(queue.completion_count(), 2);
    assert!(!queue.pending(), "completions are not executable pending");
    assert!(!queue.take_wake(), "completion never wakes");
    assert!(
        !queue.rearm_wake(),
        "completion-only state must not re-arm the waker"
    );
    assert_eq!(
        queue.outstanding(),
        2,
        "unclaimed completions still hold quota"
    );

    // Queued work can re-arm even with completions present.
    queue.submit(ctx(2), move_cursor()).unwrap();
    assert!(queue.pending());
    assert!(queue.take_wake(), "queued empty-to-nonempty fires again");
    assert!(queue.rearm_wake());
}
#[test]
pub(crate) fn report_pending_is_queued_based_not_outstanding() {
    let queue = RequestQueue::new();
    queue.submit(ctx(0), move_cursor()).unwrap();
    let report = queue.report(0);
    assert_eq!(report.processed, 0);
    assert!(report.pending);

    let exec = queue.begin().unwrap();
    exec.complete(moved());
    assert_eq!(queue.queued(), 0);
    assert_eq!(queue.outstanding(), 1, "completion still holds quota");
    let report = queue.report(1);
    assert_eq!(report.processed, 1);
    assert!(
        !report.pending,
        "queued empty with completions outstanding reports pending=false"
    );
}
