//! `ARC2POINT` (SketchUp 2 Point Arc) command contracts.
//!
//! The first two picks are the chord; the third is the bulge point whose
//! perpendicular distance from the chord is the arc's sagitta. The command
//! derives the on-arc midpoint and reuses the one circumcircle construction ARC
//! uses, then writes one `AcDbArc` in one transaction / one undo step.

use super::*;

fn p(x: f64, y: f64, z: f64) -> Point3 {
    Point3 { x, y, z }
}

fn revision(app: &Application) -> Revision {
    app.workspace.documents[&DocumentId(1)].drawing.revision()
}

fn run(
    app: &mut Application,
    session: &mut SessionState,
    points: Vec<Point3>,
) -> CadResult<CommandOutcome> {
    app.execute(
        session,
        command(CommandId::CreateArc2Point, CommandPayload::Points(points)),
    )
}

fn stored_arc(app: &Application, id: EntityId) -> (Point3, f64, f64) {
    let entity = app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity(id)
        .expect("the arc row");
    match &entity.geometry {
        SemanticGeometry::Arc {
            center,
            radius,
            sweep,
            ..
        } => (*center, *radius, *sweep),
        other => panic!("expected an arc, got {other:?}"),
    }
}

fn refusal(error: CadError) -> String {
    match error {
        CadError::InvalidInput(text) | CadError::Unsupported(text) => text,
        other => panic!("expected a named refusal, got {other:?}"),
    }
}

#[test]
fn a_two_point_arc_uses_the_bulge_as_the_sagitta() {
    let (mut app, mut session) = application_with_document();
    let before = revision(&app);
    let outcome = run(
        &mut app,
        &mut session,
        vec![p(0.0, 0.0, 0.0), p(2.0, 0.0, 0.0), p(1.0, 1.0, 0.0)],
    )
    .expect("the arc is created");
    assert_eq!(outcome.objects.len(), 1);
    assert_eq!(revision(&app).0, before.0 + 1, "one revision");
    assert!(app.can_undo(&DocumentId(1)), "one undo step");

    let (center, radius, sweep) = stored_arc(&app, EntityId(outcome.objects[0].0));
    assert!((center.x - 1.0).abs() < 1e-9, "{center:?}");
    assert!(center.y.abs() < 1e-9, "{center:?}");
    assert!((radius - 1.0).abs() < 1e-9, "{radius}");
    assert!(sweep.abs() > 0.0, "the arc has a real sweep: {sweep}");
}

#[test]
fn the_bulge_side_selects_the_arc_direction() {
    let (mut app, mut session) = application_with_document();
    let above = run(
        &mut app,
        &mut session,
        vec![p(0.0, 0.0, 0.0), p(2.0, 0.0, 0.0), p(1.0, 1.0, 0.0)],
    )
    .expect("the upper arc");
    let (_, _, upper) = stored_arc(&app, EntityId(above.objects[0].0));
    let below = run(
        &mut app,
        &mut session,
        vec![p(0.0, 0.0, 0.0), p(2.0, 0.0, 0.0), p(1.0, -1.0, 0.0)],
    )
    .expect("the lower arc");
    let (_, _, lower) = stored_arc(&app, EntityId(below.objects[0].0));
    assert!(
        upper.signum() != lower.signum(),
        "the two bulge sides sweep opposite ways: {upper} vs {lower}"
    );
}

#[test]
fn a_two_point_arc_refuses_degenerate_picks_without_writing() {
    let (mut app, mut session) = application_with_document();
    let before = revision(&app);
    for (points, marker) in [
        (
            vec![p(0.0, 0.0, 0.0), p(0.0, 0.0, 0.0), p(1.0, 1.0, 0.0)],
            "arc2point.degenerate",
        ),
        (
            vec![p(0.0, 0.0, 0.0), p(2.0, 0.0, 0.0), p(1.0, 0.0, 0.0)],
            "arc2point.degenerate",
        ),
        (
            vec![p(0.0, 0.0, 0.0), p(f64::NAN, 0.0, 0.0), p(1.0, 1.0, 0.0)],
            "arc2point.degenerate",
        ),
        // Wrong payload length is refused too, never silently truncated.
        (
            vec![p(0.0, 0.0, 0.0), p(2.0, 0.0, 0.0)],
            "arc2point.degenerate",
        ),
    ] {
        let text = refusal(run(&mut app, &mut session, points).expect_err(marker));
        assert!(text.contains(marker), "{marker}: {text}");
    }
    assert_eq!(revision(&app), before, "refusals write nothing");
    assert!(
        !app.can_undo(&DocumentId(1)),
        "refusals record no undo step"
    );
}
