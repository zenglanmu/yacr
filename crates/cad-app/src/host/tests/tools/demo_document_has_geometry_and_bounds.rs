#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn demo_document_has_geometry_and_bounds() {
    let controller = HostController::with_demo_document([800.0, 600.0]).unwrap();
    let drawing = controller.drawing().unwrap();
    assert!(drawing.entity_count() >= 6);
    let (min, max) = drawing.bounds().unwrap();
    assert!(max.x - min.x > 0.0);
}
#[test]
pub(crate) fn line_capture_commits_once_and_invalid_confirm_keeps_capture() {
    let mut controller = HostController::with_demo_document([800.0, 600.0]).unwrap();
    // This contract is about raw capture/confirm; snapping has its own tests.
    controller.set_snap_enabled(false);
    let before = controller.drawing().unwrap();
    let count = before.entity_count();
    let revision = before.revision();

    controller.begin_draw_tool(DrawToolKind::Line).unwrap();
    controller.capture_tool_point(p(10.0, 20.0)).unwrap();
    assert!(controller.confirm_draw().is_err());
    let preview = controller.session.draw_preview().unwrap();
    assert_eq!(preview.points, vec![p(10.0, 20.0)]);

    controller.capture_tool_point(p(40.0, 20.0)).unwrap();
    let outcome = controller.confirm_draw().unwrap();
    assert_eq!(outcome.objects.len(), 1);
    let after = controller.drawing().unwrap();
    assert_eq!(after.entity_count(), count + 1);
    assert_ne!(after.revision(), revision);
    assert!(controller.application.can_undo(&controller.document_id));
    assert!(matches!(controller.session.tool, crate::ToolState::Idle));
}
#[test]
pub(crate) fn failed_geometry_confirmation_preserves_capture_and_cancel_writes_nothing() {
    let mut controller = HostController::with_demo_document([800.0, 600.0]).unwrap();
    let revision = controller.drawing().unwrap().revision();
    controller.begin_draw_tool(DrawToolKind::Circle).unwrap();
    controller.capture_tool_point(p(5.0, 5.0)).unwrap();
    controller.capture_tool_point(p(5.0, 5.0)).unwrap();
    assert!(controller.confirm_draw().is_err());
    assert!(controller.session.draw_preview().unwrap().ready);
    assert_eq!(controller.drawing().unwrap().revision(), revision);

    let generation = controller.session.tool_generation;
    controller.cancel_tool().unwrap();
    assert_eq!(controller.drawing().unwrap().revision(), revision);
    assert!(matches!(controller.session.tool, crate::ToolState::Idle));
    assert_eq!(controller.session.tool_generation, generation + 1);
}
#[test]
pub(crate) fn draw_capture_uses_start_selection_snapshot_and_cursor_keeps_generation() {
    let mut controller = HostController::with_demo_document([800.0, 600.0]).unwrap();
    let entity = controller.drawing().unwrap().model_space()[0].id;
    let reference = SelectionRef {
        document: controller.document_id,
        entity,
        instance: InstancePath(Vec::new()),
        sub_element: None,
    };
    controller.session.selection.replace([reference.clone()]);
    controller.begin_draw_tool(DrawToolKind::Move).unwrap();
    let generation = controller.session.tool_generation;
    controller.session.selection.clear();
    assert_eq!(
        controller.session.draw_selection_snapshot(),
        Some(&[reference][..])
    );
    assert_eq!(
        controller.session.draw_preview().unwrap().selection_count,
        1
    );
    controller.move_tool_cursor(p(1.0, 2.0)).unwrap();
    controller.move_tool_cursor(p(3.0, 4.0)).unwrap();
    assert_eq!(controller.session.tool_generation, generation);
}
#[test]
pub(crate) fn select_and_select_all_invalidate_and_discard_draw_capture_without_writes() {
    let mut controller = HostController::with_demo_document([800.0, 600.0]).unwrap();
    let revision = controller.drawing().unwrap().revision();
    controller.begin_draw_tool(DrawToolKind::Line).unwrap();
    controller.capture_tool_point(p(1.0, 2.0)).unwrap();
    let before_select = controller.session.tool_generation;
    controller
        .application
        .execute(
            &mut controller.session,
            Command {
                schema_version: 1,
                id: crate::CommandId::Select,
                document: controller.document_id,
                viewport: controller.viewport_id,
                payload: crate::CommandPayload::Selection(Vec::new()),
            },
        )
        .unwrap();
    assert_eq!(controller.session.tool_generation, before_select + 1);
    assert!(controller.session.draw_preview().is_none());
    assert!(matches!(
        controller.session.tool,
        crate::ToolState::Selecting
    ));
    assert!(controller.session.selection.is_empty());

    controller.begin_draw_tool(DrawToolKind::Line).unwrap();
    controller.capture_tool_point(p(5.0, 6.0)).unwrap();
    let before_select_all = controller.session.tool_generation;
    controller
        .application
        .execute(
            &mut controller.session,
            Command {
                schema_version: 1,
                id: crate::CommandId::SelectAll,
                document: controller.document_id,
                viewport: controller.viewport_id,
                payload: crate::CommandPayload::None,
            },
        )
        .unwrap();
    assert_eq!(controller.session.tool_generation, before_select_all + 1);
    assert!(controller.session.draw_preview().is_none());
    assert!(matches!(
        controller.session.tool,
        crate::ToolState::Selecting
    ));
    assert!(!controller.session.selection.is_empty());
    assert_eq!(controller.drawing().unwrap().revision(), revision);
}
#[test]
pub(crate) fn tool_switches_are_mutually_exclusive_and_repeated_cancel_is_idempotent() {
    let mut controller = HostController::with_demo_document([800.0, 600.0]).unwrap();
    controller.begin_draw_tool(DrawToolKind::Line).unwrap();
    controller.capture_tool_point(p(1.0, 2.0)).unwrap();
    let draw_generation = controller.session.tool_generation;
    controller
        .session
        .begin_measurement(crate::MeasurementToolKind::Distance)
        .unwrap();
    assert!(controller.session.tool_generation > draw_generation);
    assert!(controller.session.draw_preview().is_none());
    assert!(controller.session.measurement_preview().is_some());

    let measurement_generation = controller.session.tool_generation;
    controller.begin_draw_tool(DrawToolKind::Line).unwrap();
    assert!(controller.session.tool_generation > measurement_generation);
    assert!(controller.session.measurement_preview().is_none());
    assert!(controller.session.draw_preview().is_some());

    let generation = controller.session.tool_generation;
    controller.cancel_tool().unwrap();
    assert_eq!(controller.session.tool_generation, generation + 1);
    controller.cancel_tool().unwrap();
    assert_eq!(controller.session.tool_generation, generation + 1);
}
#[test]
pub(crate) fn mode_and_document_replacement_invalidate_active_tool_generation() {
    let mut controller = HostController::with_demo_document([800.0, 600.0]).unwrap();
    controller.begin_draw_tool(DrawToolKind::Line).unwrap();
    let generation = controller.session.tool_generation;
    controller.session.switch_mode(AppMode::Viewer).unwrap();
    assert!(controller.session.tool_generation > generation);
    assert!(matches!(controller.session.tool, crate::ToolState::Idle));

    controller.begin_draw_tool(DrawToolKind::Line).unwrap_err();
    controller.session.switch_mode(AppMode::Work).unwrap();
    controller.begin_draw_tool(DrawToolKind::Line).unwrap();
    let generation = controller.session.tool_generation;
    controller.reset_for_new_content();
    assert!(controller.session.tool_generation > generation);
    assert!(matches!(controller.session.tool, crate::ToolState::Idle));
}
#[test]
pub(crate) fn undo_keeps_capture_but_invalidated_selection_fails_confirmation_explicitly() {
    let mut controller = HostController::with_demo_document([800.0, 600.0]).unwrap();
    controller
        .create_line(p(100.0, 100.0), p(200.0, 100.0))
        .unwrap();
    let entity = controller
        .drawing()
        .unwrap()
        .model_space()
        .last()
        .unwrap()
        .id;
    let reference = SelectionRef {
        document: controller.document_id,
        entity,
        instance: InstancePath(Vec::new()),
        sub_element: None,
    };
    controller.session.selection.replace([reference.clone()]);
    controller.begin_draw_tool(DrawToolKind::Move).unwrap();
    controller.capture_tool_point(p(0.0, 0.0)).unwrap();
    controller.capture_tool_point(p(10.0, 0.0)).unwrap();

    controller
        .application
        .execute(
            &mut controller.session,
            Command {
                schema_version: 1,
                id: crate::CommandId::Undo,
                document: controller.document_id,
                viewport: controller.viewport_id,
                payload: crate::CommandPayload::None,
            },
        )
        .unwrap();
    assert!(controller.session.draw_preview().is_some());
    assert_eq!(
        controller.session.draw_selection_snapshot(),
        Some(&[reference][..])
    );
    assert!(controller.confirm_draw().is_err());
    assert!(controller.session.draw_preview().is_some());
}
#[test]
pub(crate) fn a_click_on_a_ready_trim_is_refused_as_waiting_for_confirmation() {
    // Both TRIM steps resolved -> the tool is ready and waiting for Enter. A
    // further click falls past the entity-pick routing (no step is pending) and
    // must say so honestly instead of the stale "captures entity picks" text,
    // and must never be silently ignored.
    let mut controller = HostController::with_demo_document([800.0, 600.0]).unwrap();
    controller.set_snap_enabled(false);
    controller.begin_draw_tool(DrawToolKind::Trim).unwrap();
    let (document, first, second) = {
        let drawing = controller.drawing().unwrap();
        let entities: Vec<_> = drawing
            .model_space()
            .iter()
            .map(|entity| entity.id)
            .collect();
        (controller.document_id, entities[0], entities[1])
    };
    let reference = |entity| SelectionRef {
        document,
        entity,
        instance: InstancePath(Vec::new()),
        sub_element: None,
    };
    // Resolve both picks directly; pick resolution itself has its own tests.
    controller
        .session
        .capture_draw_pick(p(0.0, 0.0), reference(first))
        .unwrap();
    controller
        .session
        .capture_draw_pick(p(1.0, 1.0), reference(second))
        .unwrap();
    assert!(controller.session.draw_preview().unwrap().ready);

    let error = controller.capture_tool_point(p(2.0, 2.0)).unwrap_err();
    let message = match error {
        CadError::InvalidInput(message) => message,
        other => panic!("expected an InvalidInput refusal, got {other:?}"),
    };
    assert!(message.contains("ready"), "{message}");
    assert!(message.contains("Enter"), "{message}");

    // The refused click did not capture anything or consume a step.
    let preview = controller.session.draw_preview().unwrap();
    assert!(preview.ready);
    assert_eq!(preview.picks.len(), 2);
    assert_eq!(preview.points.len(), 2);
}
#[test]
pub(crate) fn polyline_capture_confirms_one_open_polyline_and_maps_the_exact_points() {
    let mut controller = HostController::with_demo_document([800.0, 600.0]).unwrap();
    controller.set_snap_enabled(false);
    let count = controller.drawing().unwrap().entity_count();
    let revision = controller.drawing().unwrap().revision();

    controller.begin_draw_tool(DrawToolKind::Polyline).unwrap();
    let captured = [p(10.0, 10.0), p(30.0, 10.0), p(30.0, 25.0)];
    for point in captured {
        controller.capture_tool_point(point).unwrap();
    }
    // The open-ended capture is confirmable at/above its two-point minimum, and
    // its preview reports no fixed remainder (never a fabricated 0).
    let preview = controller.session.draw_preview().unwrap();
    assert!(preview.can_confirm());
    assert!(preview.is_open_ended());
    assert_eq!(preview.remaining_points(), None);

    // The DrawIntent maps to exactly the captured points on the command payload.
    let intent = controller.session.draw_intent().unwrap();
    assert_eq!(
        intent,
        crate::DrawIntent::Polyline {
            points: captured.to_vec()
        }
    );
    let selection = controller
        .session
        .draw_selection_snapshot()
        .unwrap()
        .to_vec();
    let command = controller
        .command_for_draw_intent(intent, &selection)
        .unwrap();
    assert_eq!(command.id, crate::CommandId::CreatePolyline);
    match command.payload {
        crate::CommandPayload::Points(points) => {
            assert_eq!(points, captured.to_vec(), "payload matches capture exactly")
        }
        _ => panic!("expected a Points payload"),
    }

    let outcome = controller.confirm_draw().unwrap();
    assert_eq!(outcome.objects.len(), 1);
    let after = controller.drawing().unwrap();
    assert_eq!(after.entity_count(), count + 1);
    assert_ne!(after.revision(), revision);
    // The polyline is the newest model-space entity (highest draw order).
    let model = after.model_space();
    let entity = model.last().unwrap();
    match &entity.geometry {
        SemanticGeometry::Polyline {
            points,
            bulges,
            closed,
            ..
        } => {
            assert_eq!(points, &captured.to_vec());
            assert_eq!(bulges, &vec![0.0, 0.0, 0.0]);
            assert!(!*closed);
        }
        other => panic!("expected a polyline, got {other:?}"),
    }
    assert!(matches!(controller.session.tool, crate::ToolState::Idle));
}
#[test]
pub(crate) fn polyline_single_point_confirm_is_refused_without_a_write() {
    let mut controller = HostController::with_demo_document([800.0, 600.0]).unwrap();
    controller.set_snap_enabled(false);
    let revision = controller.drawing().unwrap().revision();
    controller.begin_draw_tool(DrawToolKind::Polyline).unwrap();
    controller.capture_tool_point(p(5.0, 5.0)).unwrap();
    // One point is below the open-ended minimum: confirm is refused and the
    // capture survives with nothing written.
    assert!(controller.confirm_draw().is_err());
    assert!(controller.session.draw_preview().is_some());
    assert_eq!(controller.drawing().unwrap().revision(), revision);
    assert!(!controller.application.can_undo(&controller.document_id));
}
