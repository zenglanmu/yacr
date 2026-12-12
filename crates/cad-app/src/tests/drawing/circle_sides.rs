//! `CIRCLE` side count: `0` keeps the analytic circle; `3..=1024` commits a
//! segmented closed polyline (SketchUp's circle representation).
//!
//! The channel is the session `circleSides` parameter the concept Measurements
//! box projects while CIRCLE is active.

use super::*;

fn p(x: f64, y: f64) -> Point3 {
    Point3 { x, y, z: 0.0 }
}

fn run(app: &mut Application, session: &mut SessionState, sides: f64) -> CadResult<CommandOutcome> {
    // The command layer reads the session channel directly; a live capture is the
    // UI's way to fill it, so the contract test forces the same value without
    // arming a tool.
    session.force_tool_parameter(
        crate::ToolParameter::CircleSides,
        crate::ToolValue::Number(sides),
    );
    app.execute(
        session,
        command(
            CommandId::CreateCircle,
            CommandPayload::Points(vec![p(0.0, 0.0), p(5.0, 0.0)]),
        ),
    )
}

fn stored(app: &Application, id: EntityId) -> SemanticGeometry {
    app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity(id)
        .expect("the created row")
        .geometry
        .clone()
}

#[test]
fn a_positive_side_count_commits_a_closed_segmented_polyline() {
    let (mut app, mut session) = application_with_document();
    let before = app.workspace.documents[&DocumentId(1)].drawing.revision();
    let outcome = run(&mut app, &mut session, 8.0).expect("segmented circle");
    assert_eq!(outcome.objects.len(), 1);
    assert_eq!(
        app.workspace.documents[&DocumentId(1)].drawing.revision().0,
        before.0 + 1,
        "one revision"
    );
    assert!(app.can_undo(&DocumentId(1)), "one undo step");
    let geometry = stored(&app, EntityId(outcome.objects[0].0));
    let SemanticGeometry::Polyline {
        points,
        closed,
        bulges,
        ..
    } = geometry
    else {
        panic!("a positive side count must store a polyline, got {geometry:?}");
    };
    assert!(closed, "the segmented circle is closed");
    assert_eq!(points.len(), 8, "one vertex per side");
    assert_eq!(bulges, vec![0.0; 8], "straight segments, not bulged arcs");
    for point in &points {
        let radius = point.x.hypot(point.y);
        assert!((radius - 5.0).abs() < 1e-9, "{point:?}");
    }
}

#[test]
fn zero_sides_keeps_the_analytic_circle() {
    let (mut app, mut session) = application_with_document();
    let outcome = run(&mut app, &mut session, 0.0).expect("analytic circle");
    let geometry = stored(&app, EntityId(outcome.objects[0].0));
    match geometry {
        SemanticGeometry::Circle { radius, .. } => assert!((radius - 5.0).abs() < 1e-9),
        other => panic!("side count 0 must keep the analytic circle, got {other:?}"),
    }
}
