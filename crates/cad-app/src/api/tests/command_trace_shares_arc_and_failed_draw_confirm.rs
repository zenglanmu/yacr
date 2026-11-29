#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn command_trace_shares_arc_and_failed_draw_confirmation_keeps_capture() {
    let mut core = core();
    let traced = core
        .execute_traced(Command {
            schema_version: 1,
            id: CommandId::FitDrawing,
            document: core.document_id,
            viewport: core.viewport_id,
            payload: CommandPayload::None,
        })
        .unwrap();
    assert_eq!(traced.commands.len(), 1);
    assert!(Arc::ptr_eq(
        traced.result.as_ref().unwrap(),
        traced.commands[0].result.as_ref().unwrap()
    ));

    core.begin_draw_tool(DrawToolKind::Line).unwrap();
    core.capture_tool_point(point(1.0, 1.0)).unwrap();
    core.capture_tool_point(point(1.0, 1.0)).unwrap();
    let failed = core.confirm_draw_traced().unwrap();
    assert!(failed.result.is_err());
    assert_eq!(failed.commands.len(), 1);
    assert!(matches!(&core.session.tool, ToolState::Drawing(_)));
}
#[test]
pub(crate) fn traced_create_line_history_rejection_preserves_database_allocator_and_redo() {
    let mut core = core();
    prepare_pending_undo_with_redo(&mut core);
    let before = core.drawing().unwrap();
    let allocator = before.next_entity_id();
    let history_before = {
        let history = core.application.history.get(&core.document_id).unwrap();
        (history.undo_depth(), history.redo_depth())
    };
    let trace = core
        .execute_traced(Command {
            schema_version: 1,
            id: CommandId::CreateLine,
            document: core.document_id,
            viewport: core.viewport_id,
            payload: CommandPayload::Points(vec![point(5.0, 0.0), point(6.0, 0.0)]),
        })
        .unwrap();
    assert!(trace.result.is_err());
    assert_eq!(trace.commands.len(), 1);
    assert!(trace.commands[0].result.is_err());
    let after = core.drawing().unwrap();
    assert!(Arc::ptr_eq(&before, &after));
    assert_eq!(after.next_entity_id(), allocator);
    let history = core.application.history.get(&core.document_id).unwrap();
    assert_eq!((history.undo_depth(), history.redo_depth()), history_before);
    core.application
        .history
        .get_mut(&core.document_id)
        .unwrap()
        .cancel_pending_drawing();
}
#[test]
pub(crate) fn traced_confirm_history_rejection_preserves_capture_database_allocator_and_redo() {
    let mut core = core();
    prepare_pending_undo_with_redo(&mut core);
    core.begin_draw_tool(DrawToolKind::Line).unwrap();
    core.capture_tool_point(point(5.0, 0.0)).unwrap();
    core.capture_tool_point(point(6.0, 0.0)).unwrap();
    let intent_before = core.session.draw_intent().unwrap();
    let generation_before = core.session.tool_generation;
    let before = core.drawing().unwrap();
    let allocator = before.next_entity_id();
    let history_before = {
        let history = core.application.history.get(&core.document_id).unwrap();
        (history.undo_depth(), history.redo_depth())
    };
    let trace = core.confirm_draw_traced().unwrap();
    assert!(trace.result.is_err());
    assert_eq!(trace.commands.len(), 1);
    assert!(trace.commands[0].result.is_err());
    assert_eq!(core.session.draw_intent().unwrap(), intent_before);
    assert_eq!(core.session.tool_generation, generation_before);
    let after = core.drawing().unwrap();
    assert!(Arc::ptr_eq(&before, &after));
    assert_eq!(after.next_entity_id(), allocator);
    let history = core.application.history.get(&core.document_id).unwrap();
    assert_eq!((history.undo_depth(), history.redo_depth()), history_before);
    core.application
        .history
        .get_mut(&core.document_id)
        .unwrap()
        .cancel_pending_drawing();
}
#[test]
pub(crate) fn polyline_and_text_inserts_create_real_geometry() {
    let mut core = core();
    let outcome = commit(
        &mut core,
        vec![
            EntityEdit::Insert {
                layer: LayerId(0),
                space: SpaceId::Model,
                entity: NewEntity::Polyline {
                    points: vec![point(0.0, 0.0), point(4.0, 0.0), point(4.0, 3.0)],
                    closed: true,
                },
            },
            EntityEdit::Insert {
                layer: LayerId(0),
                space: SpaceId::Model,
                entity: NewEntity::Text {
                    value: "Roof".into(),
                    origin: point(1.0, 2.0),
                    height: 2.5,
                    rotation: 0.0,
                },
            },
        ],
    )
    .unwrap();
    assert_eq!(outcome.created.len(), 2);

    let drawing = core.drawing().unwrap();
    let polyline = drawing
        .entity(EntityId(outcome.created[0].0))
        .expect("the polyline was created");
    match &polyline.geometry {
        SemanticGeometry::Polyline { points, closed, .. } => {
            assert_eq!(points.len(), 3);
            assert!(*closed);
        }
        other => panic!("expected a polyline, got {other:?}"),
    }
    assert_eq!(polyline.object.type_key, "AcDbPolyline");

    let text = drawing
        .entity(EntityId(outcome.created[1].0))
        .expect("the text was created");
    match &text.geometry {
        SemanticGeometry::Text {
            text,
            position,
            height,
            rotation,
            ..
        } => {
            assert_eq!(text, "Roof");
            assert_eq!(*position, point(1.0, 2.0));
            assert_eq!(*height, 2.5);
            assert_eq!(*rotation, 0.0);
        }
        other => panic!("expected text, got {other:?}"),
    }
    assert_eq!(text.object.type_key, "AcDbText");
}
#[test]
pub(crate) fn degenerate_polyline_and_text_inserts_are_refused_before_commit() {
    let mut core = core();
    let revision = core.drawing().unwrap().revision();

    let refused = [
        NewEntity::Polyline {
            points: vec![point(0.0, 0.0)],
            closed: false,
        },
        NewEntity::Polyline {
            points: vec![point(0.0, 0.0), point(0.0, 0.0)],
            closed: false,
        },
        NewEntity::Polyline {
            points: vec![point(0.0, 0.0), point(1.0, 0.0)],
            closed: true,
        },
        NewEntity::Text {
            value: "   ".into(),
            origin: point(0.0, 0.0),
            height: 2.5,
            rotation: 0.0,
        },
        NewEntity::Text {
            value: "Roof".into(),
            origin: point(0.0, 0.0),
            height: 0.0,
            rotation: 0.0,
        },
    ];
    for entity in refused {
        let error = commit(
            &mut core,
            vec![EntityEdit::Insert {
                layer: LayerId(0),
                space: SpaceId::Model,
                entity,
            }],
        )
        .expect_err("the insert must be refused");
        assert!(matches!(error, CadError::InvalidInput(_)), "got {error:?}");
        assert_eq!(
            core.drawing().unwrap().revision(),
            revision,
            "a refused insert never advances the revision"
        );
    }
}
