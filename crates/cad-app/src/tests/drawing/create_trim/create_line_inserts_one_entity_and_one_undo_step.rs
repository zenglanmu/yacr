#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn create_line_inserts_one_entity_and_one_undo_step() {
    let (mut app, mut session) = drawing_app();
    let before = revision(&app);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::CreateLine,
        CommandPayload::Points(vec![point(0.0, 0.0), point(3.0, 4.0)]),
    )
    .unwrap();
    assert_eq!(outcome.objects.len(), 1);
    let oid = outcome.objects[0];
    let cs = outcome.changes.expect("change set");
    assert_eq!(cs.before, before);
    assert_eq!(cs.after.0, before.0 + 1);
    assert_eq!(cs.changes.len(), 1);
    let entity = app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity(EntityId(oid.0))
        .expect("new entity");
    match &entity.geometry {
        SemanticGeometry::Line { start, end } => {
            assert_eq!(*start, point(0.0, 0.0));
            assert_eq!(*end, point(3.0, 4.0));
        }
        other => panic!("expected a line, got {other:?}"),
    }
    assert_eq!(entity.layer, LayerId(0));
    assert_eq!(entity.space, SpaceId::Model);
    assert_eq!(entity.draw_order, 4, "next draw order after the seed set");
    assert!(app.can_undo(&DocumentId(1)));
    assert_eq!(app.history[&DocumentId(1)].undo_depth(), 1);

    // Undo removes the entity exactly, redo restores it.
    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .unwrap();
    assert!(app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity(EntityId(oid.0))
        .is_none());
    assert!(app.can_redo(&DocumentId(1)));
    execute(
        &mut app,
        &mut session,
        CommandId::Redo,
        CommandPayload::None,
    )
    .unwrap();
    assert!(app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity(EntityId(oid.0))
        .is_some());
}
#[test]
pub(crate) fn create_circle_uses_edge_distance_and_rejects_zero_radius() {
    let (mut app, mut session) = drawing_app();
    let before = revision(&app);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::CreateCircle,
        CommandPayload::Points(vec![point(0.0, 0.0), point(3.0, 4.0)]),
    )
    .unwrap();
    let oid = outcome.objects[0];
    match &app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity(EntityId(oid.0))
        .unwrap()
        .geometry
    {
        SemanticGeometry::Circle { radius, .. } => assert!((radius - 5.0).abs() < 1e-12),
        other => panic!("expected a circle, got {other:?}"),
    }
    assert_eq!(revision(&app).0, before.0 + 1);

    // A zero radius is an explicit error and changes nothing.
    let rev = revision(&app);
    let err = execute(
        &mut app,
        &mut session,
        CommandId::CreateCircle,
        CommandPayload::Points(vec![point(1.0, 1.0), point(1.0, 1.0)]),
    )
    .unwrap_err();
    assert!(matches!(err, CadError::InvalidInput(_)));
    assert_eq!(revision(&app), rev, "revision unchanged");
    assert_eq!(app.history[&DocumentId(1)].undo_depth(), 1);
}
#[test]
pub(crate) fn create_on_missing_layer_is_refused_without_change() {
    let (mut app, mut session) = drawing_app();
    let rev = revision(&app);
    execute(
        &mut app,
        &mut session,
        CommandId::SetActiveLayer,
        CommandPayload::ActiveLayer(LayerId(99)),
    )
    .unwrap();
    let err = execute(
        &mut app,
        &mut session,
        CommandId::CreateLine,
        CommandPayload::Points(vec![point(0.0, 0.0), point(1.0, 1.0)]),
    )
    .unwrap_err();
    assert!(matches!(err, CadError::InvalidInput(_)));
    assert_eq!(revision(&app), rev);
    assert!(!app.can_undo(&DocumentId(1)));
}
#[test]
pub(crate) fn move_insert_composes_its_transform() {
    let (mut app, mut session) = drawing_app();
    execute(
        &mut app,
        &mut session,
        CommandId::MoveEntities,
        CommandPayload::Move {
            refs: vec![ref_of(3)],
            delta: p3(1.0, 2.0, 0.0),
        },
    )
    .unwrap();
    let entity = app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity(EntityId(3))
        .unwrap();
    match &entity.geometry {
        SemanticGeometry::Insert { transform, .. } => {
            // Original translation (5,5,0) composed with (1,2,0) = (6,7,0).
            let moved = transform.apply_point(p3(0.0, 0.0, 0.0));
            assert!((moved.x - 6.0).abs() < 1e-9, "{moved:?}");
            assert!((moved.y - 7.0).abs() < 1e-9, "{moved:?}");
        }
        other => panic!("expected an insert, got {other:?}"),
    }
}
#[test]
pub(crate) fn trim_line_against_line_keeps_the_pick_side() {
    let (mut app, mut session) = drawing_app();
    // Target line entity 1: (0,0)->(10,0). Boundary: a vertical line at x=4.
    let boundary = ent(
        50,
        SemanticGeometry::Line {
            start: point(4.0, -1.0),
            end: point(4.0, 1.0),
        },
        5,
    );
    let mut b = DrawingDatabaseBuilder::new(DatabaseId(1));
    b.insert_layer(Layer {
        id: LayerId(0),
        name: "0".into(),
        visible: true,
    })
    .unwrap();
    for e in app.workspace.documents[&DocumentId(1)].drawing.entities() {
        b.insert_entity(e.clone()).unwrap();
    }
    b.insert_entity(boundary).unwrap();
    app.workspace
        .documents
        .get_mut(&DocumentId(1))
        .unwrap()
        .drawing = Arc::new(b.finish().unwrap());

    // Pick on the right half: keep (4,0)->(10,0).
    execute(
        &mut app,
        &mut session,
        CommandId::TrimEntity,
        CommandPayload::Trim {
            target: ref_of(1),
            boundary: vec![ref_of(50)],
            pick_point: point(8.0, 0.0),
        },
    )
    .unwrap();
    match &app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity(EntityId(1))
        .unwrap()
        .geometry
    {
        SemanticGeometry::Line { start, end } => {
            assert!((start.x - 4.0).abs() < 1e-6, "{start:?}");
            assert!((end.x - 10.0).abs() < 1e-6, "{end:?}");
        }
        other => panic!("expected a line, got {other:?}"),
    }
}
#[test]
pub(crate) fn trim_deletes_a_line_fully_inside_a_closed_boundary() {
    let (mut app, mut session) = drawing_app();
    // A closed square boundary from (0,0) to (10,10), target is a small
    // line entirely inside it.
    let mut b = DrawingDatabaseBuilder::new(DatabaseId(1));
    b.insert_layer(Layer {
        id: LayerId(0),
        name: "0".into(),
        visible: true,
    })
    .unwrap();
    b.insert_entity(ent(
        1,
        SemanticGeometry::Line {
            start: point(2.0, 2.0),
            end: point(4.0, 2.0),
        },
        0,
    ))
    .unwrap();
    b.insert_entity(ent(
        60,
        SemanticGeometry::Polyline {
            points: vec![
                point(0.0, 0.0),
                point(10.0, 0.0),
                point(10.0, 10.0),
                point(0.0, 10.0),
            ],
            bulges: vec![0.0, 0.0, 0.0, 0.0],
            closed: true,
            width: 0.0,
        },
        1,
    ))
    .unwrap();
    app.workspace
        .documents
        .get_mut(&DocumentId(1))
        .unwrap()
        .drawing = Arc::new(b.finish().unwrap());

    execute(
        &mut app,
        &mut session,
        CommandId::TrimEntity,
        CommandPayload::Trim {
            target: ref_of(1),
            boundary: vec![ref_of(60)],
            pick_point: point(3.0, 2.0),
        },
    )
    .unwrap();
    assert!(
        app.workspace.documents[&DocumentId(1)]
            .drawing
            .entity(EntityId(1))
            .is_none(),
        "fully contained line is removed"
    );

    // Undo restores the deleted line.
    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .unwrap();
    assert!(app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity(EntityId(1))
        .is_some());
}
#[test]
pub(crate) fn trim_arc_with_no_interior_cut_is_refused_and_changes_nothing() {
    // ARC targets are a supported TRIM target since the curved-cut widening. The
    // seed arc (centre (0,0), r 5, start 0, sweep 1 rad) is met by the seed line
    // only at its own start point (5,0), which is an endpoint rather than an
    // interior cut, so this still refuses — now as a plan-level `InvalidInput`,
    // not as an unsupported target type.
    let (mut app, mut session) = drawing_app();
    let rev = revision(&app);
    let depth = app
        .history
        .get(&DocumentId(1))
        .map(|h| h.undo_depth())
        .unwrap_or(0);
    let err = execute(
        &mut app,
        &mut session,
        CommandId::TrimEntity,
        CommandPayload::Trim {
            target: ref_of(2),
            boundary: vec![ref_of(1)],
            pick_point: point(1.0, 0.0),
        },
    )
    .unwrap_err();
    assert!(matches!(err, CadError::InvalidInput(_)), "{err:?}");
    assert_eq!(revision(&app), rev);
    assert_eq!(
        app.history
            .get(&DocumentId(1))
            .map(|h| h.undo_depth())
            .unwrap_or(0),
        depth
    );
}
#[test]
pub(crate) fn trim_refuses_an_unsupported_target_geometry() {
    // INSERT / SPLINE / Opaque targets stay an explicit `Unsupported` refusal.
    let (mut app, mut session) = drawing_app();
    let rev = revision(&app);
    let before = format!(
        "{:?}",
        app.workspace.documents[&DocumentId(1)]
            .drawing
            .entity(EntityId(3))
            .unwrap()
    );
    let err = execute(
        &mut app,
        &mut session,
        CommandId::TrimEntity,
        CommandPayload::Trim {
            target: ref_of(3),
            boundary: vec![ref_of(1)],
            pick_point: point(5.0, 5.0),
        },
    )
    .unwrap_err();
    assert!(matches!(err, CadError::Unsupported(_)), "{err:?}");
    assert!(err.to_string().contains("AcDbBlockReference"), "{err:?}");
    assert_eq!(revision(&app), rev);
    assert_eq!(
        before,
        format!(
            "{:?}",
            app.workspace.documents[&DocumentId(1)]
                .drawing
                .entity(EntityId(3))
                .unwrap()
        ),
        "an unsupported target must not be touched"
    );
}
#[test]
pub(crate) fn trim_with_no_intersection_is_reported_and_changes_nothing() {
    let (mut app, mut session) = drawing_app();
    // A parallel boundary far away: no cut, no containment.
    let boundary = ent(
        70,
        SemanticGeometry::Line {
            start: point(0.0, 5.0),
            end: point(10.0, 5.0),
        },
        5,
    );
    let mut b = DrawingDatabaseBuilder::new(DatabaseId(1));
    b.insert_layer(Layer {
        id: LayerId(0),
        name: "0".into(),
        visible: true,
    })
    .unwrap();
    for e in app.workspace.documents[&DocumentId(1)].drawing.entities() {
        b.insert_entity(e.clone()).unwrap();
    }
    b.insert_entity(boundary).unwrap();
    app.workspace
        .documents
        .get_mut(&DocumentId(1))
        .unwrap()
        .drawing = Arc::new(b.finish().unwrap());
    let rev = revision(&app);
    let err = execute(
        &mut app,
        &mut session,
        CommandId::TrimEntity,
        CommandPayload::Trim {
            target: ref_of(1),
            boundary: vec![ref_of(70)],
            pick_point: point(5.0, 0.0),
        },
    )
    .unwrap_err();
    assert!(matches!(err, CadError::InvalidInput(_)));
    assert_eq!(revision(&app), rev);
}
