#![allow(unused_imports, unused_macros)]
use super::*;

pub(crate) const PI: f64 = std::f64::consts::PI;
/// Twice the documented sampled-cut bound (`extent × 1e-4`) for the shapes here.
pub(crate) const SAMPLE_TOL: f64 = 2e-3;
pub(crate) fn near(actual: f64, expected: f64) -> bool {
    (actual - expected).abs() <= 1e-9
}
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
pub(crate) fn line(id: u128, start: Point3, end: Point3, order: i64) -> DbEntity {
    ent(id, SemanticGeometry::Line { start, end }, order)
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
/// A clamped quadratic B-spline (weights all 1, i.e. an exact quadratic Bézier).
pub(crate) fn quadratic_spline(
    id: u128,
    p0: Point3,
    p1: Point3,
    p2: Point3,
    order: i64,
) -> DbEntity {
    ent(
        id,
        SemanticGeometry::Spline {
            degree: 2,
            knots: vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0],
            control_points: vec![p0, p1, p2],
            weights: Vec::new(),
            closed: false,
        },
        order,
    )
}
/// A closed degree-1 spline ring through `corners` (the last corner repeats the
/// first, so the sample set is a closed polygon).
pub(crate) fn closed_ring_spline(id: u128, corners: &[Point3], order: i64) -> DbEntity {
    let mut control = corners.to_vec();
    control.push(corners[0]);
    let n = control.len();
    let degree = 1usize;
    let mut knots = vec![0.0; n + degree + 1];
    // Clamped uniform: `degree + 1` leading zeros, inner spans 1..=n-degree-1,
    // and `degree + 1` trailing copies of the last inner value.
    let span = (n - degree) as f64;
    for (index, knot) in knots.iter_mut().enumerate().skip(degree + 1) {
        *knot = ((index - degree) as f64).min(span);
    }
    ent(
        id,
        SemanticGeometry::Spline {
            degree: degree as u32,
            knots,
            control_points: control,
            weights: Vec::new(),
            closed: false,
        },
        order,
    )
}
/// Everything a refusal must leave byte-identical: revision, entity count and the
/// debug form of every entity.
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
pub(crate) fn trim_line_by_a_spline_boundary_keeps_the_picked_piece_and_reports_the_sampling() {
    // The quadratic Bézier P0=(2,-2), P1=(5,4), P2=(8,-2) is the parabola
    // y = -2 + 12t - 12t² with x = 2 + 6t, so it crosses y = 0 at t = (1 ∓ 1/√3)/2,
    // i.e. exactly at x = 5 ∓ √3. Its x range is 2..8, so a target line
    // (0,0)->(10,0) is cut twice and the picked right piece starts at 5 + √3.
    let mut app = app_of(vec![
        line(1, point(0.0, 0.0), point(10.0, 0.0), 0),
        quadratic_spline(2, point(2.0, -2.0), point(5.0, 4.0), point(8.0, -2.0), 1),
    ]);
    let outcome = trim(&mut app, 1, &[2], point(8.0, 0.0)).unwrap();

    let expected_cut = 5.0 + 3.0f64.sqrt();
    let (start, end) = expect_line(&app, 1);
    assert!(
        (start.x - expected_cut).abs() <= SAMPLE_TOL,
        "the sampled cut is within {SAMPLE_TOL} of 5+√3 ≈ {expected_cut}: {start:?}"
    );
    assert!(near(start.y, 0.0), "{start:?}");
    assert!(near(end.x, 10.0), "{end:?}");

    // The cut is sampled, so the command must say so and name the spline pair.
    assert_eq!(outcome.diagnostics[0].code, "drawing.trim");
    assert_eq!(
        outcome.diagnostics.len(),
        2,
        "one success diagnostic plus one approximation note: {:?}",
        outcome.diagnostics
    );
    let note = &outcome.diagnostics[1];
    assert_eq!(note.code, "drawing.trim");
    assert!(
        note.message.contains("sampled intersection approximation"),
        "{:?}",
        note.message
    );
    assert!(
        note.message.contains("AcDbSpline") && note.message.contains("AcDbLine"),
        "the note names the sampled pair: {:?}",
        note.message
    );
    assert_eq!(undo_depth(&app), 1, "exactly one undo entry");
}
#[test]
pub(crate) fn trim_arc_by_a_spline_boundary_reports_the_angular_remainder_within_the_sampling_bound(
) {
    // The quadratic Bézier (-4,4), (0,-4), (4,4) is the parabola y = x²/4 (its x
    // coordinate is linear in t). It meets the circle x² + y² = 25 where
    // u = x² solves u² + 16u - 400 = 0, i.e. x = √(4√29 - 8) and y = √29 - 2, at
    // the polar angle θ = atan2(√29 - 2, √(4√29 - 8)) ≈ 0.7434 rad. Its mirror also
    // meets the upper half arc, at π - θ, so the arc is cut twice.
    let mut app = app_of(vec![
        arc(1, point(0.0, 0.0), 5.0, 0.0, PI, 0),
        quadratic_spline(2, point(-4.0, 4.0), point(0.0, -4.0), point(4.0, 4.0), 1),
    ]);
    let x = (4.0 * 29.0f64.sqrt() - 8.0).sqrt();
    let y = 29.0f64.sqrt() - 2.0;
    let theta = y.atan2(x);
    // A pick near angle 0.3 keeps the piece [0, θ].
    let pick = point(5.0 * 0.3f64.cos(), 5.0 * 0.3f64.sin());
    let outcome = trim(&mut app, 1, &[2], pick).unwrap();

    let (center, radius, start, sweep) = expect_arc(&app, 1);
    assert_eq!(center, point(0.0, 0.0));
    assert!(
        (radius - 5.0).abs() <= 1e-9,
        "the trim must not change the target's radius: {radius}"
    );
    assert!(start.abs() <= SAMPLE_TOL, "start {start} != 0");
    assert!(
        (sweep - theta).abs() <= SAMPLE_TOL,
        "sweep {sweep} is within {SAMPLE_TOL} rad of θ ≈ {theta}"
    );
    assert_eq!(
        outcome.diagnostics.len(),
        2,
        "the sampled spline cut is reported: {:?}",
        outcome.diagnostics
    );
    assert!(
        outcome.diagnostics[1].message.contains("AcDbSpline"),
        "{:?}",
        outcome.diagnostics[1].message
    );
    assert_eq!(undo_depth(&app), 1);
}
#[test]
pub(crate) fn extend_line_to_a_spline_boundary_stops_at_the_near_crossing_ahead() {
    // Same parabola translated to x ∈ 10..16: P0=(10,-2), P1=(13,4), P2=(16,-2)
    // crosses y = 0 at x = 13 ∓ √3. The near crossing ahead of x = 10 is 13 - √3.
    let mut app = app_of(vec![
        line(1, point(0.0, 0.0), point(10.0, 0.0), 0),
        quadratic_spline(2, point(10.0, -2.0), point(13.0, 4.0), point(16.0, -2.0), 1),
    ]);
    let outcome = extend(&mut app, 1, &[2], point(9.0, 0.0)).unwrap();

    let expected_end = 13.0 - 3.0f64.sqrt();
    let (start, end) = expect_line(&app, 1);
    assert!(start.x.abs() <= 1e-9, "{start:?}");
    assert!(
        (end.x - expected_end).abs() <= SAMPLE_TOL,
        "the extension stops within {SAMPLE_TOL} of 13-√3 ≈ {expected_end}: {end:?}"
    );
    assert_eq!(outcome.diagnostics[0].code, "drawing.extend");
    assert_eq!(
        outcome.diagnostics.len(),
        2,
        "the sampled spline cut is reported: {:?}",
        outcome.diagnostics
    );
    assert!(
        outcome.diagnostics[1].message.contains("AcDbSpline"),
        "{:?}",
        outcome.diagnostics[1].message
    );
    assert_eq!(undo_depth(&app), 1);
}
#[test]
pub(crate) fn a_spline_target_trims_and_extends_with_the_shared_boundary_machinery() {
    // TRIM keeps the picked window of a SPLINE target (no cut here, so the honest
    // refusal is "no intersection"), and EXTEND now grows the pick's nearer end
    // along the end tangent instead of refusing the kind.
    let target = quadratic_spline(1, point(2.0, -2.0), point(5.0, 4.0), point(8.0, -2.0), 0);
    let mut app = app_of(vec![
        target,
        line(2, point(0.0, -10.0), point(0.0, 10.0), 1),
    ]);
    let before = snapshot(&app);

    let err = trim(&mut app, 1, &[2], point(5.0, 1.0)).unwrap_err();
    assert!(matches!(err, CadError::InvalidInput(_)), "{err:?}");
    assert!(
        err.to_string().contains("no intersection"),
        "the refusal names what is missing: {err:?}"
    );
    assert_eq!(snapshot(&app), before, "a refused target changes nothing");
    assert_eq!(undo_depth(&app), 0, "a refused target opens no transaction");

    // The pick sits at the curve's midpoint (u = 0.5), so `u_pick > 0.5` is false
    // and the START grows: the start tangent is (1,2)/√5, and the boundary x = 0 is
    // reached at (0,-6), two cross-sections away.
    let outcome = extend(&mut app, 1, &[2], point(5.0, 1.0)).unwrap();
    assert_eq!(outcome.diagnostics[0].code, "drawing.extend");
    let geometry = geometry_of(&app, 1);
    let SemanticGeometry::Spline {
        degree,
        control_points,
        ..
    } = geometry
    else {
        panic!("the extended target must stay a SPLINE");
    };
    assert_eq!(degree, 2);
    assert_eq!(
        control_points[control_points.len() - 3..],
        vec![point(2.0, -2.0), point(5.0, 4.0), point(8.0, -2.0)],
        "the source control points are retained at the far end"
    );
    assert!(
        (control_points[0].x - 0.0).abs() <= 1e-9 && (control_points[0].y + 6.0).abs() <= 1e-9,
        "the new start is the boundary crossing: {:?}",
        control_points[0]
    );
    assert_eq!(undo_depth(&app), 1);
}
#[test]
pub(crate) fn a_spline_that_contributes_no_cut_does_not_add_an_approximation_note() {
    // The note must mean "this cut was sampled": a spline bounding far away from
    // the target contributes nothing, so only the analytic LINE cut is reported.
    let mut app = app_of(vec![
        line(1, point(0.0, 0.0), point(10.0, 0.0), 0),
        line(2, point(2.0, -1.0), point(2.0, 1.0), 1),
        quadratic_spline(
            3,
            point(100.0, -2.0),
            point(103.0, 4.0),
            point(106.0, -2.0),
            2,
        ),
    ]);
    let outcome = trim(&mut app, 1, &[2, 3], point(8.0, 0.0)).unwrap();
    assert_eq!(
        outcome.diagnostics.len(),
        1,
        "no approximation note for a spline pair that cut nothing: {:?}",
        outcome.diagnostics
    );
    let (start, end) = expect_line(&app, 1);
    assert!((start.x - 2.0).abs() <= 1e-9, "{start:?}");
    assert!((end.x - 10.0).abs() <= 1e-9, "{end:?}");
}
