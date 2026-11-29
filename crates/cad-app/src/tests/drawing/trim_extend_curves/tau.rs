#![allow(unused_imports, unused_macros)]
use super::*;

pub(crate) const TAU: f64 = std::f64::consts::TAU;
/// A one-layer model-space document holding exactly `entities`.
pub(crate) fn app_of(mut entities: Vec<DbEntity>) -> Application {
    let mut b = DrawingDatabaseBuilder::new(DatabaseId(1));
    b.insert_layer(Layer {
        id: LayerId(0),
        name: "0".into(),
        visible: true,
    })
    .unwrap();
    for entity in entities.drain(..) {
        b.insert_entity(entity).unwrap();
    }
    let drawing = b.finish().unwrap();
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
pub(crate) fn circle(id: u128, center: Point3, radius: f64, order: i64) -> DbEntity {
    ent(
        id,
        SemanticGeometry::Circle {
            center,
            normal: p3(0.0, 0.0, 1.0),
            radius,
        },
        order,
    )
}
pub(crate) fn arc(
    id: u128,
    center: Point3,
    radius: f64,
    start: f64,
    sweep: f64,
    order: i64,
) -> DbEntity {
    ent(
        id,
        SemanticGeometry::Arc {
            center,
            normal: p3(0.0, 0.0, 1.0),
            radius,
            start,
            sweep,
        },
        order,
    )
}
pub(crate) fn line(id: u128, start: Point3, end: Point3, order: i64) -> DbEntity {
    ent(id, SemanticGeometry::Line { start, end }, order)
}
/// Everything a refusal must leave byte-identical: the revision, the entity count
/// and the debug form (all stored fields, including geometry) of every entity.
pub(crate) fn snapshot(app: &Application) -> (Revision, usize, String) {
    let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
    (
        drawing.revision(),
        drawing.entity_count(),
        format!("{:?}", drawing.entities().collect::<Vec<_>>()),
    )
}
pub(crate) fn geometry_of(app: &Application, id: u128) -> SemanticGeometry {
    app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity(EntityId(id))
        .unwrap_or_else(|| panic!("entity {id} must exist"))
        .geometry
        .clone()
}
pub(crate) fn expect_line(app: &Application, id: u128) -> (Point3, Point3) {
    match geometry_of(app, id) {
        SemanticGeometry::Line { start, end } => (start, end),
        other => panic!("expected a LINE, got {other:?}"),
    }
}
/// `(center, radius, start, sweep)` of an ARC.
pub(crate) fn expect_arc(app: &Application, id: u128) -> (Point3, f64, f64, f64) {
    match geometry_of(app, id) {
        SemanticGeometry::Arc {
            center,
            radius,
            start,
            sweep,
            ..
        } => (center, radius, start, sweep),
        other => panic!("expected an ARC, got {other:?}"),
    }
}
pub(crate) fn near(actual: f64, expected: f64) -> bool {
    (actual - expected).abs() <= 1e-9
}
/// Angles are equal modulo `TAU` (the arc parameter is only defined up to a full
/// turn, and TRIM re-normalises `start`).
pub(crate) fn angle_near(actual: f64, expected: f64) -> bool {
    let delta = (actual - expected).rem_euclid(TAU);
    delta.min(TAU - delta) <= 1e-9
}
pub(crate) fn undo_depth(app: &Application) -> usize {
    app.history
        .get(&DocumentId(1))
        .map(|history| history.undo_depth())
        .unwrap_or(0)
}
pub(crate) fn trim(
    app: &mut Application,
    target: u128,
    boundaries: &[u128],
    pick: Point3,
) -> CadResult<CommandOutcome> {
    let mut session = SessionState::new(DocumentId(1), AppMode::Work);
    execute(
        app,
        &mut session,
        CommandId::TrimEntity,
        CommandPayload::Trim {
            target: ref_of(target),
            boundary: boundaries.iter().map(|id| ref_of(*id)).collect(),
            pick_point: pick,
        },
    )
}
pub(crate) fn extend(
    app: &mut Application,
    target: u128,
    boundaries: &[u128],
    pick: Point3,
) -> CadResult<CommandOutcome> {
    let mut session = SessionState::new(DocumentId(1), AppMode::Work);
    execute(
        app,
        &mut session,
        CommandId::ExtendEntity,
        CommandPayload::Extend {
            target: ref_of(target),
            boundary: boundaries.iter().map(|id| ref_of(*id)).collect(),
            pick_point: pick,
        },
    )
}
#[test]
pub(crate) fn trim_line_by_a_circle_keeps_the_picked_half_in_one_undo_step() {
    // Target (0,0)->(10,0); the circle centre (5,0) r 2 cuts it at x = 3 and 7.
    let mut app = app_of(vec![
        line(1, point(0.0, 0.0), point(10.0, 0.0), 0),
        circle(2, point(5.0, 0.0), 2.0, 1),
    ]);
    let outcome = trim(&mut app, 1, &[2], point(8.0, 0.0)).unwrap();
    assert_eq!(outcome.diagnostics[0].code, "drawing.trim");

    // The picked (right) half survives; the left half is gone because the entity
    // was replaced in place, not split.
    let (start, end) = expect_line(&app, 1);
    assert!(near(start.x, 7.0), "{start:?}");
    assert!(near(end.x, 10.0), "{end:?}");
    assert_eq!(undo_depth(&app), 1, "exactly one undo entry");

    execute(
        &mut app,
        &mut SessionState::new(DocumentId(1), AppMode::Work),
        CommandId::Undo,
        CommandPayload::None,
    )
    .unwrap();
    let (start, end) = expect_line(&app, 1);
    assert!(near(start.x, 0.0) && near(end.x, 10.0), "{start:?} {end:?}");
}
#[test]
pub(crate) fn trim_line_by_an_arc_honours_only_the_cut_on_the_arc_sweep() {
    // The arc is the LEFT half of the circle centre (5,0) r 2 (start PI/2, sweep
    // PI), so it meets the target only at (3,0); the other circle crossing (7,0)
    // lies outside the sweep and must not cut.
    let mut app = app_of(vec![
        line(1, point(0.0, 0.0), point(10.0, 0.0), 0),
        arc(2, point(5.0, 0.0), 2.0, PI / 2.0, PI, 1),
    ]);
    trim(&mut app, 1, &[2], point(8.0, 0.0)).unwrap();
    let (start, end) = expect_line(&app, 1);
    assert!(
        near(start.x, 3.0),
        "the single cut at x=3 is the only one: {start:?}"
    );
    assert!(near(end.x, 10.0), "{end:?}");
}
#[test]
pub(crate) fn trim_arc_by_a_line_reports_the_angular_remainder_for_both_sweep_signs() {
    // Upper half circle centre (0,0) r 5 (start 0, sweep +PI); the vertical
    // boundary through the centre cuts it at angle PI/2.
    let mut app = app_of(vec![
        arc(1, point(0.0, 0.0), 5.0, 0.0, PI, 0),
        line(2, point(0.0, -10.0), point(0.0, 10.0), 1),
    ]);
    let pick = point(5.0 * (PI / 4.0).cos(), 5.0 * (PI / 4.0).sin());
    trim(&mut app, 1, &[2], pick).unwrap();
    let (center, radius, start, sweep) = expect_arc(&app, 1);
    assert_eq!(center, point(0.0, 0.0));
    assert!(near(radius, 5.0));
    assert!(angle_near(start, 0.0), "start {start}");
    assert!(near(sweep, PI / 2.0), "sweep {sweep}");

    // The mirror case: the same cut on a CLOCKWISE (negative sweep) lower half.
    // The kept piece is [PI/2 .. PI] measured backwards, i.e. start -PI/2 with a
    // negative half sweep — the sign convention must be preserved.
    let mut app = app_of(vec![
        arc(1, point(0.0, 0.0), 5.0, 0.0, -PI, 0),
        line(2, point(0.0, -10.0), point(0.0, 10.0), 1),
    ]);
    let pick = point(-5.0 * (PI / 4.0).cos(), -5.0 * (PI / 4.0).sin());
    trim(&mut app, 1, &[2], pick).unwrap();
    let (_, radius, start, sweep) = expect_arc(&app, 1);
    assert!(near(radius, 5.0));
    assert!(angle_near(start, -PI / 2.0), "start {start}");
    assert!(near(sweep, -PI / 2.0), "sweep {sweep}");
}
#[test]
pub(crate) fn trim_arc_refuses_a_pick_that_projects_outside_the_sweep() {
    // The pick is on the opposite half of the circle, so its projection is the
    // parameter 2.0 of a quarter-arc: outside the target's own span. That is the
    // one genuinely ambiguous pick, so it is refused by name, never clamped.
    let mut app = app_of(vec![
        arc(1, point(0.0, 0.0), 5.0, 0.0, PI / 2.0, 0),
        line(2, point(0.0, -10.0), point(0.0, 10.0), 1),
    ]);
    let before = snapshot(&app);
    let err = trim(&mut app, 1, &[2], point(-5.0, 0.0)).unwrap_err();
    assert!(matches!(err, CadError::InvalidInput(_)), "{err:?}");
    assert!(
        err.to_string().contains("projects outside the target arc"),
        "the refusal names the projection: {err:?}"
    );
    assert_eq!(snapshot(&app), before, "a refused pick changes nothing");
    assert_eq!(undo_depth(&app), 0, "a refused pick opens no transaction");

    // The same rule for a LINE: a click beyond an end projects outside `[0, 1]`
    // and is refused, never clamped onto that end.
    let mut app = app_of(vec![
        line(1, point(0.0, 0.0), point(10.0, 0.0), 0),
        circle(2, point(5.0, 0.0), 2.0, 1),
    ]);
    let before = snapshot(&app);
    let err = trim(&mut app, 1, &[2], point(30.0, 4.0)).unwrap_err();
    assert!(matches!(err, CadError::InvalidInput(_)), "{err:?}");
    assert!(
        err.to_string().contains("projects outside the target line"),
        "{err:?}"
    );
    assert_eq!(snapshot(&app), before);
    assert_eq!(undo_depth(&app), 0);
}
#[test]
pub(crate) fn trim_refuses_a_pick_on_the_circle_axis() {
    // Exactly at the centre: the radial direction is zero, so there is no angle to
    // project onto. Refused explicitly instead of silently picking a piece.
    let mut app = app_of(vec![
        circle(1, point(0.0, 0.0), 5.0, 0),
        line(2, point(0.0, 0.0), point(0.0, 10.0), 1),
        line(3, point(0.0, 0.0), point(10.0, 0.0), 2),
    ]);
    let before = snapshot(&app);
    let err = trim(&mut app, 1, &[2, 3], point(0.0, 0.0)).unwrap_err();
    assert!(matches!(err, CadError::InvalidInput(_)), "{err:?}");
    assert!(
        err.to_string().contains("no radial direction"),
        "the refusal names the degenerate pick: {err:?}"
    );
    assert_eq!(snapshot(&app), before);
    assert_eq!(undo_depth(&app), 0);

    // Off the target's plane but on its axis is degenerate too: only the in-plane
    // part of `pick − center` defines the radial direction.
    let mut app = app_of(vec![
        arc(1, point(0.0, 0.0), 5.0, 0.0, PI, 0),
        line(2, point(0.0, -10.0), point(0.0, 10.0), 1),
    ]);
    let before = snapshot(&app);
    let err = trim(&mut app, 1, &[2], p3(0.0, 0.0, 7.0)).unwrap_err();
    assert!(matches!(err, CadError::InvalidInput(_)), "{err:?}");
    assert!(err.to_string().contains("no radial direction"), "{err:?}");
    assert_eq!(snapshot(&app), before);
}
#[test]
pub(crate) fn trim_circle_by_two_lines_leaves_the_picked_piece_as_an_arc() {
    // The circle centre (0,0) r 5 with non-default display attributes; the two
    // half-lines each cut it once, at angle 0 and at angle PI/2.
    let mut b = DrawingDatabaseBuilder::new(DatabaseId(1));
    b.insert_layer(Layer {
        id: LayerId(0),
        name: "0".into(),
        visible: true,
    })
    .unwrap();
    b.insert_entity(circle(1, point(0.0, 0.0), 5.0, 0)).unwrap();
    b.insert_entity(line(2, point(0.0, 0.0), point(0.0, 10.0), 1))
        .unwrap();
    b.insert_entity(line(3, point(0.0, 0.0), point(10.0, 0.0), 2))
        .unwrap();
    let attributes = non_default_attributes();
    b.set_entity_render_attributes(EntityId(1), attributes.clone())
        .unwrap();
    let drawing = b.finish().unwrap();
    let mut app = app_of(Vec::new());
    app.workspace
        .documents
        .get_mut(&DocumentId(1))
        .unwrap()
        .drawing = Arc::new(drawing);

    let pick = point(5.0 * (PI / 4.0).cos(), 5.0 * (PI / 4.0).sin());
    trim(&mut app, 1, &[2, 3], pick).unwrap();

    // A trimmed circle becomes exactly one ARC: the quarter between the cuts that
    // brackets the pick.
    let (center, radius, start, sweep) = expect_arc(&app, 1);
    assert_eq!(center, point(0.0, 0.0));
    assert!(near(radius, 5.0), "{radius}");
    assert!(angle_near(start, 0.0), "start {start}");
    assert!(near(sweep, PI / 2.0), "sweep {sweep}");

    // Id, layer, space and display state survive the in-place replacement.
    let entity = app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity(EntityId(1))
        .unwrap();
    assert_eq!(entity.id, EntityId(1));
    assert_eq!(entity.layer, LayerId(0));
    assert_eq!(entity.space, SpaceId::Model);
    assert_eq!(
        app.workspace.documents[&DocumentId(1)]
            .drawing
            .entity_render_attributes(EntityId(1)),
        attributes
    );
    assert_eq!(undo_depth(&app), 1);

    // One undo restores the CIRCLE with its attributes.
    execute(
        &mut app,
        &mut SessionState::new(DocumentId(1), AppMode::Work),
        CommandId::Undo,
        CommandPayload::None,
    )
    .unwrap();
    match geometry_of(&app, 1) {
        SemanticGeometry::Circle { radius, .. } => assert!(near(radius, 5.0)),
        other => panic!("undo must restore the CIRCLE, got {other:?}"),
    }
    assert_eq!(
        app.workspace.documents[&DocumentId(1)]
            .drawing
            .entity_render_attributes(EntityId(1)),
        attributes,
        "undo must not lose the render attributes"
    );
}
#[test]
pub(crate) fn trim_circle_with_fewer_than_two_cuts_is_refused_without_change() {
    // One cut only: the half-line from the centre outwards meets the circle once.
    let mut app = app_of(vec![
        circle(1, point(0.0, 0.0), 5.0, 0),
        line(2, point(0.0, 0.0), point(0.0, 10.0), 1),
    ]);
    let before = snapshot(&app);
    let err = trim(&mut app, 1, &[2], point(4.0, 3.0)).unwrap_err();
    assert!(matches!(err, CadError::InvalidInput(_)), "{err:?}");
    assert!(err.to_string().contains("at least two"), "{err:?}");
    assert_eq!(snapshot(&app), before);
    assert_eq!(undo_depth(&app), 0);

    // No cut at all: the boundary is nowhere near the circle. The containment
    // question is answered before the "needs two cuts" rule, so this is the
    // no-intersection refusal rather than a cut-count one.
    let mut app = app_of(vec![
        circle(1, point(0.0, 0.0), 5.0, 0),
        line(2, point(20.0, -5.0), point(20.0, 5.0), 1),
    ]);
    let before = snapshot(&app);
    let err = trim(&mut app, 1, &[2], point(0.0, 5.0)).unwrap_err();
    assert!(matches!(err, CadError::InvalidInput(_)), "{err:?}");
    assert!(err.to_string().contains("no intersection"), "{err:?}");
    assert_eq!(snapshot(&app), before);
}
