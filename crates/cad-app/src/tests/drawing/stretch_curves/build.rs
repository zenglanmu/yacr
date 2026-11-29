#![allow(unused_imports, unused_macros)]
use super::*;

/// Build a drawing with layer 0 plus the given entities.
pub(crate) fn build(entities: Vec<DbEntity>) -> (Application, SessionState) {
    let mut b = DrawingDatabaseBuilder::new(DatabaseId(1));
    b.insert_layer(Layer {
        id: LayerId(0),
        name: "0".into(),
        visible: true,
    })
    .unwrap();
    for entity in entities {
        b.insert_entity(entity).unwrap();
    }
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
    (app, SessionState::new(DocumentId(1), AppMode::Work))
}
/// The two opposite corners of a crossing window, as the **canvas logical**
/// corners the payload expects, from the two world corners a test thinks in.
pub(crate) fn window(a: Point3, b: Point3) -> [[f64; 2]; 2] {
    let vp = Viewport::new(ViewportId(1), DocumentId(1), [800.0, 600.0]);
    let size = vp.logical_size;
    let to_logical = |world: Point3| {
        vp.camera
            .world_to_screen(world, size)
            .expect("finite world point")
    };
    [to_logical(a), to_logical(b)]
}
pub(crate) fn stretch(
    app: &mut Application,
    session: &mut SessionState,
    rect: [[f64; 2]; 2],
    base: Point3,
    delta: Point3,
) -> CadResult<CommandOutcome> {
    execute(
        app,
        session,
        CommandId::StretchEntities,
        CommandPayload::Stretch {
            rect_logical: rect,
            base,
            delta,
        },
    )
}
pub(crate) fn undo_depth(app: &Application) -> usize {
    app.history
        .get(&DocumentId(1))
        .map(|history| history.undo_depth())
        .unwrap_or(0)
}
pub(crate) fn geometry_of(app: &Application, id: u128) -> SemanticGeometry {
    app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity(EntityId(id))
        .unwrap()
        .geometry
        .clone()
}
pub(crate) fn has_code(outcome: &CommandOutcome, code: &str) -> bool {
    outcome.diagnostics.iter().any(|d| d.code == code)
}
pub(crate) fn linear_of(app: &Application, id: u128) -> (Point3, Point3) {
    match geometry_of(app, id) {
        SemanticGeometry::Line { start, end } => (start, end),
        other => panic!("expected a line, got {other:?}"),
    }
}
pub(crate) fn polyline_of(app: &Application, id: u128) -> (Vec<Point3>, Vec<f64>, bool) {
    match geometry_of(app, id) {
        SemanticGeometry::Polyline {
            points,
            bulges,
            closed,
            ..
        } => (points, bulges, closed),
        other => panic!("expected a polyline, got {other:?}"),
    }
}
pub(crate) fn circle_of(app: &Application, id: u128) -> (Point3, f64) {
    match geometry_of(app, id) {
        SemanticGeometry::Circle { center, radius, .. } => (center, radius),
        other => panic!("expected a circle, got {other:?}"),
    }
}
/// The full stored spline definition, cloned out for bit-exact comparison.
pub(crate) fn spline_of(app: &Application, id: u128) -> (u32, Vec<f64>, Vec<Point3>, Vec<f64>) {
    match geometry_of(app, id) {
        SemanticGeometry::Spline {
            degree,
            knots,
            control_points,
            weights,
            ..
        } => (degree, knots, control_points, weights),
        other => panic!("expected a spline, got {other:?}"),
    }
}
/// The full stored arc definition, cloned out for bit-exact comparison.
pub(crate) fn arc_of(app: &Application, id: u128) -> (Point3, Point3, f64, f64, f64) {
    match geometry_of(app, id) {
        SemanticGeometry::Arc {
            center,
            normal,
            radius,
            start,
            sweep,
        } => (center, normal, radius, start, sweep),
        other => panic!("expected an arc, got {other:?}"),
    }
}
/// Degree-2 clamped spline along +X: control points `(0,0) (2,0) (4,0) (6,0)`,
/// so both a "contains only some control points" window and a "crosses the curve
/// with no control point inside" window are easy to express.
pub(crate) fn spline_geometry() -> SemanticGeometry {
    SemanticGeometry::Spline {
        degree: 2,
        knots: vec![0.0, 0.0, 0.0, 1.0, 2.0, 2.0, 2.0],
        control_points: vec![
            point(0.0, 0.0),
            point(2.0, 0.0),
            point(4.0, 0.0),
            point(6.0, 0.0),
        ],
        weights: vec![1.0, 1.0, 1.0, 1.0],
        closed: false,
    }
}
/// A `+Z` arc centred at `(5, 5)`, radius `3`, `start = 0`, `sweep = π/2`, so its
/// start point is exactly `(8, 5)` and its end point exactly `(5, 8)`
/// (`arbitrary_axis(+Z)` gives `ax = +X`, `ay = +Y`).
pub(crate) fn arc_geometry(sweep: f64) -> SemanticGeometry {
    SemanticGeometry::Arc {
        center: point(5.0, 5.0),
        normal: p3(0.0, 0.0, 1.0),
        radius: 3.0,
        start: 0.0,
        sweep,
    }
}

// ---------------------------------------------------------------------------
// SPLINE
// ---------------------------------------------------------------------------
#[test]
pub(crate) fn stretch_spline_partial_moves_only_the_control_points_inside_the_window() {
    let original = spline_geometry();
    let (mut app, mut session) = build(vec![ent(1, original.clone(), 0)]);
    let before = revision(&app);

    // Contains (0,0) and (2,0); the curve passes through the window, so the
    // enclosure is Partial. The two out-of-window control points stay put.
    let outcome = stretch(
        &mut app,
        &mut session,
        window(point(-0.5, -1.0), point(3.0, 1.0)),
        point(0.0, 0.0),
        point(1.0, 2.0),
    )
    .unwrap();

    let (degree, knots, control_points, weights) = spline_of(&app, 1);
    assert_eq!(degree, 2, "the degree is copied verbatim");
    assert_eq!(
        knots,
        vec![0.0, 0.0, 0.0, 1.0, 2.0, 2.0, 2.0],
        "the knot vector is copied verbatim"
    );
    assert_eq!(
        weights,
        vec![1.0, 1.0, 1.0, 1.0],
        "the weights are copied verbatim"
    );
    // Each in-window control point moved by exactly the delta, bit for bit.
    assert_eq!(control_points[0], point(1.0, 2.0));
    assert_eq!(control_points[1], point(3.0, 2.0));
    // Each out-of-window control point is the stored point, bit for bit.
    assert_eq!(control_points[2], point(4.0, 0.0));
    assert_eq!(control_points[3], point(6.0, 0.0));

    // The moved definition is still a valid *write*: the knot/weight relations
    // `cad-db` enforces still hold, so a partial stretch can never store a spline
    // the database would refuse.
    cad_db::validate_geometry(&geometry_of(&app, 1))
        .expect("the stretched spline is still a valid stored definition");

    assert_eq!(outcome.objects, vec![ObjectId(1)]);
    assert!(outcome.changes.is_some(), "one committed transaction");
    assert_eq!(revision(&app).0, before.0 + 1, "one transaction");
    assert_eq!(undo_depth(&app), 1, "one undo entry for one entity");
    assert!(
        has_code(&outcome, "drawing.stretch"),
        "{:?}",
        outcome.diagnostics
    );

    // The single undo entry restores the whole stored definition bit-exactly.
    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .unwrap();
    assert_eq!(geometry_of(&app, 1), original);
    assert_eq!(undo_depth(&app), 0);
}
#[test]
pub(crate) fn stretch_spline_fully_enclosed_moves_every_control_point_whole() {
    let (mut app, mut session) = build(vec![ent(1, spline_geometry(), 0)]);
    // The window contains the whole control hull (the curve lies inside it).
    stretch(
        &mut app,
        &mut session,
        window(point(-1.0, -1.0), point(7.0, 1.0)),
        point(0.0, 0.0),
        point(1.0, 2.0),
    )
    .unwrap();
    let (degree, knots, control_points, weights) = spline_of(&app, 1);
    assert_eq!(degree, 2);
    assert_eq!(knots, vec![0.0, 0.0, 0.0, 1.0, 2.0, 2.0, 2.0]);
    assert_eq!(weights, vec![1.0, 1.0, 1.0, 1.0]);
    assert_eq!(
        control_points,
        vec![
            point(1.0, 2.0),
            point(3.0, 2.0),
            point(5.0, 2.0),
            point(7.0, 2.0)
        ],
        "a fully enclosed spline is translated as a whole"
    );

    // …and it is exactly MOVE's result for the same displacement: one path
    // (`cad_db::transform_geometry`), no app-side spline exception. If STRETCH
    // kept a private control-point shift the two would still agree for a pure
    // translation, so this also pins the definition vectors (degree/knots/weights
    // are copies on both paths) and the stored validation.
    let (mut moved_app, mut moved_session) = build(vec![ent(1, spline_geometry(), 0)]);
    execute(
        &mut moved_app,
        &mut moved_session,
        CommandId::MoveEntities,
        CommandPayload::Move {
            refs: vec![ref_of(1)],
            delta: p3(1.0, 2.0, 0.0),
        },
    )
    .unwrap();
    assert_eq!(
        geometry_of(&app, 1),
        geometry_of(&moved_app, 1),
        "a fully enclosed STRETCH and a MOVE must not disagree"
    );
    cad_db::validate_geometry(&geometry_of(&app, 1))
        .expect("the wholly moved spline is a valid stored definition");
}
#[test]
pub(crate) fn stretch_spline_fully_enclosed_with_an_unindexable_definition_refuses_the_command() {
    // The app-side exception is gone, so an unindexable definition on the
    // full-enclosure path is refused by `cad-db`'s validated write (the transform
    // copies the counts, then `validate_geometry` refuses them) instead of by a
    // private pre-check. It is still a refusal with nothing written — never a
    // silent skip and never a fabricated repair.
    let original = SemanticGeometry::Spline {
        degree: 2,
        knots: vec![0.0, 0.0, 0.0, 1.0, 2.0, 2.0, 2.0],
        control_points: vec![
            point(0.0, 0.0),
            point(2.0, 0.0),
            point(4.0, 0.0),
            point(6.0, 0.0),
        ],
        weights: vec![1.0, 1.0, 1.0], // one weight short: not indexable
        closed: false,
    };
    let (mut app, mut session) = build(vec![ent(1, original.clone(), 0)]);
    let before = revision(&app);
    let error = stretch(
        &mut app,
        &mut session,
        window(point(-1.0, -1.0), point(7.0, 1.0)),
        point(0.0, 0.0),
        point(1.0, 2.0),
    )
    .expect_err("an unindexable spline cannot be written");
    assert!(
        error
            .to_string()
            .contains(cad_db::REASON_SPLINE_WEIGHT_COUNT),
        "{error}"
    );
    assert_eq!(revision(&app), before);
    assert_eq!(undo_depth(&app), 0);
    assert_eq!(geometry_of(&app, 1), original, "nothing is written");
}
#[test]
pub(crate) fn move_spline_succeeds_with_one_transform_change_and_a_bit_exact_undo() {
    let original = spline_geometry();
    let (mut app, mut session) = build(vec![ent(1, original.clone(), 0)]);
    let before = revision(&app);

    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::MoveEntities,
        CommandPayload::Move {
            refs: vec![ref_of(1)],
            delta: p3(1.5, -2.5, 0.0),
        },
    )
    .expect("MOVE now transforms a spline");

    // Geometry: every control point translated, the definition copied verbatim.
    let (degree, knots, control_points, weights) = spline_of(&app, 1);
    assert_eq!(degree, 2);
    assert_eq!(knots, vec![0.0, 0.0, 0.0, 1.0, 2.0, 2.0, 2.0]);
    assert_eq!(weights, vec![1.0, 1.0, 1.0, 1.0]);
    assert_eq!(
        control_points,
        vec![
            point(1.5, -2.5),
            point(3.5, -2.5),
            point(5.5, -2.5),
            point(7.5, -2.5)
        ]
    );
    cad_db::validate_geometry(&geometry_of(&app, 1))
        .expect("the moved spline is a valid stored definition");

    // Transactions: one committed ChangeSet, one update, carrying TRANSFORM.
    let changes = outcome.changes.as_ref().expect("one committed transaction");
    assert_eq!(
        changes.changes,
        vec![cad_db::ObjectChange::Update(
            ObjectId(1),
            cad_db::ChangeMask::GEOMETRY.union(cad_db::ChangeMask::TRANSFORM)
        )],
        "MOVE is a transform change of exactly one entity"
    );
    assert_eq!(revision(&app).0, before.0 + 1, "one transaction");
    assert_eq!(undo_depth(&app), 1, "one undo entry");

    // Undo restores the whole stored definition bit-exactly.
    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .unwrap();
    assert_eq!(geometry_of(&app, 1), original);
    assert_eq!(undo_depth(&app), 0);
}
