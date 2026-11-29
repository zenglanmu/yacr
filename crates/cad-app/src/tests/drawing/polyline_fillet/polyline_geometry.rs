#![allow(unused_imports, unused_macros)]
use super::*;

pub(crate) fn polyline_geometry(
    points: Vec<Point3>,
    bulges: Vec<f64>,
    closed: bool,
) -> SemanticGeometry {
    SemanticGeometry::Polyline {
        points,
        bulges,
        closed,
        width: 0.0,
    }
}
/// A drawing with layer 0, a second layer `5`, the polyline under test (entity 1)
/// and a LINE (entity 2) for the wrong-kind refusal.
pub(crate) fn polyline_app(
    points: Vec<Point3>,
    bulges: Vec<f64>,
    closed: bool,
) -> (Application, SessionState) {
    let mut b = DrawingDatabaseBuilder::new(DatabaseId(1));
    for (id, name) in [(LayerId(0), "0"), (LayerId(5), "CORNER")] {
        b.insert_layer(Layer {
            id,
            name: name.into(),
            visible: true,
        })
        .unwrap();
    }
    let mut polyline = ent(1, polyline_geometry(points, bulges, closed), 0);
    polyline.object.type_key = "AcDbPolyline".into();
    b.insert_entity(polyline).unwrap();
    b.insert_entity(ent(
        2,
        SemanticGeometry::Line {
            start: point(0.0, 0.0),
            end: point(10.0, 0.0),
        },
        1,
    ))
    .unwrap();
    let mut other = ent(
        3,
        polyline_geometry(
            vec![point(0.0, 0.0), point(5.0, 0.0), point(5.0, 5.0)],
            vec![0.0, 0.0, 0.0],
            false,
        ),
        2,
    );
    other.object.type_key = "AcDbPolyline".into();
    other.layer = LayerId(5);
    b.insert_entity(other).unwrap();
    let drawing = b.finish().unwrap();
    let mut app = Application::new();
    app.workspace.documents.insert(
        DocumentId(1),
        document_with(drawing, DocumentIdentity::Sha256([41u8; 32])),
    );
    app.workspace.viewports.insert(
        ViewportId(1),
        Viewport::new(ViewportId(1), DocumentId(1), [800.0, 600.0]),
    );
    (app, SessionState::new(DocumentId(1), AppMode::Work))
}
/// An L-shaped open polyline with two interior corners:
/// `(0,0) → (20,0) → (20,20) → (40,20)`.
pub(crate) fn l_polyline_app() -> (Application, SessionState) {
    polyline_app(
        vec![
            point(0.0, 0.0),
            point(20.0, 0.0),
            point(20.0, 20.0),
            point(40.0, 20.0),
        ],
        vec![0.0; 4],
        false,
    )
}
pub(crate) fn set_number(session: &mut SessionState, parameter: ToolParameter, value: f64) {
    session
        .set_tool_parameter(parameter, ToolValue::Number(value))
        .unwrap_or_else(|error| panic!("{parameter:?} = {value} refused: {error}"));
}
pub(crate) fn select(app: &mut Application, session: &mut SessionState, entities: &[u128]) {
    execute(
        app,
        session,
        CommandId::Select,
        CommandPayload::Selection(entities.iter().copied().map(ref_of).collect()),
    )
    .unwrap();
}
pub(crate) fn stored_polyline(app: &Application, entity: u128) -> (Vec<Point3>, Vec<f64>, bool) {
    match &app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity(EntityId(entity))
        .unwrap_or_else(|| panic!("entity {entity} must exist"))
        .geometry
    {
        SemanticGeometry::Polyline {
            points,
            bulges,
            closed,
            ..
        } => (points.clone(), bulges.clone(), *closed),
        other => panic!("expected an LWPOLYLINE, got {other:?}"),
    }
}
pub(crate) fn stored_entity(app: &Application, entity: u128) -> DbEntity {
    app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity(EntityId(entity))
        .unwrap_or_else(|| panic!("entity {entity} must exist"))
        .clone()
}
pub(crate) fn undo_depth(app: &Application) -> usize {
    app.history
        .get(&DocumentId(1))
        .map(|history| history.undo_depth())
        .unwrap_or(0)
}
pub(crate) fn assert_close(actual: Point3, expected: Point3, label: &str) {
    assert!(
        (actual.x - expected.x).abs() < 1e-9
            && (actual.y - expected.y).abs() < 1e-9
            && (actual.z - expected.z).abs() < 1e-9,
        "{label}: expected {expected:?}, got {actual:?}"
    );
}
pub(crate) fn assert_points(actual: &[Point3], expected: &[Point3]) {
    assert_eq!(actual.len(), expected.len(), "vertex count: {actual:?}");
    for (index, (a, b)) in actual.iter().zip(expected).enumerate() {
        assert_close(*a, *b, &format!("vertex {index}"));
    }
}
/// The runtime tolerance the corner construction uses.
pub(crate) fn tol() -> f64 {
    polyline_corner_tolerance()
}
#[test]
pub(crate) fn polyline_fillet_corner_matches_the_two_line_plan() {
    let radius = 2.0;
    let points = vec![point(10.0, 0.0), point(0.0, 0.0), point(0.0, 10.0)];
    let bulges = vec![0.0; 3];
    let plan = plan_polyline_corners(
        &points,
        &bulges,
        false,
        PolylineCornerSpec::Fillet { radius, trim: true },
        tol(),
    )
    .expect("the 90° corner is planable");
    let out_points = &plan.points;
    assert_eq!(out_points.len(), 4, "one corner adds exactly one vertex");
    assert_close(out_points[0], point(10.0, 0.0), "the start vertex");
    assert_close(out_points[1], point(2.0, 0.0), "t1");
    assert_close(out_points[2], point(0.0, 2.0), "t2");
    assert_close(out_points[3], point(0.0, 10.0), "the end vertex");

    let recovered = bulge_arc_geometry(
        out_points[1],
        out_points[2],
        plan.bulges[1],
        Point3 {
            x: 0.0,
            y: 0.0,
            z: 1.0,
        },
    )
    .expect("a non-zero bulge is an arc");
    let SemanticGeometry::Arc {
        center,
        radius: recovered_radius,
        sweep,
        ..
    } = recovered
    else {
        panic!("expected an ARC, got {recovered:?}");
    };

    let (first, second, inserted) = two_line_fillet_plan(
        (point(0.0, 0.0), point(10.0, 0.0)),
        point(8.0, 0.0),
        (point(0.0, 0.0), point(0.0, 10.0)),
        point(0.0, 8.0),
        radius,
        tol(),
    )
    .expect("the two-line plan is valid");
    let Some(SemanticGeometry::Arc {
        center: reference_center,
        radius: reference_radius,
        sweep: reference_sweep,
        ..
    }) = inserted
    else {
        panic!("the two-line FILLET must insert an ARC");
    };
    assert!(
        (center.x - reference_center.x).abs() < 1e-12
            && (center.y - reference_center.y).abs() < 1e-12,
        "centre {center:?} vs {reference_center:?}"
    );
    assert!(
        (recovered_radius - reference_radius).abs() < 1e-12,
        "radius {recovered_radius} vs {reference_radius}"
    );
    assert!(
        (sweep - reference_sweep).abs() < 1e-12,
        "sweep {sweep} vs {reference_sweep}"
    );
    let touched = |pair: (Point3, Point3), far: Point3| {
        let is_far = |p: Point3| (p.x - far.x).abs() < 1e-12 && (p.y - far.y).abs() < 1e-12;
        if is_far(pair.0) {
            pair.1
        } else {
            pair.0
        }
    };
    assert_close(out_points[1], touched(first, point(10.0, 0.0)), "parity t1");
    assert_close(
        out_points[2],
        touched(second, point(0.0, 10.0)),
        "parity t2",
    );
    assert_close(center, point(2.0, 2.0), "the fillet centre");
    assert!(sweep < 0.0, "a right turn takes the negative sweep");
}
#[test]
pub(crate) fn polyline_fillet_rounds_every_interior_corner_in_one_undo_step() {
    let (mut app, mut session) = l_polyline_app();
    set_number(&mut session, ToolParameter::FilletRadius, 5.0);
    select(&mut app, &mut session, &[1]);
    let before = revision(&app);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::FilletPolyline,
        CommandPayload::None,
    )
    .expect("FILLET POLYLINE runs on the open two-corner polyline");

    assert_eq!(outcome.changes.as_ref().unwrap().changes.len(), 1);
    assert_eq!(outcome.objects, vec![ObjectId(1)]);
    assert_eq!(revision(&app).0, before.0 + 1);
    assert_eq!(undo_depth(&app), 1);
    assert_eq!(outcome.diagnostics[0].code, "drawing.fillet_polyline");

    // The two end segments are parallel (both horizontal), so no start/end
    // closure exists; 4 vertices with 2 interior corners ⇒ 6 vertices.
    let (points, bulges, closed) = stored_polyline(&app, 1);
    assert!(!closed, "parallel end segments cannot close the polyline");
    assert_eq!(bulges.len(), points.len(), "one bulge per vertex");
    assert_points(
        &points,
        &[
            point(0.0, 0.0),
            point(15.0, 0.0),
            point(20.0, 5.0),
            point(20.0, 15.0),
            point(25.0, 20.0),
            point(40.0, 20.0),
        ],
    );
    assert!(bulges[1] > 0.0, "a left turn takes a positive bulge");
    assert!(bulges[3] < 0.0, "a right turn takes a negative bulge");
    let normal = Point3 {
        x: 0.0,
        y: 0.0,
        z: 1.0,
    };
    for (segment, centre) in [(1usize, point(15.0, 5.0)), (3usize, point(25.0, 15.0))] {
        let recovered = bulge_arc_geometry(
            points[segment],
            points[segment + 1],
            bulges[segment],
            normal,
        )
        .expect("a non-zero bulge is an arc");
        let SemanticGeometry::Arc {
            center,
            radius,
            sweep,
            ..
        } = recovered
        else {
            panic!("expected an ARC, got {recovered:?}");
        };
        assert_close(center, centre, "arc centre");
        assert!((radius - 5.0).abs() < 1e-9, "arc radius {radius}");
        assert!((sweep.abs() - std::f64::consts::FRAC_PI_2).abs() < 1e-9);
    }
    for index in [0usize, 2, 4] {
        assert_eq!(bulges[index], 0.0, "segment {index} stays straight");
    }

    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .unwrap();
    let (restored, restored_bulges, restored_closed) = stored_polyline(&app, 1);
    assert!(!restored_closed);
    assert_points(
        &restored,
        &[
            point(0.0, 0.0),
            point(20.0, 0.0),
            point(20.0, 20.0),
            point(40.0, 20.0),
        ],
    );
    assert_eq!(restored_bulges, vec![0.0; 4]);
}
#[test]
pub(crate) fn polyline_chamfer_splits_a_on_the_incoming_and_b_on_the_outgoing_arm() {
    let (mut app, mut session) = l_polyline_app();
    set_number(&mut session, ToolParameter::ChamferDistanceA, 2.0);
    set_number(&mut session, ToolParameter::ChamferDistanceB, 3.0);
    select(&mut app, &mut session, &[1]);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::ChamferPolyline,
        CommandPayload::None,
    )
    .expect("CHAMFER POLYLINE runs on the open two-corner polyline");
    assert_eq!(outcome.diagnostics[0].code, "drawing.chamfer_polyline");
    assert_eq!(undo_depth(&app), 1);

    let (points, bulges, closed) = stored_polyline(&app, 1);
    assert!(!closed);
    assert_points(
        &points,
        &[
            point(0.0, 0.0),
            point(18.0, 0.0),
            point(20.0, 3.0),
            point(20.0, 18.0),
            point(23.0, 20.0),
            point(40.0, 20.0),
        ],
    );
    assert_close(points[1], point(18.0, 0.0), "A on the incoming arm");
    for index in [1usize, 3] {
        assert_eq!(
            bulges[index], 0.0,
            "a chamfer joins with a straight segment"
        );
    }
}
#[test]
pub(crate) fn polyline_fillet_supports_a_closed_polyline() {
    let (mut app, mut session) = polyline_app(
        vec![
            point(0.0, 0.0),
            point(20.0, 0.0),
            point(20.0, 20.0),
            point(0.0, 20.0),
        ],
        vec![0.0; 4],
        true,
    );
    set_number(&mut session, ToolParameter::FilletRadius, 2.0);
    select(&mut app, &mut session, &[1]);
    execute(
        &mut app,
        &mut session,
        CommandId::FilletPolyline,
        CommandPayload::None,
    )
    .expect("a closed polyline rounds every wrap-around corner");
    let (points, bulges, closed) = stored_polyline(&app, 1);
    assert!(closed, "the rewrite keeps the polyline closed");
    assert_eq!(points.len(), 8, "four corners add one vertex each");
    assert_eq!(bulges.len(), points.len());
    assert_points(
        &points,
        &[
            point(2.0, 0.0),
            point(18.0, 0.0),
            point(20.0, 2.0),
            point(20.0, 18.0),
            point(18.0, 20.0),
            point(2.0, 20.0),
            point(0.0, 18.0),
            point(0.0, 2.0),
        ],
    );
}
