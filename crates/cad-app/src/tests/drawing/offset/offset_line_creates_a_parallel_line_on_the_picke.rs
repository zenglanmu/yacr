#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn offset_line_creates_a_parallel_line_on_the_picked_side() {
    let (mut app, mut session) = drawing_app();
    let before = app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity_count();
    // Source line (0,0)->(10,0); pick above => parallel line at y = 3.
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::OffsetEntity,
        CommandPayload::Offset {
            refs: vec![ref_of(1)],
            side_point: point(5.0, 3.0),
        },
    )
    .unwrap();
    assert_eq!(outcome.diagnostics[0].code, "drawing.offset");
    let created = EntityId(outcome.objects[0].0);
    assert_ne!(created, EntityId(1), "fresh id");
    assert_eq!(
        app.workspace.documents[&DocumentId(1)]
            .drawing
            .entity_count(),
        before + 1
    );
    match &app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity(created)
        .unwrap()
        .geometry
    {
        SemanticGeometry::Line { start, end } => {
            assert!(
                start.x.abs() < 1e-9 && (start.y - 3.0).abs() < 1e-9,
                "{start:?}"
            );
            assert!(
                (end.x - 10.0).abs() < 1e-9 && (end.y - 3.0).abs() < 1e-9,
                "{end:?}"
            );
        }
        other => panic!("expected a line, got {other:?}"),
    }
    // The source is untouched.
    match &app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity(EntityId(1))
        .unwrap()
        .geometry
    {
        SemanticGeometry::Line { end, .. } => {
            assert!((end.x - 10.0).abs() < 1e-9 && end.y.abs() < 1e-9)
        }
        other => panic!("expected a line, got {other:?}"),
    }
    // Exactly one undo step was recorded.
    assert_eq!(
        app.history
            .get(&DocumentId(1))
            .map(|h| h.undo_depth())
            .unwrap_or(0),
        1
    );

    // One undo removes the offset.
    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .unwrap();
    assert!(app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity(created)
        .is_none());
    assert_eq!(
        app.workspace.documents[&DocumentId(1)]
            .drawing
            .entity_count(),
        before
    );
    // Redo restores the same offset geometry.
    execute(
        &mut app,
        &mut session,
        CommandId::Redo,
        CommandPayload::None,
    )
    .unwrap();
    match &app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity(created)
        .unwrap()
        .geometry
    {
        SemanticGeometry::Line { end, .. } => assert!((end.y - 3.0).abs() < 1e-9),
        other => panic!("expected a line, got {other:?}"),
    }
}
#[test]
pub(crate) fn offset_line_on_the_opposite_side() {
    let (mut app, mut session) = drawing_app();
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::OffsetEntity,
        CommandPayload::Offset {
            refs: vec![ref_of(1)],
            side_point: point(5.0, -3.0),
        },
    )
    .unwrap();
    let created = EntityId(outcome.objects[0].0);
    match &app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity(created)
        .unwrap()
        .geometry
    {
        SemanticGeometry::Line { start, end } => {
            assert!((start.y + 3.0).abs() < 1e-9, "{start:?}");
            assert!((end.y + 3.0).abs() < 1e-9, "{end:?}");
        }
        other => panic!("expected a line, got {other:?}"),
    }
}
#[test]
pub(crate) fn offset_line_with_a_point_on_the_line_is_refused() {
    let (mut app, mut session) = drawing_app();
    let rev = revision(&app);
    let err = execute(
        &mut app,
        &mut session,
        CommandId::OffsetEntity,
        CommandPayload::Offset {
            refs: vec![ref_of(1)],
            side_point: point(5.0, 0.0),
        },
    )
    .unwrap_err();
    assert!(matches!(err, CadError::InvalidInput(_)));
    assert_eq!(revision(&app), rev);
}
#[test]
pub(crate) fn offset_requires_exactly_one_selection() {
    let (mut app, mut session) = drawing_app();
    let rev = revision(&app);
    for refs in [Vec::new(), vec![ref_of(1), ref_of(2)]] {
        let err = execute(
            &mut app,
            &mut session,
            CommandId::OffsetEntity,
            CommandPayload::Offset {
                refs,
                side_point: point(5.0, 3.0),
            },
        )
        .unwrap_err();
        assert!(matches!(err, CadError::InvalidInput(_)));
        assert_eq!(revision(&app), rev);
    }
}
#[test]
pub(crate) fn offset_is_refused_in_viewer() {
    let (mut app, _) = drawing_app();
    let mut viewer = SessionState::new(DocumentId(1), AppMode::Viewer);
    execute(
        &mut app,
        &mut viewer,
        CommandId::Select,
        CommandPayload::Selection(vec![ref_of(1)]),
    )
    .unwrap();
    let err = execute(
        &mut app,
        &mut viewer,
        CommandId::OffsetEntity,
        CommandPayload::Offset {
            refs: vec![ref_of(1)],
            side_point: point(5.0, 3.0),
        },
    )
    .unwrap_err();
    assert_eq!(err, CadError::PermissionDenied);
}
#[test]
pub(crate) fn offset_circle_grows_outward_and_shrinks_inward() {
    let circle_app = || {
        let mut b = DrawingDatabaseBuilder::new(DatabaseId(1));
        b.insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
        b.insert_entity(ent(
            1,
            SemanticGeometry::Circle {
                center: point(0.0, 0.0),
                normal: p3(0.0, 0.0, 1.0),
                radius: 5.0,
            },
            0,
        ))
        .unwrap();
        let drawing = b.finish().unwrap();
        let mut app = Application::new();
        app.workspace.documents.insert(
            DocumentId(1),
            Document {
                id: DocumentId(1),
                drawing: Arc::new(drawing),
                identity: DocumentIdentity::Sha256([7u8; 32]),
                units: UnitContext::drawing_units(),
                resource_keys: Vec::new(),
                compat: Vec::new(),
                sources: Vec::new(),
                persistence: crate::PersistenceState::untitled(),
            },
        );
        app.workspace.viewports.insert(
            ViewportId(1),
            Viewport::new(ViewportId(1), DocumentId(1), [800.0, 600.0]),
        );
        app
    };

    // Outside the circle grows the radius to |point - centre| = 8.
    let mut app = circle_app();
    let mut session = SessionState::new(DocumentId(1), AppMode::Work);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::OffsetEntity,
        CommandPayload::Offset {
            refs: vec![ref_of(1)],
            side_point: point(0.0, 8.0),
        },
    )
    .unwrap();
    match &app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity(EntityId(outcome.objects[0].0))
        .unwrap()
        .geometry
    {
        SemanticGeometry::Circle { radius, .. } => assert!((radius - 8.0).abs() < 1e-9),
        other => panic!("expected a circle, got {other:?}"),
    }

    // Inside shrinks it to |point - centre| = 2.
    let mut app = circle_app();
    let mut session = SessionState::new(DocumentId(1), AppMode::Work);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::OffsetEntity,
        CommandPayload::Offset {
            refs: vec![ref_of(1)],
            side_point: point(0.0, 2.0),
        },
    )
    .unwrap();
    match &app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity(EntityId(outcome.objects[0].0))
        .unwrap()
        .geometry
    {
        SemanticGeometry::Circle { radius, .. } => assert!((radius - 2.0).abs() < 1e-9),
        other => panic!("expected a circle, got {other:?}"),
    }

    // A point at the centre, or on the circle (a zero offset), is refused.
    let mut app = circle_app();
    let mut session = SessionState::new(DocumentId(1), AppMode::Work);
    for side in [point(0.0, 0.0), point(0.0, 5.0)] {
        let rev = revision(&app);
        let err = execute(
            &mut app,
            &mut session,
            CommandId::OffsetEntity,
            CommandPayload::Offset {
                refs: vec![ref_of(1)],
                side_point: side,
            },
        )
        .unwrap_err();
        assert!(matches!(err, CadError::InvalidInput(_)), "{side:?}");
        assert_eq!(revision(&app), rev);
    }
}
#[test]
pub(crate) fn offset_refuses_unsupported_geometry() {
    let (mut app, mut session) = drawing_app();
    // Entity 3 is an INSERT: outside the subset and left on the generic arm.
    // (Entity 2 is an ARC and is supported since the ARC arm landed; the ARC
    // contract tests live in `offset_arc.rs`.)
    let count = app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity_count();
    let rev = revision(&app);
    let err = execute(
        &mut app,
        &mut session,
        CommandId::OffsetEntity,
        CommandPayload::Offset {
            refs: vec![ref_of(3)],
            side_point: point(5.0, 3.0),
        },
    )
    .unwrap_err();
    let message = match err {
        CadError::Unsupported(message) => message,
        other => panic!("expected an Unsupported refusal, got {other:?}"),
    };
    assert!(
        message.contains("LINE, CIRCLE, ARC, ELLIPSE, LWPOLYLINE and SPLINE"),
        "the generic refusal names the supported source set: {message}"
    );
    assert_eq!(revision(&app), rev);
    assert_eq!(
        app.workspace.documents[&DocumentId(1)]
            .drawing
            .entity_count(),
        count,
        "nothing may be created for an unsupported source"
    );
}
#[test]
pub(crate) fn offset_carries_the_source_render_attributes() {
    let attributes = non_default_attributes();
    let mut app = single_line_app(Some(attributes.clone()));
    let mut session = SessionState::new(DocumentId(1), AppMode::Work);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::OffsetEntity,
        CommandPayload::Offset {
            refs: vec![ref_of(1)],
            side_point: point(5.0, 3.0),
        },
    )
    .unwrap();
    let created = EntityId(outcome.objects[0].0);
    assert_eq!(
        app.workspace.documents[&DocumentId(1)]
            .drawing
            .entity_render_attributes(created),
        attributes,
        "the offset copy carries the source render attributes"
    );
}
/// Wrap a hand-built drawing in a one-document application.
pub(crate) fn app_with_drawing(drawing: DrawingDatabase) -> Application {
    let mut app = Application::new();
    app.workspace.documents.insert(
        DocumentId(1),
        Document {
            id: DocumentId(1),
            drawing: Arc::new(drawing),
            identity: DocumentIdentity::Sha256([9u8; 32]),
            units: UnitContext::drawing_units(),
            resource_keys: Vec::new(),
            compat: Vec::new(),
            sources: Vec::new(),
            persistence: crate::PersistenceState::untitled(),
        },
    );
    app.workspace.viewports.insert(
        ViewportId(1),
        Viewport::new(ViewportId(1), DocumentId(1), [800.0, 600.0]),
    );
    app
}
