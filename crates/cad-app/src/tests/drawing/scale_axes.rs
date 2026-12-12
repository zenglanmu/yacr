//! `SCALE AXES <x> <y> <z>`: per-axis scale about the selection bounds centre.
//!
//! The affine transform is exact for the kinds the geometry layer can carry;
//! a circle/arc/ellipse is refused by name because a similarity-only stored
//! representation has no honest non-uniform image here.

use super::*;

fn point(x: f64, y: f64) -> Point3 {
    Point3 { x, y, z: 0.0 }
}

fn reference(id: EntityId) -> SelectionRef {
    SelectionRef {
        document: DocumentId(1),
        entity: id,
        instance: InstancePath::default(),
        sub_element: None,
    }
}

fn select(app: &mut Application, session: &mut SessionState, id: EntityId) {
    app.execute(
        session,
        command(
            CommandId::Select,
            CommandPayload::Selection(vec![reference(id)]),
        ),
    )
    .expect("select");
}

fn run(
    app: &mut Application,
    session: &mut SessionState,
    refs: Vec<SelectionRef>,
    factors: [f64; 3],
) -> CadResult<CommandOutcome> {
    app.execute(
        session,
        command(
            CommandId::ScaleAxes,
            CommandPayload::ScaleAxes { refs, factors },
        ),
    )
}

fn line(app: &mut Application, session: &mut SessionState) -> EntityId {
    app.execute(
        session,
        command(
            CommandId::CreateLine,
            CommandPayload::Points(vec![point(1.0, 1.0), point(3.0, 1.0)]),
        ),
    )
    .expect("the line");
    let id = app.workspace.documents[&DocumentId(1)]
        .drawing
        .model_space()
        .last()
        .expect("the line row")
        .id;
    select(app, session, id);
    id
}

fn line_ends(app: &Application, id: EntityId) -> (Point3, Point3) {
    match &app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity(id)
        .expect("the line")
        .geometry
    {
        SemanticGeometry::Line { start, end } => (*start, *end),
        other => panic!("expected a line, got {other:?}"),
    }
}

#[test]
fn a_per_axis_scale_changes_only_the_named_axis_about_the_bounds_centre() {
    let (mut app, mut session) = application_with_document();
    let id = line(&mut app, &mut session);
    let refs = session.selection.refs().to_vec();
    let before = app.workspace.documents[&DocumentId(1)].drawing.revision();
    let outcome = run(&mut app, &mut session, refs, [2.0, 1.0, 1.0]).expect("scale x");
    assert_eq!(
        app.workspace.documents[&DocumentId(1)].drawing.revision().0,
        before.0 + 1,
        "one revision"
    );
    assert!(app.can_undo(&DocumentId(1)), "one undo step");
    // The bounds centre is x = 2, so the line (1..3) maps to (0..4) when X
    // doubles; y is untouched.
    let _ = outcome;
    let (start, end) = line_ends(&app, id);
    assert!(
        (start.x - 0.0).abs() < 1e-9 && (start.y - 1.0).abs() < 1e-9,
        "{start:?}"
    );
    assert!(
        (end.x - 4.0).abs() < 1e-9 && (end.y - 1.0).abs() < 1e-9,
        "{end:?}"
    );
}

#[test]
fn a_per_axis_scale_refuses_an_empty_selection_or_a_non_positive_factor() {
    let (mut app, mut session) = application_with_document();
    let error =
        run(&mut app, &mut session, Vec::new(), [2.0, 1.0, 1.0]).expect_err("an empty selection");
    assert!(
        matches!(error, CadError::InvalidInput(ref text) if text.contains("at least one selected")),
        "{error:?}"
    );
    let id = line(&mut app, &mut session);
    for factors in [[0.0, 1.0, 1.0], [1.0, -1.0, 1.0], [1.0, 1.0, f64::NAN]] {
        let error = run(&mut app, &mut session, vec![reference(id)], factors)
            .expect_err("a non-positive factor");
        assert!(
            matches!(error, CadError::InvalidInput(ref text) if text.contains("positive and finite")),
            "{error:?}"
        );
    }
}

#[test]
fn a_per_axis_scale_refuses_a_circle_by_name_instead_of_approximating() {
    let (mut app, mut session) = application_with_document();
    app.execute(
        &mut session,
        command(
            CommandId::CreateCircle,
            CommandPayload::Points(vec![point(0.0, 0.0), point(5.0, 0.0)]),
        ),
    )
    .expect("the circle");
    let id = app.workspace.documents[&DocumentId(1)]
        .drawing
        .model_space()
        .last()
        .expect("the circle row")
        .id;
    select(&mut app, &mut session, id);
    let error = run(&mut app, &mut session, vec![reference(id)], [2.0, 1.0, 1.0])
        .expect_err("a non-uniform circle image is not representable");
    assert!(
        matches!(error, CadError::Unsupported(ref text) if text.contains("circle")),
        "{error:?}"
    );
}
