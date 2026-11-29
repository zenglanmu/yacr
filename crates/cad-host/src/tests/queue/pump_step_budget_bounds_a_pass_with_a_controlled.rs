#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn pump_step_budget_bounds_a_pass_with_a_controlled_clock() {
    let core = core();
    let client: &dyn EngineClient = &core;
    install_fake_clock(&core, Rc::new(Cell::new(0.0)));
    core.controller
        .borrow_mut()
        .begin_draw_tool(DrawToolKind::Line)
        .unwrap();
    for i in 0..70u64 {
        let mut context = client.request_context();
        context.metrics_revision = Some(1_000 + i);
        client
            .submit(context, move_cursor_world(i as f64, 0.0))
            .unwrap();
    }

    let report = client.pump().unwrap();
    assert_eq!(report.processed, 64, "one pass runs at most PUMP_STEPS");
    assert!(report.pending);
    assert_eq!(core.queue.queued(), 6);
    client.poll_completions(256);
}
#[test]
pub(crate) fn pump_time_budget_spans_requests_not_a_single_request() {
    let core = core();
    let client: &dyn EngineClient = &core;
    // Each sample advances 1 ms: starting after the setter's single sample, the
    // pass runs 3 requests before the 4 ms window closes.
    let value = Rc::new(Cell::new(0.0));
    {
        let value = value.clone();
        let clock: Rc<dyn Fn() -> f64> = Rc::new(move || {
            let next = value.get() + 1.0;
            value.set(next);
            next
        });
        core.set_request_clock(clock).unwrap();
    }
    core.controller
        .borrow_mut()
        .begin_draw_tool(DrawToolKind::Line)
        .unwrap();
    for i in 0..10u64 {
        let mut context = client.request_context();
        context.metrics_revision = Some(2_000 + i);
        client
            .submit(context, move_cursor_world(i as f64, 0.0))
            .unwrap();
    }

    let report = client.pump().unwrap();
    assert_eq!(report.processed, 3, "the 4 ms window spans the pass");
    assert!(report.pending);
    assert_eq!(core.queue.queued(), 7);
    client.poll_completions(256);
}
#[test]
pub(crate) fn pump_refuses_non_finite_or_negative_clock_samples() {
    for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY, -1.0] {
        let core = core();
        let client: &dyn EngineClient = &core;
        let value = Rc::new(Cell::new(0.0));
        install_fake_clock(&core, value.clone());
        core.controller
            .borrow_mut()
            .begin_draw_tool(DrawToolKind::Line)
            .unwrap();
        client
            .submit(client.request_context(), move_cursor_world(1.0, 2.0))
            .unwrap();
        // A bad sample only appears once work is pending.
        value.set(bad);

        let error = client.pump().unwrap_err();
        assert!(
            matches!(error, RequestError::Execution(CadError::InvalidInput(_))),
            "{bad} must be refused, not faked"
        );
        assert_eq!(core.queue.queued(), 1, "no request is taken on a bad clock");
        assert_eq!(core.queue.completion_count(), 0);
        assert_eq!(core.queue.outstanding(), 1);
    }
}
#[test]
pub(crate) fn pump_rejects_a_backwards_clock_after_preserving_completed_work() {
    // A clock that turns invalid after one executed request.
    let host = core();
    let client: &dyn EngineClient = &host;
    let calls = Rc::new(Cell::new(0usize));
    {
        let calls = calls.clone();
        let clock: Rc<dyn Fn() -> f64> = Rc::new(move || {
            let n = calls.get() + 1;
            calls.set(n);
            if n <= 3 {
                0.0
            } else {
                f64::NAN
            }
        });
        host.set_request_clock(clock).unwrap();
    }
    host.controller
        .borrow_mut()
        .begin_draw_tool(DrawToolKind::Line)
        .unwrap();
    for i in 0..3u64 {
        let mut context = client.request_context();
        context.metrics_revision = Some(3_000 + i);
        client
            .submit(context, move_cursor_world(i as f64, 0.0))
            .unwrap();
    }

    let error = client.pump().unwrap_err();
    assert!(matches!(
        error,
        RequestError::Execution(CadError::InvalidInput(_))
    ));
    assert_eq!(
        host.queue.completion_count(),
        1,
        "the already-executed completion must not be lost"
    );
    assert_eq!(host.queue.queued(), 2, "the rest stays queued");

    // A backwards sample is likewise an explicit failure.
    let backwards = core();
    let value = Rc::new(Cell::new(100.0));
    {
        let value = value.clone();
        let clock: Rc<dyn Fn() -> f64> = Rc::new(move || {
            let now = value.get();
            value.set(now - 10.0);
            now
        });
        backwards.set_request_clock(clock).unwrap();
    }
    backwards
        .controller
        .borrow_mut()
        .begin_draw_tool(DrawToolKind::Line)
        .unwrap();
    EngineClient::submit(
        &backwards,
        EngineClient::request_context(&backwards),
        move_cursor_world(1.0, 2.0),
    )
    .unwrap();
    assert!(matches!(
        EngineClient::pump(&backwards).unwrap_err(),
        RequestError::Execution(CadError::InvalidInput(_))
    ));
}
#[test]
pub(crate) fn set_request_clock_refuses_an_invalid_first_sample_without_installing() {
    let core = core();
    let client: &dyn EngineClient = &core;
    // NaN and negative first samples are refused; the default clock stays.
    let nan = Rc::new(Cell::new(f64::NAN));
    {
        let nan = nan.clone();
        let clock: Rc<dyn Fn() -> f64> = Rc::new(move || nan.get());
        assert!(core.set_request_clock(clock).is_err());
    }
    assert!(core.set_request_clock(Rc::new(|| -1.0)).is_err());

    // The default native clock is still in place: a normal pass works.
    core.controller
        .borrow_mut()
        .begin_draw_tool(DrawToolKind::Line)
        .unwrap();
    client
        .submit(client.request_context(), move_cursor_world(1.0, 2.0))
        .unwrap();
    assert_eq!(client.pump().unwrap().processed, 1);
}
#[test]
pub(crate) fn pump_without_a_clock_needs_no_clock_when_idle_and_refuses_pending() {
    let core = core();
    let client: &dyn EngineClient = &core;
    core.clear_request_clock_for_test();

    // Empty queue: 0 processed, not pending, no clock needed.
    assert_eq!(core.pump().unwrap(), PumpReport::default());

    core.controller
        .borrow_mut()
        .begin_draw_tool(DrawToolKind::Line)
        .unwrap();
    client
        .submit(client.request_context(), move_cursor_world(1.0, 2.0))
        .unwrap();
    let error = client.pump().unwrap_err();
    assert!(matches!(
        error,
        RequestError::Execution(CadError::Unsupported(_))
    ));
    assert_eq!(
        core.queue.queued(),
        1,
        "no request is taken without a clock"
    );
    assert_eq!(core.queue.completion_count(), 0);
}
#[test]
pub(crate) fn clock_and_business_callbacks_reenter_as_busy_without_panicking() {
    let core = core();
    let client: &dyn EngineClient = &core;
    let nested_pump_busy = Rc::new(Cell::new(false));
    let nested_set_busy = Rc::new(Cell::new(false));
    let nested_dispatch_busy = Rc::new(Cell::new(false));
    {
        let core_for_clock = core.clone();
        let nested_pump_busy = nested_pump_busy.clone();
        let nested_set_busy = nested_set_busy.clone();
        let nested_dispatch_busy = nested_dispatch_busy.clone();
        let clock: Rc<dyn Fn() -> f64> = Rc::new(move || {
            nested_pump_busy.set(matches!(
                EngineClient::pump(&core_for_clock),
                Err(RequestError::Busy)
            ));
            nested_set_busy.set(core_for_clock.set_request_clock(Rc::new(|| 0.0)).is_err());
            nested_dispatch_busy.set(matches!(
                EngineClient::dispatch(
                    &core_for_clock,
                    EngineRequest::Interaction(InteractionRequest::Cancel)
                ),
                Err(RequestError::Busy)
            ));
            0.0
        });
        core.set_request_clock(clock).unwrap();
    }
    assert!(nested_pump_busy.get(), "re-entrant pump is Busy");
    assert!(
        nested_set_busy.get(),
        "re-entrant set_request_clock is Busy"
    );
    assert!(
        nested_dispatch_busy.get(),
        "re-entrant dispatch during a clock sample is Busy"
    );

    // The same guard holds while the clock runs inside a pump pass.
    core.controller
        .borrow_mut()
        .begin_draw_tool(DrawToolKind::Line)
        .unwrap();
    client
        .submit(client.request_context(), move_cursor_world(1.0, 2.0))
        .unwrap();
    assert_eq!(client.pump().unwrap().processed, 1);
    assert!(nested_dispatch_busy.get());
    core.clear_request_clock_for_test();
}
#[test]
pub(crate) fn waker_runs_with_borrows_released_and_rearms_only_while_queued() {
    let core = core();
    let client: &dyn EngineClient = &core;
    let calls = Rc::new(Cell::new(0usize));
    let nested_busy = Rc::new(Cell::new(false));
    {
        let core_for_waker = core.clone();
        let calls = calls.clone();
        let nested_busy = nested_busy.clone();
        let waker: Rc<dyn Fn()> = Rc::new(move || {
            calls.set(calls.get() + 1);
            // A nested call from inside the waker must not panic: all queue
            // borrows are released, and the queue is pending so dispatch is Busy.
            let nested = EngineClient::dispatch(
                &core_for_waker,
                EngineRequest::Interaction(InteractionRequest::Cancel),
            );
            nested_busy.set(matches!(nested, Err(RequestError::Busy)));
        });
        client.set_request_waker(Some(waker));
    }

    client
        .submit(
            client.request_context(),
            EngineRequest::Interaction(InteractionRequest::Cancel),
        )
        .unwrap();
    assert_eq!(calls.get(), 1, "empty -> nonempty wakes once");
    assert!(nested_busy.get(), "the waker runs with borrows released");

    // A second submit while the queue is non-empty is not a new edge.
    client
        .submit(
            client.request_context(),
            EngineRequest::Interaction(InteractionRequest::Cancel),
        )
        .unwrap();
    assert_eq!(calls.get(), 1);

    // Draining everything leaves no executable pending: no further wake.
    client.pump().unwrap();
    assert_eq!(calls.get(), 1, "draining to completions must not re-arm");
    client.poll_completions(8);
    client.set_request_waker(None);
}
