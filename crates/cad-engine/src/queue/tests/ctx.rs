#![allow(unused_imports, unused_macros)]
use super::*;

pub(crate) fn ctx(config_revision: u64) -> RequestContext {
    RequestContext {
        document: DocumentId(0),
        document_generation: 0,
        viewport: ViewportId(0),
        tool_generation: Some(1),
        metrics_revision: Some(1),
        config_revision,
    }
}
pub(crate) fn world() -> PointInput {
    PointInput::World(Point3 {
        x: 0.0,
        y: 0.0,
        z: 0.0,
    })
}
pub(crate) fn move_cursor() -> EngineRequest {
    EngineRequest::Interaction(InteractionRequest::MoveCursor(world()))
}
pub(crate) fn confirm() -> EngineRequest {
    EngineRequest::Interaction(InteractionRequest::Confirm)
}
pub(crate) fn pointer_up() -> EngineRequest {
    EngineRequest::Interaction(InteractionRequest::Pointer {
        id: PointerId(0),
        kind: PointerKind::Mouse,
        phase: PointerPhase::Up,
        button: None,
        position: world(),
        modifiers: Modifiers::default(),
    })
}
pub(crate) fn cancel() -> EngineRequest {
    EngineRequest::Interaction(InteractionRequest::Cancel)
}
pub(crate) fn pointer_cancel() -> EngineRequest {
    EngineRequest::Interaction(InteractionRequest::Pointer {
        id: PointerId(0),
        kind: PointerKind::Mouse,
        phase: PointerPhase::Cancel,
        button: None,
        position: world(),
        modifiers: Modifiers::default(),
    })
}
pub(crate) fn moved() -> Result<RequestResult, RequestError> {
    Ok(RequestResult::Interaction(InteractionOutcome::CursorMoved))
}
#[test]
pub(crate) fn outstanding_quota_counts_queued_executing_and_unclaimed_completions() {
    let queue = RequestQueue::new();
    assert_eq!(queue.outstanding(), 0);
    queue.submit(ctx(0), move_cursor()).unwrap();
    assert_eq!(queue.outstanding(), 1);

    let mut exec = queue.begin().unwrap();
    assert_eq!(queue.outstanding(), 1, "executing still occupies quota");
    assert!(exec.take_request().is_some());
    exec.complete(moved());
    assert_eq!(
        queue.outstanding(),
        1,
        "unclaimed completion occupies quota"
    );

    let done = queue.poll_completions(1);
    assert_eq!(done.len(), 1);
    assert_eq!(queue.outstanding(), 0, "polling frees quota");
}
#[test]
pub(crate) fn reserve_admits_only_interrupt_requests_and_rejects_at_capacity_atomically() {
    let queue = RequestQueue::with_limits(4, 3);
    assert_eq!(
        queue.submit(ctx(0), move_cursor()).unwrap().id,
        RequestId(0)
    );
    assert_eq!(
        queue.submit(ctx(1), move_cursor()).unwrap().id,
        RequestId(1)
    );
    assert_eq!(
        queue.submit(ctx(2), move_cursor()).unwrap().id,
        RequestId(2)
    );
    assert_eq!(queue.outstanding(), 3);

    // Normal quota exhausted: a normal request is rejected with no mutation.
    assert!(matches!(
        queue.submit(ctx(3), move_cursor()),
        Err(RequestError::QueueFull)
    ));
    assert_eq!(queue.queued(), 3, "rejection must not mutate state");

    // Reserve admits interrupt/close-out interactions.
    assert_eq!(queue.submit(ctx(3), confirm()).unwrap().id, RequestId(3));
    assert_eq!(queue.outstanding(), 4);

    // Absolute capacity: every reserve kind is refused too.
    for request in [confirm(), cancel(), pointer_up(), pointer_cancel()] {
        assert!(
            matches!(queue.submit(ctx(4), request), Err(RequestError::QueueFull)),
            "reserve must not exceed absolute capacity"
        );
    }
    assert_eq!(queue.outstanding(), 4);

    // Rejections never consumed an identity: free two slots, then the next
    // accepted normal request gets the id that the rejections did not take.
    let exec = queue.begin().unwrap();
    exec.complete(moved());
    queue.poll_completions(8);
    let exec = queue.begin().unwrap();
    exec.complete(moved());
    queue.poll_completions(8);
    assert_eq!(queue.outstanding(), 2);
    assert_eq!(
        queue.submit(ctx(9), move_cursor()).unwrap().id,
        RequestId(4),
        "rejected submissions must not advance the id counter"
    );
}
#[test]
pub(crate) fn reserve_admits_each_of_the_four_interrupt_kinds() {
    // Confirm, InteractionRequest::Cancel, Pointer Up and Pointer Cancel are
    // four distinct kinds; all four may use the reserved quota.
    for request in [confirm(), cancel(), pointer_up(), pointer_cancel()] {
        let queue = RequestQueue::with_limits(4, 3);
        queue.submit(ctx(0), move_cursor()).unwrap();
        queue.submit(ctx(1), move_cursor()).unwrap();
        queue.submit(ctx(2), move_cursor()).unwrap();
        assert_eq!(queue.outstanding(), 3);
        // A normal request is refused at the normal boundary...
        assert!(matches!(
            queue.submit(ctx(3), move_cursor()),
            Err(RequestError::QueueFull)
        ));
        // ...but the reserved interrupt kind is admitted into reserve.
        assert!(queue.submit(ctx(3), request).is_ok());
        assert_eq!(queue.outstanding(), 4);
    }
}
#[test]
pub(crate) fn id_exhaustion_is_an_explicit_error_without_mutation_or_panic() {
    let queue = RequestQueue::new();
    // Private test-only access: force the counter to the exhausted sentinel.
    queue.state.borrow_mut().next_id = u64::MAX;
    assert!(matches!(
        queue.submit(ctx(0), move_cursor()),
        Err(RequestError::Execution(CadError::Invariant(reason)))
            if reason.contains("id space exhausted")
    ));
    // Rejection is atomic: no id, queue, completion, wake or counter change.
    assert_eq!(queue.state.borrow().next_id, u64::MAX);
    assert_eq!(queue.outstanding(), 0);
    assert_eq!(queue.queued(), 0);
    assert_eq!(queue.completion_count(), 0);
    assert!(!queue.pending());
    assert!(!queue.take_wake());
}
#[test]
pub(crate) fn last_usable_id_is_max_minus_one_then_exhausts_atomically() {
    let queue = RequestQueue::new();
    queue.state.borrow_mut().next_id = u64::MAX - 1;
    assert_eq!(
        queue.submit(ctx(0), move_cursor()).unwrap().id,
        RequestId(u64::MAX - 1)
    );
    assert_eq!(queue.state.borrow().next_id, u64::MAX);

    // The next allocation is refused atomically rather than wrapping.
    assert!(matches!(
        queue.submit(ctx(1), move_cursor()),
        Err(RequestError::Execution(CadError::Invariant(_)))
    ));
    assert_eq!(queue.state.borrow().next_id, u64::MAX);
    assert_eq!(queue.queued(), 1, "the refused request was not admitted");
}
#[test]
pub(crate) fn coalesce_merges_only_adjacent_move_cursor_with_equal_context() {
    let queue = RequestQueue::new();
    assert_eq!(
        queue.submit(ctx(0), move_cursor()).unwrap().id,
        RequestId(0)
    );
    // Identical full context and adjacent tail: coalesce to the new id.
    assert_eq!(
        queue.submit(ctx(0), move_cursor()).unwrap().id,
        RequestId(1)
    );
    assert_eq!(queue.queued(), 1);
    assert_eq!(queue.outstanding(), 2, "superseded completion holds quota");

    let done = queue.poll_completions(8);
    assert_eq!(done.len(), 1);
    assert_eq!(done[0].id, RequestId(0));
    assert!(matches!(
        done[0].result,
        Err(RequestError::Superseded { by }) if by == RequestId(1)
    ));

    // A different context prevents coalescing.
    assert_eq!(
        queue.submit(ctx(1), move_cursor()).unwrap().id,
        RequestId(2)
    );
    assert_eq!(
        queue.submit(ctx(2), move_cursor()).unwrap().id,
        RequestId(3)
    );
    assert_eq!(queue.queued(), 3);

    // A non-MoveCursor tail prevents coalescing even with equal context.
    assert_eq!(queue.submit(ctx(3), confirm()).unwrap().id, RequestId(4));
    assert_eq!(
        queue.submit(ctx(2), move_cursor()).unwrap().id,
        RequestId(5)
    );
    assert_eq!(queue.queued(), 5);
    assert_eq!(queue.completion_count(), 0);
}
#[test]
pub(crate) fn allocate_sync_id_uses_the_checked_allocator_without_quota() {
    let queue = RequestQueue::new();
    assert_eq!(queue.allocate_sync_id().unwrap(), RequestId(0));
    assert_eq!(queue.allocate_sync_id().unwrap(), RequestId(1));
    // No quota, no completion, no pending work, no wake.
    assert_eq!(queue.outstanding(), 0);
    assert_eq!(queue.completion_count(), 0);
    assert!(!queue.pending());
    assert!(!queue.take_wake());
    // Sync ids share the allocator with queued submissions.
    assert_eq!(
        queue.submit(ctx(0), move_cursor()).unwrap().id,
        RequestId(2)
    );
}
#[test]
pub(crate) fn allocate_sync_id_is_busy_while_queued_or_executing() {
    let queue = RequestQueue::new();
    queue.submit(ctx(0), move_cursor()).unwrap();
    assert!(matches!(queue.allocate_sync_id(), Err(RequestError::Busy)));
    let exec = queue.begin().unwrap();
    assert!(matches!(queue.allocate_sync_id(), Err(RequestError::Busy)));
    exec.complete(moved());
    // An unclaimed completion alone does not block sync id allocation.
    assert_eq!(queue.allocate_sync_id().unwrap(), RequestId(1));
    assert_eq!(queue.outstanding(), 1, "the completion still holds quota");
}
#[test]
pub(crate) fn coalesce_requires_the_same_origin() {
    let queue = RequestQueue::new();
    assert_eq!(
        queue
            .submit_with_origin(RequestOrigin::Ui, ctx(0), move_cursor())
            .unwrap()
            .id,
        RequestId(0)
    );
    // Same context but a different origin must not merge.
    queue
        .submit_with_origin(RequestOrigin::Api, ctx(0), move_cursor())
        .unwrap();
    assert_eq!(queue.queued(), 2);
    assert_eq!(queue.completion_count(), 0);
}
#[test]
pub(crate) fn submit_with_origin_effects_reports_superseded_metadata_and_keeps_completion() {
    let queue = RequestQueue::new();
    let first = queue
        .submit_with_origin_effects(RequestOrigin::Ui, ctx(0), move_cursor())
        .unwrap();
    assert!(first.superseded.is_none());
    // A different origin must not coalesce.
    let second = queue
        .submit_with_origin_effects(RequestOrigin::Api, ctx(0), move_cursor())
        .unwrap();
    assert!(second.superseded.is_none());
    assert_eq!(queue.queued(), 2);

    // Same context and origin as the tail: coalesce reports the displaced
    // request's metadata with its original context and origin.
    let third = queue
        .submit_with_origin_effects(RequestOrigin::Api, ctx(0), move_cursor())
        .unwrap();
    let displaced = third
        .superseded
        .expect("coalesce reports the displaced request");
    assert_eq!(displaced.id, second.receipt.id);
    assert_eq!(displaced.by, third.receipt.id);
    assert_eq!(displaced.context, ctx(0));
    assert_eq!(displaced.origin, RequestOrigin::Api);

    // The displaced request's Superseded completion is still queued,
    // unclaimed, and counted against quota (never stolen by this call).
    assert_eq!(queue.queued(), 2, "the new request replaced the tail");
    assert_eq!(queue.completion_count(), 1);
    assert_eq!(queue.outstanding(), 3);
    let done = queue.poll_completions(8);
    assert_eq!(done.len(), 1);
    assert_eq!(done[0].id, displaced.id);
    assert!(matches!(
        done[0].result,
        Err(RequestError::Superseded { by }) if by == third.receipt.id
    ));
}
#[test]
pub(crate) fn submit_with_origin_effects_without_coalesce_has_no_superseded() {
    let queue = RequestQueue::new();
    let effects = queue
        .submit_with_origin_effects(RequestOrigin::Platform, ctx(0), move_cursor())
        .unwrap();
    assert!(effects.superseded.is_none());
    assert_eq!(effects.receipt.id, RequestId(0));
    assert_eq!(queue.completion_count(), 0);
    // The plain `submit_with_origin` shorthand returns the same receipt.
    let receipt = queue
        .submit_with_origin(RequestOrigin::Platform, ctx(1), move_cursor())
        .unwrap();
    assert_eq!(receipt.id, RequestId(1));
}
#[test]
pub(crate) fn submit_with_origin_effects_failed_admission_changes_nothing() {
    let queue = RequestQueue::with_limits(2, 1);
    queue.submit(ctx(0), move_cursor()).unwrap(); // id 0 fills the normal limit
    let next_before = queue.state.borrow().next_id;
    let tail_before = queue.state.borrow().queued.back().map(|entry| entry.id);
    let outstanding_before = queue.outstanding();

    // A coalesce-candidate submission at the normal boundary is rejected
    // atomically: no effects, no id, no tail mutation, no completion.
    assert!(matches!(
        queue.submit_with_origin_effects(RequestOrigin::Ui, ctx(0), move_cursor()),
        Err(RequestError::QueueFull)
    ));
    assert_eq!(queue.state.borrow().next_id, next_before);
    assert_eq!(
        queue.state.borrow().queued.back().map(|entry| entry.id),
        tail_before
    );
    assert_eq!(queue.outstanding(), outstanding_before);
    assert_eq!(queue.completion_count(), 0);
}
#[test]
pub(crate) fn coalesce_requires_every_context_field_to_match() {
    let base = ctx(0);
    // Each single-field change must break coalescing.
    let mut variants = Vec::new();
    let mut c = base;
    c.document = DocumentId(1);
    variants.push(c);
    let mut c = base;
    c.document_generation = 1;
    variants.push(c);
    let mut c = base;
    c.viewport = ViewportId(1);
    variants.push(c);
    let mut c = base;
    c.tool_generation = Some(2);
    variants.push(c);
    let mut c = base;
    c.metrics_revision = Some(2);
    variants.push(c);
    let mut c = base;
    c.config_revision = 1;
    variants.push(c);
    assert_eq!(variants.len(), 6, "every context field is covered");

    for changed in variants {
        let queue = RequestQueue::new();
        queue.submit(base, move_cursor()).unwrap();
        queue.submit(changed, move_cursor()).unwrap();
        assert_eq!(
            queue.queued(),
            2,
            "a changed context field must prevent coalescing"
        );
        assert_eq!(queue.completion_count(), 0);
    }

    // Identical full context does coalesce.
    let queue = RequestQueue::new();
    queue.submit(base, move_cursor()).unwrap();
    queue.submit(base, move_cursor()).unwrap();
    assert_eq!(queue.queued(), 1);
    assert_eq!(queue.completion_count(), 1);
}
