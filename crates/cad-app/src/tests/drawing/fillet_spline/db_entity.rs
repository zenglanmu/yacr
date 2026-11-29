#![allow(unused_imports, unused_macros)]
use super::*;

/// The stored entity of one id.
pub(crate) fn db_entity(app: &Application, entity: u128) -> DbEntity {
    app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity(EntityId(entity))
        .unwrap()
        .clone()
}
/// The stored geometry of one entity.
pub(crate) fn stored_geometry(app: &Application, entity: u128) -> SemanticGeometry {
    db_entity(app, entity).geometry
}
/// Wrap a finished drawing in the standard application/session pair.
pub(crate) fn app_from(drawing: cad_db::DrawingDatabase) -> (Application, SessionState) {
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
/// A drawing with two curve entities (ids 1 and 2) on layer 0.
pub(crate) fn curve_app(
    first: SemanticGeometry,
    second: SemanticGeometry,
) -> (Application, SessionState) {
    let mut b = DrawingDatabaseBuilder::new(DatabaseId(1));
    b.insert_layer(Layer {
        id: LayerId(0),
        name: "0".into(),
        visible: true,
    })
    .unwrap();
    b.insert_entity(ent(1, first, 0)).unwrap();
    b.insert_entity(ent(2, second, 1)).unwrap();
    app_from(b.finish().unwrap())
}
/// A quadratic B-spline written with the clamped-uniform / unit-weight shorthand.
pub(crate) fn quadratic(control_points: [Point3; 3]) -> SemanticGeometry {
    SemanticGeometry::Spline {
        degree: 2,
        knots: Vec::new(),
        control_points: control_points.to_vec(),
        weights: Vec::new(),
        closed: false,
    }
}
/// `P(t) = (2t, 4t − 4t²)`: apex `(1, 1)`, horizontal tangent, concave down.
pub(crate) fn arch() -> SemanticGeometry {
    quadratic([p3(0.0, 0.0, 0.0), p3(1.0, 2.0, 0.0), p3(2.0, 0.0, 0.0)])
}
/// `P(t) = (2t, 4 − 4t + 4t²)`: lowest point `(1, 3)`, horizontal tangent.
pub(crate) fn bowl() -> SemanticGeometry {
    quadratic([p3(0.0, 4.0, 0.0), p3(1.0, 2.0, 0.0), p3(2.0, 4.0, 0.0)])
}
pub(crate) fn line(start: Point3, end: Point3) -> SemanticGeometry {
    SemanticGeometry::Line { start, end }
}
pub(crate) fn circle(center: Point3, radius: f64) -> SemanticGeometry {
    SemanticGeometry::Circle {
        center,
        normal: p3(0.0, 0.0, 1.0),
        radius,
    }
}
pub(crate) fn arc(center: Point3, radius: f64, start: f64, sweep: f64) -> SemanticGeometry {
    SemanticGeometry::Arc {
        center,
        normal: p3(0.0, 0.0, 1.0),
        radius,
        start,
        sweep,
    }
}
pub(crate) fn fillet(
    first: u128,
    second: u128,
    pick_first: Point3,
    pick_second: Point3,
) -> CommandPayload {
    CommandPayload::Fillet(Box::new(TwoLineCommand {
        first: ref_of(first),
        second: ref_of(second),
        pick_first,
        pick_second,
    }))
}
pub(crate) fn set_number(session: &mut SessionState, parameter: ToolParameter, value: f64) {
    session
        .set_tool_parameter(parameter, ToolValue::Number(value))
        .unwrap_or_else(|error| panic!("{parameter:?} = {value} refused: {error}"));
}
/// `(centre, radius, start, sweep)` of a stored ARC.
pub(crate) fn arc_data(app: &Application, entity: u128) -> (Point3, f64, f64, f64) {
    match stored_geometry(app, entity) {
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
/// The stored spline's degree and the two exact endpoints of its knot domain.
pub(crate) fn spline_data(app: &Application, entity: u128) -> (u32, Point3, Point3) {
    let geometry = stored_geometry(app, entity);
    let SemanticGeometry::Spline {
        degree,
        knots,
        control_points,
        weights,
        ..
    } = geometry
    else {
        panic!("expected a SPLINE, got {geometry:?}");
    };
    let curve = cad_geometry::expand_spline_source(degree, &knots, &control_points, &weights)
        .expect("the stored spline is a valid B-spline");
    let (t_min, t_max) = curve.domain();
    (degree, curve.evaluate(t_min), curve.evaluate(t_max))
}
pub(crate) fn point_at(center: Point3, radius: f64, angle: f64) -> Point3 {
    point(
        center.x + radius * angle.cos(),
        center.y + radius * angle.sin(),
    )
}
pub(crate) fn assert_point_near(actual: Point3, expected: Point3) {
    assert!(
        (actual.x - expected.x).abs() < 1e-9
            && (actual.y - expected.y).abs() < 1e-9
            && (actual.z - expected.z).abs() < 1e-9,
        "point ({}, {}, {}) != ({}, {}, {})",
        actual.x,
        actual.y,
        actual.z,
        expected.x,
        expected.y,
        expected.z
    );
}
pub(crate) fn assert_angle_near(actual: f64, expected: f64) {
    assert!(
        (actual - expected).abs() < 1e-9,
        "angle {actual} != {expected}"
    );
}
/// The distance from `p` to the circle `center`/`radius` (2D).
pub(crate) fn on_circle(p: Point3, center: Point3, radius: f64) -> bool {
    let distance = ((p.x - center.x).powi(2) + (p.y - center.y).powi(2)).sqrt();
    (distance - radius).abs() < 1e-7
}
/// Run a FILLET payload that must be refused with a named code and no state change.
pub(crate) fn assert_refused(
    app: &mut Application,
    session: &mut SessionState,
    payload: CommandPayload,
    expected_code: &str,
) {
    let rev = revision(app);
    let depth = app
        .history
        .get(&DocumentId(1))
        .map(|history| history.undo_depth())
        .unwrap_or(0);
    let error = execute(app, session, CommandId::FilletLines, payload).unwrap_err();
    assert!(matches!(error, CadError::InvalidInput(_)), "{error:?}");
    assert!(
        error.to_string().contains(expected_code),
        "{error} must name {expected_code}"
    );
    assert_eq!(revision(app), rev, "a refused edit changes nothing");
    assert_eq!(
        app.history
            .get(&DocumentId(1))
            .map(|history| history.undo_depth())
            .unwrap_or(0),
        depth,
        "a refused edit records no undo step"
    );
}
/// Run a FILLET payload that must be refused as an unsupported capability by name.
pub(crate) fn assert_unsupported(
    app: &mut Application,
    session: &mut SessionState,
    payload: CommandPayload,
    expected_code: &str,
) {
    let rev = revision(app);
    let error = execute(app, session, CommandId::FilletLines, payload).unwrap_err();
    assert!(matches!(error, CadError::Unsupported(_)), "{error:?}");
    assert!(
        error.to_string().contains(expected_code),
        "{error} must name {expected_code}"
    );
    assert_eq!(revision(app), rev, "a refused edit changes nothing");
    assert!(
        app.history
            .get(&DocumentId(1))
            .is_none_or(|history| history.undo_depth() == 0),
        "a refused edit records no undo step"
    );
}
#[test]
pub(crate) fn fillet_spline_line_trims_the_spline_exactly_and_inserts_one_tangent_arc() {
    // The arch's apex carries a +Y normal, so a radius-1 fillet centred at (1, 2)
    // is tangent at the apex (1, 1) and at (1, 3) on the line y = 3.
    let (mut app, mut session) = curve_app(arch(), line(point(-2.0, 3.0), point(4.0, 3.0)));
    set_number(&mut session, ToolParameter::FilletRadius, 1.0);
    let rev = revision(&app);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::FilletLines,
        // The spline pick sits left of the apex; the line pick right of its tangent.
        fillet(1, 2, point(0.5, 0.75), point(3.0, 3.0)),
    )
    .expect("a spline↔line fillet is supported");
    assert_eq!(
        outcome.objects.len(),
        3,
        "trimmed spline + trimmed line + the inserted ARC"
    );
    assert_eq!(revision(&app).0, rev.0 + 1, "exactly one revision bump");
    assert_eq!(
        app.history[&DocumentId(1)].undo_depth(),
        1,
        "one fillet is one undo step"
    );

    // The inserted ARC: radius R, centred (1, 2), endpoints the two tangent points.
    let (center, radius, start, sweep) = arc_data(&app, outcome.objects[2].0);
    assert_point_near(center, point(1.0, 2.0));
    assert!((radius - 1.0).abs() < 1e-9, "{radius}");
    assert_point_near(point_at(center, radius, start), point(1.0, 1.0));
    assert_point_near(point_at(center, radius, start + sweep), point(1.0, 3.0));

    // The spline is trimmed **exactly**: the kept piece ends at the tangent
    // parameter, so its domain end *is* (1, 1) — an exact sub-curve, same degree.
    let (degree, _, spline_end) = spline_data(&app, 1);
    assert_eq!(degree, 2, "the sub-curve keeps the source degree");
    assert_point_near(spline_end, point(1.0, 1.0));

    // The line keeps its pick side and starts at the tangent point.
    let SemanticGeometry::Line { start, end } = stored_geometry(&app, 2) else {
        panic!("expected the trimmed LINE");
    };
    assert_point_near(start, point(1.0, 3.0));
    assert_point_near(end, point(4.0, 3.0));
}
#[test]
pub(crate) fn fillet_spline_circle_keeps_the_circle_whole_and_trims_the_spline() {
    // The circle (1, 4) r = 1: the radius-1 fillet at (1, 2) is tangent to the
    // arch's apex (1, 1) and to the circle's bottom (1, 3).
    let (mut app, mut session) = curve_app(arch(), circle(point(1.0, 4.0), 1.0));
    set_number(&mut session, ToolParameter::FilletRadius, 1.0);
    let circle_before = db_entity(&app, 2);
    let rev = revision(&app);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::FilletLines,
        fillet(1, 2, point(0.5, 0.75), point(1.0, 3.0)),
    )
    .expect("a spline↔circle fillet is supported");
    assert_eq!(
        outcome.objects.len(),
        2,
        "trimmed spline + the inserted ARC"
    );
    assert_eq!(revision(&app).0, rev.0 + 1);
    assert_eq!(app.history[&DocumentId(1)].undo_depth(), 1);

    let circle_after = db_entity(&app, 2);
    assert_eq!(
        circle_after.geometry, circle_before.geometry,
        "a CIRCLE participant is never trimmed"
    );
    assert_eq!(circle_after.object.revision, circle_before.object.revision);

    let (center, radius, start, sweep) = arc_data(&app, outcome.objects[1].0);
    assert_point_near(center, point(1.0, 2.0));
    assert!((radius - 1.0).abs() < 1e-9, "{radius}");
    assert_point_near(point_at(center, radius, start), point(1.0, 1.0));
    assert_point_near(point_at(center, radius, start + sweep), point(1.0, 3.0));
    assert!(on_circle(point(1.0, 3.0), point(1.0, 4.0), 1.0));

    let (_, _, spline_end) = spline_data(&app, 1);
    assert_point_near(spline_end, point(1.0, 1.0));
}
#[test]
pub(crate) fn fillet_spline_arc_trims_the_arc_at_its_tangent_point() {
    // The half circle (1, 4) r = 1 from 180° to 360° covers the bottom point
    // (1, 3), where the radius-1 fillet touches it.
    let (mut app, mut session) = curve_app(
        arch(),
        arc(
            point(1.0, 4.0),
            1.0,
            std::f64::consts::PI,
            std::f64::consts::PI,
        ),
    );
    set_number(&mut session, ToolParameter::FilletRadius, 1.0);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::FilletLines,
        fillet(
            1,
            2,
            point(0.5, 0.75),
            point_at(point(1.0, 4.0), 1.0, 1.25 * std::f64::consts::PI),
        ),
    )
    .expect("a spline↔arc fillet is supported");
    assert_eq!(outcome.objects.len(), 3, "both trims + the inserted ARC");
    assert_eq!(app.history[&DocumentId(1)].undo_depth(), 1);

    let (center, radius, start, sweep) = arc_data(&app, outcome.objects[2].0);
    assert_point_near(center, point(1.0, 2.0));
    assert!((radius - 1.0).abs() < 1e-9, "{radius}");
    assert_point_near(point_at(center, radius, start), point(1.0, 1.0));
    assert_point_near(point_at(center, radius, start + sweep), point(1.0, 3.0));

    // The pick (225°) is on the start side of the tangent (270°), so the tail of
    // the picked arc is trimmed: 180° → 270°.
    let (arc_center, arc_radius, arc_start, arc_sweep) = arc_data(&app, outcome.objects[1].0);
    assert_point_near(arc_center, point(1.0, 4.0));
    assert!((arc_radius - 1.0).abs() < 1e-9);
    assert_angle_near(arc_start, std::f64::consts::PI);
    assert_angle_near(arc_start + arc_sweep, 1.5 * std::f64::consts::PI);

    let (_, _, spline_end) = spline_data(&app, 1);
    assert_point_near(spline_end, point(1.0, 1.0));
}
#[test]
pub(crate) fn fillet_two_splines_trims_both_exactly_and_inserts_the_tangent_arc() {
    // `arch()` (apex (1,1), normal +Y) and `bowl()` (lowest point (1,3), normal
    // -Y): the radius-1 fillet at (1, 2) touches both.
    let (mut app, mut session) = curve_app(arch(), bowl());
    set_number(&mut session, ToolParameter::FilletRadius, 1.0);
    let rev = revision(&app);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::FilletLines,
        fillet(1, 2, point(0.5, 0.75), point(0.5, 3.25)),
    )
    .expect("a spline↔spline fillet is supported");
    assert_eq!(outcome.objects.len(), 3, "both trims + the inserted ARC");
    assert_eq!(revision(&app).0, rev.0 + 1);
    assert_eq!(app.history[&DocumentId(1)].undo_depth(), 1);

    let (center, radius, start, sweep) = arc_data(&app, outcome.objects[2].0);
    assert_point_near(center, point(1.0, 2.0));
    assert!((radius - 1.0).abs() < 1e-9, "{radius}");
    assert_point_near(point_at(center, radius, start), point(1.0, 1.0));
    assert_point_near(point_at(center, radius, start + sweep), point(1.0, 3.0));

    let (_, arch_start, arch_end) = spline_data(&app, 1);
    assert_point_near(arch_end, point(1.0, 1.0));
    assert_point_near(arch_start, point(0.0, 0.0));
    let (_, bowl_start, bowl_end) = spline_data(&app, 2);
    assert_point_near(bowl_start, point(0.0, 4.0));
    assert_point_near(bowl_end, point(1.0, 3.0));
}
