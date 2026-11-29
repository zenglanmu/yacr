#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn queue_completes_a_submitted_request_and_wakes_once() {
    let core = core();
    let client: &dyn EngineClient = &core;
    let wakes = Rc::new(Cell::new(0usize));
    {
        let wakes = wakes.clone();
        let waker: Rc<dyn Fn()> = Rc::new(move || wakes.set(wakes.get() + 1));
        client.set_request_waker(Some(waker));
    }

    // MoveCursor needs an active cursor tool to execute cleanly.
    core.controller
        .borrow_mut()
        .begin_draw_tool(DrawToolKind::Line)
        .unwrap();
    let context = client.request_context();
    let receipt = client.submit(context, move_cursor_world(1.0, 2.0)).unwrap();
    assert_eq!(wakes.get(), 1, "empty -> nonempty wakes exactly once");

    // A submission into a non-empty queue is not a new edge. Use a distinct
    // context so the two MoveCursors do not coalesce.
    let mut second_context = client.request_context();
    second_context.metrics_revision =
        Some(second_context.metrics_revision.unwrap().saturating_add(1));
    client
        .submit(second_context, move_cursor_world(3.0, 4.0))
        .unwrap();
    assert_eq!(wakes.get(), 1);

    let report = client.pump().unwrap();
    assert!(report.processed >= 1);
    assert!(!report.pending, "the pass drained the queued work");

    let completions = client.poll_completions(8);
    assert_eq!(completions.len(), 2);
    assert_eq!(completions[0].id, receipt.id);
    assert!(matches!(
        completions[0].result,
        Ok(RequestResult::Interaction(InteractionOutcome::CursorMoved))
    ));
    // Draining to completions-only must not wake again (completion != pending).
    assert_eq!(wakes.get(), 1);
    client.set_request_waker(None);
}
#[test]
pub(crate) fn dispatch_is_busy_while_queued_but_not_for_completions_only() {
    let core = core();
    let client: &dyn EngineClient = &core;
    core.controller
        .borrow_mut()
        .begin_draw_tool(DrawToolKind::Line)
        .unwrap();
    client
        .submit(client.request_context(), move_cursor_world(1.0, 2.0))
        .unwrap();
    // Queued work: the synchronous path must not jump the queue.
    assert!(matches!(
        client.dispatch(EngineRequest::Interaction(InteractionRequest::Cancel)),
        Err(RequestError::Busy)
    ));

    client.pump().unwrap();
    // Completions-only is not pending: the synchronous path is allowed again.
    assert!(matches!(
        client.dispatch(EngineRequest::Interaction(InteractionRequest::Cancel)),
        Ok(RequestResult::Interaction(InteractionOutcome::Cancelled))
    ));
    assert_eq!(client.poll_completions(8).len(), 1);
}
#[test]
pub(crate) fn submit_rejects_gesture_commands_without_allocating() {
    let core = core();
    let client: &dyn EngineClient = &core;
    for id in [
        CommandId::OpenDrawing,
        CommandId::PlotDrawing,
        CommandId::SaveDrawingAs,
        CommandId::Export,
        CommandId::SwitchBackend,
    ] {
        let request = EngineRequest::Command(command(&core, id, CommandPayload::None));
        assert!(
            matches!(
                client.submit(client.request_context(), request),
                Err(RequestError::Execution(CadError::InvalidInput(_)))
            ),
            "{id:?} must be refused by submit"
        );
    }
    assert_eq!(core.queue.outstanding(), 0, "a refusal allocates nothing");
}
#[test]
pub(crate) fn config_write_is_busy_while_queue_pending() {
    let core = core();
    let client: &dyn EngineClient = &core;
    core.controller
        .borrow_mut()
        .begin_draw_tool(DrawToolKind::Line)
        .unwrap();
    client
        .submit(client.request_context(), move_cursor_world(1.0, 2.0))
        .unwrap();

    assert!(matches!(
        core.update_config_json("{}"),
        Err(CadError::InvalidInput(reason)) if reason == "engine is busy"
    ));

    client.pump().unwrap();
    client.poll_completions(8);
    assert!(core.update_config_json("{}").is_ok());
}
#[test]
pub(crate) fn ordinary_edit_does_not_make_a_queued_command_stale() {
    let core = core();
    let client: &dyn EngineClient = &core;
    let context = client.request_context();
    let epoch_before = context.document_generation;
    client
        .submit(
            context,
            EngineRequest::Command(command(&core, CommandId::FitDrawing, CommandPayload::None)),
        )
        .unwrap();

    // An ordinary edit bumps the session generation but must not bump the host
    // document epoch, so the queued command stays valid.
    core.controller
        .borrow_mut()
        .create_line(p(0.0, 0.0), p(10.0, 0.0))
        .unwrap();
    assert_eq!(
        client.request_context().document_generation,
        epoch_before,
        "an edit must not change the document epoch"
    );

    client.pump().unwrap();
    let completions = client.poll_completions(8);
    assert_eq!(completions.len(), 1);
    assert!(
        matches!(completions[0].result, Ok(RequestResult::Command(_))),
        "the ordinary edit must not make the queued command stale"
    );
}
#[test]
pub(crate) fn document_replacement_makes_a_queued_request_stale() {
    let core = core();
    let client: &dyn EngineClient = &core;
    let context = client.request_context();
    client
        .submit(
            context,
            EngineRequest::Interaction(InteractionRequest::Cancel),
        )
        .unwrap();

    // Replace the authoritative document and record it (as the open/new funnel
    // does): the epoch must advance.
    core.controller.borrow_mut().new_blank_document().unwrap();
    core.note_document_replaced();
    assert!(client.request_context().document_generation > context.document_generation);

    client.pump().unwrap();
    let completions = client.poll_completions(8);
    assert_eq!(completions.len(), 1);
    assert!(matches!(
        completions[0].result,
        Err(RequestError::StaleContext)
    ));
}
#[test]
pub(crate) fn tool_metrics_and_config_staleness_are_checked() {
    // Tool generation: a queued tool request is stale after the tool restarts.
    {
        let core = core();
        let client: &dyn EngineClient = &core;
        core.controller
            .borrow_mut()
            .begin_draw_tool(DrawToolKind::Line)
            .unwrap();
        let context = client.request_context();
        client.submit(context, move_cursor_world(1.0, 2.0)).unwrap();
        core.controller
            .borrow_mut()
            .begin_draw_tool(DrawToolKind::Line)
            .unwrap();
        client.pump().unwrap();
        let completions = client.poll_completions(4);
        assert!(matches!(
            completions[0].result,
            Err(RequestError::StaleContext)
        ));
    }

    // Metrics: a canvas-local coordinate is stale after the metrics revision moves.
    {
        let core = core();
        let client: &dyn EngineClient = &core;
        core.controller
            .borrow_mut()
            .begin_draw_tool(DrawToolKind::Line)
            .unwrap();
        let revision = client.request_context().metrics_revision.unwrap();
        client
            .submit(
                client.request_context(),
                EngineRequest::Interaction(InteractionRequest::MoveCursor(
                    PointInput::CanvasLocal {
                        logical_position: [1.0, 2.0],
                        metrics_revision: revision,
                    },
                )),
            )
            .unwrap();
        core.set_canvas_metrics(CanvasMetrics::new([0.0; 2], [1000.0, 800.0], 1.0))
            .unwrap();
        client.pump().unwrap();
        let completions = client.poll_completions(4);
        assert!(matches!(
            completions[0].result,
            Err(RequestError::StaleContext)
        ));
    }

    // Config: a gesture captured before a config change is stale at execution.
    // (A config write is refused while work is queued, so the change happens
    // before the submit.)
    {
        let core = core();
        let client: &dyn EngineClient = &core;
        let context = client.request_context();
        core.update_config_json(r#"{"ui":{"components":{"layerPanel":{"initiallyOpen":false}}}}"#)
            .unwrap();
        assert!(client.request_context().config_revision > context.config_revision);
        client
            .submit(
                context,
                EngineRequest::Interaction(InteractionRequest::Pointer {
                    id: PointerId(0),
                    kind: cad_app::interaction::PointerKind::Mouse,
                    phase: cad_app::interaction::PointerPhase::Down,
                    button: Some(PointerButton::Primary),
                    position: PointInput::World(p(0.0, 0.0)),
                    modifiers: cad_app::interaction::Modifiers::default(),
                }),
            )
            .unwrap();
        client.pump().unwrap();
        let completions = client.poll_completions(4);
        assert!(matches!(
            completions[0].result,
            Err(RequestError::StaleContext)
        ));
    }
}
#[test]
pub(crate) fn stale_pointer_up_clears_pointer_life_without_navigating() {
    let core = core();
    let client: &dyn EngineClient = &core;
    let revision = client.request_context().metrics_revision.unwrap();
    // Start a real gesture so there is pointer life to clear.
    client
        .dispatch(EngineRequest::Interaction(InteractionRequest::Pointer {
            id: PointerId(1),
            kind: cad_app::interaction::PointerKind::Mouse,
            phase: cad_app::interaction::PointerPhase::Down,
            button: Some(PointerButton::Primary),
            position: PointInput::CanvasLocal {
                logical_position: [10.0, 10.0],
                metrics_revision: revision,
            },
            modifiers: cad_app::interaction::Modifiers::default(),
        }))
        .unwrap();
    assert!(core.navigation.active.borrow().contains(&PointerId(1)));

    // Submit a stale Up (wrong epoch) while the pointer life is still open.
    let mut context = client.request_context();
    context.document_generation += 1;
    client
        .submit(
            context,
            EngineRequest::Interaction(InteractionRequest::Pointer {
                id: PointerId(1),
                kind: cad_app::interaction::PointerKind::Mouse,
                phase: cad_app::interaction::PointerPhase::Up,
                button: Some(PointerButton::Primary),
                position: PointInput::CanvasLocal {
                    logical_position: [10.0, 10.0],
                    metrics_revision: revision,
                },
                modifiers: cad_app::interaction::Modifiers::default(),
            }),
        )
        .unwrap();
    assert!(
        core.navigation.active.borrow().contains(&PointerId(1)),
        "submission alone must not clear the pointer life"
    );

    client.pump().unwrap();
    let completions = client.poll_completions(4);
    assert!(matches!(
        completions[0].result,
        Err(RequestError::StaleContext)
    ));
    assert!(
        core.navigation.active.borrow().is_empty(),
        "a stale Up must clear the pointer life"
    );
    assert!(!core.navigation.navigating.get());
}
#[test]
pub(crate) fn a_direct_stale_pointer_up_clears_pointer_life() {
    let core = core();
    let client: &dyn EngineClient = &core;
    let revision = client.request_context().metrics_revision.unwrap();
    // Start a real single-contact gesture that crosses the threshold into a box
    // gesture, so the pointer/box life is non-trivial.
    client
        .dispatch(EngineRequest::Interaction(mouse(
            1,
            cad_app::interaction::PointerPhase::Down,
            [100.0, 100.0],
            revision,
        )))
        .unwrap();
    client
        .dispatch(EngineRequest::Interaction(mouse(
            1,
            cad_app::interaction::PointerPhase::Move,
            [200.0, 180.0],
            revision,
        )))
        .unwrap();
    assert!(
        core.navigation.box_gesture.borrow().is_some(),
        "the 2D primary drag starts a box gesture"
    );

    // A *synchronous* Up tagged with a stale metrics revision errors in
    // `pointer_logical` before the release phase runs; it must still clear the
    // pointer life exactly like the queue path's stale handling.
    let stale = revision.wrapping_sub(1);
    let error = client
        .dispatch(EngineRequest::Interaction(InteractionRequest::Pointer {
            id: PointerId(1),
            kind: cad_app::interaction::PointerKind::Mouse,
            phase: cad_app::interaction::PointerPhase::Up,
            button: Some(PointerButton::Primary),
            position: PointInput::CanvasLocal {
                logical_position: [200.0, 180.0],
                metrics_revision: stale,
            },
            modifiers: cad_app::interaction::Modifiers::default(),
        }))
        .unwrap_err();
    assert!(
        matches!(
            error,
            RequestError::Execution(CadError::InvalidInput(ref reason))
                if reason == "stale canvas metrics revision"
        ),
        "a stale pointer Up must be an explicit refusal, got {error:?}"
    );
    assert!(
        core.navigation.active.borrow().is_empty(),
        "a refused direct Up must not leave the contact active"
    );
    assert!(core.navigation.button.get().is_none());
    assert!(core.navigation.press_modifiers.get().is_none());
    assert!(
        core.navigation.box_gesture.borrow().is_none(),
        "no box state dangles after a refused direct Up"
    );
}
#[test]
pub(crate) fn tick_does_not_implicitly_pump_the_queue() {
    let core = core();
    let client: &dyn EngineClient = &core;
    core.controller
        .borrow_mut()
        .begin_draw_tool(DrawToolKind::Line)
        .unwrap();
    client
        .submit(client.request_context(), move_cursor_world(1.0, 2.0))
        .unwrap();
    let queued = core.queue.queued();
    assert_eq!(queued, 1);

    // A timer tick must not drain the queue: only an explicit pump may.
    core.tick().unwrap();
    assert_eq!(core.queue.queued(), queued, "tick must not pump");
    assert_eq!(core.queue.completion_count(), 0);
    assert!(core.queue.pending());
    assert!(matches!(
        client.dispatch(EngineRequest::Interaction(InteractionRequest::Cancel)),
        Err(RequestError::Busy)
    ));
}

// --- P3 clock contracts ------------------------------------------------------
