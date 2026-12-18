#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn dispatch_external_with_origin_preflight_rejects_without_action_or_id() {
    use cad_engine::protocol::{EngineRequest, RequestOrigin};

    let core = core();
    let calls = Rc::new(Cell::new(0usize));

    // Wrong command variant.
    {
        let calls = calls.clone();
        let result = core.dispatch_external_with_origin(
            RequestOrigin::Platform,
            EngineRequest::Command(command(&core, CommandId::OpenDrawing, CommandPayload::None)),
            move || {
                calls.set(calls.get() + 1);
                Ok(Arc::new(CommandOutcome::none()))
            },
        );
        assert!(result.is_err());
    }
    // Stale document preflight.
    {
        let calls = calls.clone();
        let mut cmd = command(
            &core,
            CommandId::SwitchBackend,
            CommandPayload::Backend(cad_app::BackendChoice::WebGpu),
        );
        cmd.document = cad_domain::DocumentId(cmd.document.0 + 999);
        let result = core.dispatch_external_with_origin(
            RequestOrigin::Platform,
            EngineRequest::Command(cmd),
            move || {
                calls.set(calls.get() + 1);
                Ok(Arc::new(CommandOutcome::none()))
            },
        );
        assert!(result.is_err());
    }
    // A `None` payload (compat shim) is refused: the real request carries a
    // Backend(choice) payload.
    {
        let calls = calls.clone();
        let result = core.dispatch_external_with_origin(
            RequestOrigin::Platform,
            EngineRequest::Command(command(
                &core,
                CommandId::SwitchBackend,
                CommandPayload::None,
            )),
            move || {
                calls.set(calls.get() + 1);
                Ok(Arc::new(CommandOutcome::none()))
            },
        );
        assert!(result.is_err());
    }

    assert_eq!(calls.get(), 0, "preflight must not run the action");
    assert_eq!(core.events.outstanding_reserved(), 0);
    assert_eq!(core.queue.outstanding(), 0);
}
#[test]
pub(crate) fn dispatch_external_with_origin_runs_a_real_traced_switch_backend() {
    use cad_engine::events::{EngineEvent, EventPoll};
    use cad_engine::protocol::{EngineRequest, RequestOrigin, RequestResult};

    let core = core();
    let client: &dyn EngineClient = &core;
    let subscription = client.subscribe().unwrap();
    let completion = core
        .dispatch_external_with_origin(
            RequestOrigin::Platform,
            EngineRequest::Command(command(
                &core,
                CommandId::SwitchBackend,
                CommandPayload::Backend(cad_app::BackendChoice::WebGpu),
            )),
            || Ok(Arc::new(CommandOutcome::none())),
        )
        .unwrap();
    assert!(matches!(&completion.result, Ok(RequestResult::Command(_))));

    let EventPoll::Events(events) = client.poll_events(subscription, 256).unwrap() else {
        panic!("expected events");
    };
    assert!(events.iter().any(|envelope| matches!(
        envelope.event,
        EngineEvent::CommandStarted {
            command: CommandId::SwitchBackend
        }
    )));
    assert!(events.iter().any(|envelope| matches!(
        envelope.event,
        EngineEvent::CommandFinished {
            command: CommandId::SwitchBackend,
            ..
        }
    )));
}
#[test]
pub(crate) fn confirm_surfaces_its_trace_changeset_as_an_entities_event_sharing_the_arc() {
    use cad_engine::events::{EngineEvent, EventPoll};
    use cad_engine::protocol::RequestOrigin;

    let core = core();
    // Raw world points are the fixture's input: with OSMODE 4133's endpoint
    // bit on, (10, 0) would snap onto the demo line's endpoint at (0, 0)
    // inside the aperture. Object snap is not the subject of this confirm test.
    core.controller.borrow_mut().set_snap_enabled(false);
    let client: &dyn EngineClient = &core;
    let subscription = client.subscribe().unwrap();
    let world = |x: f64, y: f64| PointInput::World(p(x, y));
    client
        .dispatch_with_origin(
            RequestOrigin::Ui,
            EngineRequest::Interaction(InteractionRequest::BeginDraw(DrawToolKind::Line)),
        )
        .unwrap();
    client
        .dispatch_with_origin(
            RequestOrigin::Ui,
            EngineRequest::Interaction(InteractionRequest::CapturePoint(world(0.0, 0.0))),
        )
        .unwrap();
    client
        .dispatch_with_origin(
            RequestOrigin::Ui,
            EngineRequest::Interaction(InteractionRequest::CapturePoint(world(10.0, 0.0))),
        )
        .unwrap();
    client
        .dispatch_with_origin(
            RequestOrigin::Ui,
            EngineRequest::Interaction(InteractionRequest::Confirm),
        )
        .unwrap();

    let EventPoll::Events(events) = client.poll_events(subscription, 256).unwrap() else {
        panic!("expected events");
    };
    let trace_changes = events
        .iter()
        .find_map(|envelope| match &envelope.event {
            EngineEvent::CommandFinished { result, .. } => result
                .as_ref()
                .as_ref()
                .ok()
                .and_then(|outcome| outcome.changes.clone()),
            _ => None,
        })
        .expect("the confirm command trace carries a ChangeSet");
    let entities_change = events
        .iter()
        .find_map(|envelope| match &envelope.event {
            EngineEvent::EntitiesChanged { changes } => Some(changes.clone()),
            _ => None,
        })
        .expect("the confirm trace surfaces an EntitiesChanged event");
    assert!(
        Arc::ptr_eq(&trace_changes, &entities_change),
        "the entity event shares the trace's ChangeSet Arc (no deep copy)"
    );
}
