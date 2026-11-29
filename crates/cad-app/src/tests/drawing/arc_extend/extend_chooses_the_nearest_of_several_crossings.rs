#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn extend_chooses_the_nearest_of_several_crossings() {
    // Two vertical boundaries beyond the end: the nearer (x=15) wins.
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
            start: point(0.0, 0.0),
            end: point(10.0, 0.0),
        },
        0,
    ))
    .unwrap();
    for (id, x) in [(60u128, 15.0f64), (61, 20.0)] {
        b.insert_entity(ent(
            id,
            SemanticGeometry::Line {
                start: point(x, -5.0),
                end: point(x, 5.0),
            },
            1,
        ))
        .unwrap();
    }
    let drawing = b.finish().unwrap();
    let mut app = Application::new();
    app.workspace.documents.insert(
        DocumentId(1),
        Document {
            id: DocumentId(1),
            drawing: Arc::new(drawing),
            identity: DocumentIdentity::Sha256([5u8; 32]),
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
    let mut session = SessionState::new(DocumentId(1), AppMode::Work);
    execute(
        &mut app,
        &mut session,
        CommandId::ExtendEntity,
        CommandPayload::Extend {
            target: ref_of(1),
            boundary: vec![ref_of(60), ref_of(61)],
            pick_point: point(9.0, 0.0),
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
            assert!((start.x - 0.0).abs() < 1e-9, "{start:?}");
            assert!((end.x - 15.0).abs() < 1e-9, "{end:?}");
        }
        other => panic!("expected a line, got {other:?}"),
    }
}
#[test]
pub(crate) fn extend_refuses_a_target_already_crossing_the_boundary() {
    // The boundary passes through the middle of the target (t = 0.5): the
    // target already crosses it, so it is not extendable.
    let boundary = ent(
        55,
        SemanticGeometry::Line {
            start: point(5.0, -5.0),
            end: point(5.0, 5.0),
        },
        1,
    );
    let mut app = line_and_boundary_app(boundary, None);
    let mut session = SessionState::new(DocumentId(1), AppMode::Work);
    let rev = revision(&app);
    let err = execute(
        &mut app,
        &mut session,
        CommandId::ExtendEntity,
        CommandPayload::Extend {
            target: ref_of(1),
            boundary: vec![ref_of(55)],
            pick_point: point(9.0, 0.0),
        },
    )
    .unwrap_err();
    assert!(matches!(err, CadError::InvalidInput(_)));
    assert_eq!(revision(&app), rev);
}
#[test]
pub(crate) fn extend_accepts_a_straight_lwpolyline_boundary() {
    // A straight LWPOLYLINE with two segments: the vertical one at x=20
    // extends the target's end.
    let boundary = ent(
        62,
        SemanticGeometry::Polyline {
            points: vec![point(20.0, -5.0), point(20.0, 5.0), point(25.0, 5.0)],
            bulges: vec![0.0, 0.0],
            closed: false,
            width: 0.0,
        },
        1,
    );
    let mut app = line_and_boundary_app(boundary, None);
    let mut session = SessionState::new(DocumentId(1), AppMode::Work);
    execute(
        &mut app,
        &mut session,
        CommandId::ExtendEntity,
        CommandPayload::Extend {
            target: ref_of(1),
            boundary: vec![ref_of(62)],
            pick_point: point(9.0, 0.0),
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
            assert!((start.x - 0.0).abs() < 1e-9, "{start:?}");
            assert!((end.x - 20.0).abs() < 1e-9, "{end:?}");
        }
        other => panic!("expected a line, got {other:?}"),
    }
}
#[test]
pub(crate) fn extend_refuses_an_unsupported_boundary_geometry() {
    // A CIRCLE boundary, a bulged LWPOLYLINE boundary and (since the sampled-cut
    // widening) a SPLINE boundary are supported — see `trim_extend_curves.rs` and
    // `trim_spline_boundary.rs`. A POINT is still an explicit `Unsupported`
    // refusal that changes nothing.
    let point_boundary = ent(65, SemanticGeometry::Point(point(20.0, 0.0)), 1);
    let mut app = line_and_boundary_app(point_boundary, None);
    let mut session = SessionState::new(DocumentId(1), AppMode::Work);
    let rev = revision(&app);
    let before = format!(
        "{:?}",
        app.workspace.documents[&DocumentId(1)]
            .drawing
            .entity(EntityId(1))
            .unwrap()
    );
    let err = execute(
        &mut app,
        &mut session,
        CommandId::ExtendEntity,
        CommandPayload::Extend {
            target: ref_of(1),
            boundary: vec![ref_of(65)],
            pick_point: point(9.0, 0.0),
        },
    )
    .unwrap_err();
    assert!(matches!(err, CadError::Unsupported(_)), "{err:?}");
    // The refusal names the offending kind and the accepted set.
    assert!(err.to_string().contains("AcDbPoint"), "{err:?}");
    assert!(err.to_string().contains("SPLINE"), "{err:?}");
    assert_eq!(revision(&app), rev);
    assert_eq!(
        before,
        format!(
            "{:?}",
            app.workspace.documents[&DocumentId(1)]
                .drawing
                .entity(EntityId(1))
                .unwrap()
        ),
        "a refused EXTEND must not touch the target"
    );
}
#[test]
pub(crate) fn create_arc_accepts_a_geometry_arc_payload() {
    let mut app = single_line_app(None);
    let mut session = SessionState::new(DocumentId(1), AppMode::Work);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::CreateArc,
        CommandPayload::Geometry(Box::new(SemanticGeometry::Arc {
            center: point(1.0, 2.0),
            normal: p3(0.0, 0.0, 1.0),
            radius: 3.0,
            start: 0.5,
            sweep: 1.25,
        })),
    )
    .unwrap();
    let arc_id = EntityId(outcome.objects[0].0);
    match &app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity(arc_id)
        .unwrap()
        .geometry
    {
        SemanticGeometry::Arc {
            center,
            radius,
            start,
            sweep,
            ..
        } => {
            assert!((center.x - 1.0).abs() < 1e-12);
            assert!((center.y - 2.0).abs() < 1e-12);
            assert!((radius - 3.0).abs() < 1e-12);
            assert!((start - 0.5).abs() < 1e-12);
            assert!((sweep - 1.25).abs() < 1e-12);
        }
        other => panic!("expected an arc, got {other:?}"),
    }
}
#[test]
pub(crate) fn create_arc_supports_a_positive_sweep_through_the_middle_point() {
    // (0,0) -> (5,-5) -> (10,0) is the lower semicircle; traversed
    // counter-clockwise (increasing angle), so the sweep is positive.
    let mut app = single_line_app(None);
    let mut session = SessionState::new(DocumentId(1), AppMode::Work);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::CreateArc,
        CommandPayload::Points(vec![point(0.0, 0.0), point(5.0, -5.0), point(10.0, 0.0)]),
    )
    .unwrap();
    let arc_id = EntityId(outcome.objects[0].0);
    match &app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity(arc_id)
        .unwrap()
        .geometry
    {
        SemanticGeometry::Arc {
            center,
            radius,
            sweep,
            ..
        } => {
            assert!((center.x - 5.0).abs() < 1e-9, "{center:?}");
            assert!((center.y - 0.0).abs() < 1e-9, "{center:?}");
            assert!((radius - 5.0).abs() < 1e-9, "{radius}");
            assert!((sweep - std::f64::consts::PI).abs() < 1e-9, "{sweep}");
        }
        other => panic!("expected an arc, got {other:?}"),
    }
}
