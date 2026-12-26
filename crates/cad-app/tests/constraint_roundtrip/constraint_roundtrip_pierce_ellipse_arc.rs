#![allow(unused_imports, unused_macros)]
use super::*;

fn at(value: [f64; 2]) -> Point3 {
    Point3 {
        x: value[0],
        y: value[1],
        z: 0.0,
    }
}

fn create_point(controller: &mut HostController, position: [f64; 2]) -> EntityId {
    let outcome = execute(
        controller,
        CommandId::CreatePoint,
        CommandPayload::Points(vec![at(position)]),
    );
    EntityId(outcome.objects[0].0)
}

/// Author an ELLIPSE with a `+Z` normal through the programmatic geometry
/// payload.
fn create_ellipse(
    controller: &mut HostController,
    center: [f64; 2],
    major_axis: [f64; 2],
    ratio: f64,
    start: f64,
    sweep: f64,
) -> EntityId {
    create_ellipse_with_normal_z(
        controller,
        center,
        major_axis,
        ratio,
        start,
        sweep,
        1.0,
    )
}

/// Author an ELLIPSE with an explicit `normal = (0, 0, normal_z)`.
fn create_ellipse_with_normal_z(
    controller: &mut HostController,
    center: [f64; 2],
    major_axis: [f64; 2],
    ratio: f64,
    start: f64,
    sweep: f64,
    normal_z: f64,
) -> EntityId {
    let outcome = execute(
        controller,
        CommandId::CreateEllipse,
        CommandPayload::Geometry(Box::new(cad_domain::SemanticGeometry::Ellipse {
            center: at(center),
            normal: Point3 {
                x: 0.0,
                y: 0.0,
                z: normal_z,
            },
            major_axis: Point3 {
                x: major_axis[0],
                y: major_axis[1],
                z: 0.0,
            },
            ratio,
            start,
            sweep,
        })),
    );
    EntityId(outcome.objects[0].0)
}

fn point_of(controller: &HostController, id: EntityId) -> [f64; 2] {
    let drawing = controller.drawing().expect("drawing");
    let entity = drawing.entity(id).expect("point");
    match &entity.geometry {
        cad_domain::SemanticGeometry::Point(position) => [position.x, position.y],
        other => panic!("not a POINT: {other:?}"),
    }
}

/// `(center, normal, major_axis, ratio, start, sweep)` of one ELLIPSE.
type EllipseState = ([f64; 2], [f64; 3], [f64; 3], f64, f64, f64);

fn ellipse_state(controller: &HostController, id: EntityId) -> EllipseState {
    let drawing = controller.drawing().expect("drawing");
    let entity = drawing.entity(id).expect("ellipse");
    match &entity.geometry {
        cad_domain::SemanticGeometry::Ellipse {
            center,
            normal,
            major_axis,
            ratio,
            start,
            sweep,
        } => (
            [center.x, center.y],
            [normal.x, normal.y, normal.z],
            [major_axis.x, major_axis.y, major_axis.z],
            *ratio,
            *start,
            *sweep,
        ),
        other => panic!("not an ELLIPSE: {other:?}"),
    }
}

fn close(actual: f64, expected: f64) {
    assert!(
        (actual - expected).abs() < 1e-5,
        "{actual} != {expected} (within 1e-5)"
    );
}

fn assert_state_close(actual: EllipseState, expected: EllipseState) {
    let values = [
        actual.0[0],
        actual.0[1],
        actual.1[0],
        actual.1[1],
        actual.1[2],
        actual.2[0],
        actual.2[1],
        actual.2[2],
        actual.3,
        actual.4,
        actual.5,
    ];
    let wanted = [
        expected.0[0],
        expected.0[1],
        expected.1[0],
        expected.1[1],
        expected.1[2],
        expected.2[0],
        expected.2[1],
        expected.2[2],
        expected.3,
        expected.4,
        expected.5,
    ];
    for (value, target) in values.into_iter().zip(wanted) {
        assert!(
            (value - target).abs() < 1e-9,
            "{value} != {target} (within 1e-9)"
        );
    }
}

fn wrap(angle: f64) -> f64 {
    let tau = std::f64::consts::TAU;
    let mut delta = angle % tau;
    if delta < 0.0 {
        delta += tau;
    }
    delta
}

/// `(center, e1, e2, a, b, start, sweep)` of one XY-parallel ELLIPSE, with
/// `e2` following the entity's `cross(normal, major_axis)` convention.
fn ellipse_frame_2d(
    controller: &HostController,
    id: EntityId,
) -> ([f64; 2], [f64; 2], [f64; 2], f64, f64, f64, f64) {
    let (center, normal, major, ratio, start, sweep) = ellipse_state(controller, id);
    let a = major[0].hypot(major[1]).hypot(major[2]);
    let b = a * ratio;
    let e1 = [major[0] / a, major[1] / a];
    let sign = if normal[2] >= 0.0 { 1.0 } else { -1.0 };
    let e2 = [-e1[1] * sign, e1[0] * sign];
    (center, e1, e2, a, b, start, sweep)
}

/// `(dot(d, e1) / a)^2 + (dot(d, e2) / b)^2 - 1`, zero on the ellipse.
fn ellipse_residual(controller: &HostController, point_id: EntityId, ellipse_id: EntityId) -> f64 {
    let at = point_of(controller, point_id);
    let (center, e1, e2, a, b, _, _) = ellipse_frame_2d(controller, ellipse_id);
    let d = [at[0] - center[0], at[1] - center[1]];
    let u = (d[0] * e1[0] + d[1] * e1[1]) / a;
    let v = (d[0] * e2[0] + d[1] * e2[1]) / b;
    u * u + v * v - 1.0
}

/// The POINT lies on the solved ELLIPSE **arc segment**: on the ellipse and
/// its parameter angle inside the stored signed sweep (endpoints included).
fn assert_point_on_ellipse_arc(
    controller: &HostController,
    point_id: EntityId,
    ellipse_id: EntityId,
) {
    let at = point_of(controller, point_id);
    let (center, e1, e2, a, b, start, sweep) = ellipse_frame_2d(controller, ellipse_id);
    let d = [at[0] - center[0], at[1] - center[1]];
    let px = d[0] * e1[0] + d[1] * e1[1];
    let py = d[0] * e2[0] + d[1] * e2[1];
    let u = px / a;
    let v = py / b;
    let equation = u * u + v * v - 1.0;
    assert!(
        equation.abs() < 1e-6,
        "the point {at:?} is not on the ellipse: residual {equation}"
    );
    let theta = v.atan2(u);
    let inside = if sweep >= 0.0 {
        wrap(theta - start) <= sweep + 1e-6
    } else {
        wrap(start - theta) <= -sweep + 1e-6
    };
    assert!(
        inside,
        "the point angle {theta} is outside start {start} sweep {sweep}"
    );
}

fn ellipse_point(
    center: [f64; 2],
    e1: [f64; 2],
    e2: [f64; 2],
    a: f64,
    b: f64,
    theta: f64,
) -> [f64; 2] {
    [
        center[0] + a * theta.cos() * e1[0] + b * theta.sin() * e2[0],
        center[1] + a * theta.cos() * e1[1] + b * theta.sin() * e2[1],
    ]
}

fn undo_depth(controller: &HostController) -> usize {
    controller
        .application
        .history
        .get(&controller.document_id)
        .map(|history| history.undo_depth())
        .unwrap_or(0)
}

fn pierce_once(controller: &mut HostController) -> cad_domain::CadResult<cad_app::CommandOutcome> {
    let document = controller.document_id;
    let viewport = controller.viewport_id;
    controller.application.execute(
        &mut controller.session,
        Command {
            schema_version: 1,
            id: CommandId::Extended(ExtendedCommandId::GeomConstraint),
            document,
            viewport,
            payload: CommandPayload::SketchConstraint(SketchConstraint::Pierce),
        },
    )
}

fn pierce_error(controller: &mut HostController, ids: &[EntityId]) -> cad_domain::CadError {
    select(controller, ids);
    pierce_once(controller).expect_err("the pierce selection or solve is refused")
}

#[test]
pub(crate) fn pierce_point_outside_quarter_ellipse_lands_on_the_nearest_endpoint_and_persists() {
    let mut source = controller();
    // Quarter ellipse: center (0, 0), a = 5, b = 3, from (5, 0) at theta = 0
    // to (0, 3) at theta = pi/2.
    let ellipse_id = create_ellipse(
        &mut source,
        [0.0, 0.0],
        [5.0, 0.0],
        0.6,
        0.0,
        std::f64::consts::FRAC_PI_2,
    );
    let state_before = ellipse_state(&source, ellipse_id);
    // (-4, 4) is outside the quarter: sqrt(17) from (0, 3) and sqrt(97) from
    // (5, 0). The old supporting-ellipse semantics would have landed it in
    // the second quadrant on the full ellipse; the arc segment clamps to the
    // nearer endpoint (0, 3).
    let point_id = create_point(&mut source, [-4.0, 4.0]);
    let before_undo = undo_depth(&source);
    // Curve first: the stored row is still normalized point-first.
    select(&mut source, &[ellipse_id, point_id]);
    let outcome = pierce_once(&mut source).expect("PIERCE applies");

    assert!(
        outcome.diagnostics.iter().any(|diagnostic| {
            diagnostic.code == "constraint.applied"
                && diagnostic.message.contains("solved 1 point(s)")
        }),
        "the POINT entity is the only solved variable: {:?}",
        outcome.diagnostics
    );
    assert_eq!(source.session.constraint_relations.len(), 1);
    let relation = &source.session.constraint_relations[0];
    assert_eq!(relation.kind, SketchConstraint::Pierce);
    assert_eq!(relation.kind.token(), "PIERCE");
    assert_eq!(relation.entities, vec![point_id, ellipse_id]);
    assert_eq!(relation.value, None);
    assert!(relation.fixed.is_empty());
    let solved = point_of(&source, point_id);
    close(solved[0], 0.0);
    close(solved[1], 3.0);
    assert!(ellipse_residual(&source, point_id, ellipse_id).abs() < 1e-6);
    assert_state_close(ellipse_state(&source, ellipse_id), state_before);
    assert_eq!(
        undo_depth(&source),
        before_undo + 1,
        "one transaction / one undo step"
    );

    let snapshot = source.snapshot_document().expect("snapshot");
    assert!(snapshot.has_pierce_ellipse_constraint());
    let rows = snapshot
        .tables
        .get(cad_db::TableKind::Constraints)
        .expect("constraint table");
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0]["kind"], "pierce");
    assert_eq!(
        rows[0]["entities"],
        serde_json::json!([point_id.0, ellipse_id.0])
    );
    assert!(rows[0].get("value").is_none());
    assert!(rows[0].get("fixed").is_none());

    let mut reopened = controller();
    reopened
        .install_snapshot(
            &snapshot,
            PersistenceState::untitled(),
            Some("pierce-ellipse-arc".into()),
        )
        .expect("install");
    assert_eq!(reopened.session.constraint_relations.len(), 1);
    let loaded = &reopened.session.constraint_relations[0];
    assert_eq!(loaded.kind, SketchConstraint::Pierce);
    assert_eq!(loaded.entities, vec![point_id, ellipse_id]);
    let at = point_of(&reopened, point_id);
    close(at[0], 0.0);
    close(at[1], 3.0);
    assert!(ellipse_residual(&reopened, point_id, ellipse_id).abs() < 1e-6);
    assert_state_close(ellipse_state(&reopened, ellipse_id), state_before);

    // Repeating the same pair (in the other selection order) is idempotent.
    select(&mut source, &[point_id, ellipse_id]);
    let _ = pierce_once(&mut source).expect("repeating PIERCE succeeds");
    assert_eq!(source.session.constraint_relations.len(), 1);
    assert_eq!(point_of(&source, point_id), solved);

    // Undo restores the geometry (the idempotent repeat is its own
    // transaction, so two undos return to the geometry from before PIERCE).
    execute(&mut source, CommandId::Undo, CommandPayload::None);
    execute(&mut source, CommandId::Undo, CommandPayload::None);
    let restored = point_of(&source, point_id);
    close(restored[0], -4.0);
    close(restored[1], 4.0);
    assert_state_close(ellipse_state(&source, ellipse_id), state_before);
}

#[test]
pub(crate) fn pierce_point_inside_quarter_ellipse_projects_onto_the_arc() {
    let mut source = controller();
    let ellipse_id = create_ellipse(
        &mut source,
        [0.0, 0.0],
        [5.0, 0.0],
        0.6,
        0.0,
        std::f64::consts::FRAC_PI_2,
    );
    let state_before = ellipse_state(&source, ellipse_id);
    let source_point = [2.0, 1.0];
    let point_id = create_point(&mut source, source_point);
    select(&mut source, &[point_id, ellipse_id]);
    constrain(&mut source, SketchConstraint::Pierce);

    assert_eq!(source.session.constraint_relations.len(), 1);
    assert_eq!(
        source.session.constraint_relations[0].entities,
        vec![point_id, ellipse_id]
    );
    assert_point_on_ellipse_arc(&source, point_id, ellipse_id);
    let at = point_of(&source, point_id);
    assert!(
        (at[0] - source_point[0]).abs() > 1e-3 || (at[1] - source_point[1]).abs() > 1e-3,
        "the point moved onto the ellipse arc: {at:?}"
    );

    let (center, e1, e2, a, b, start, sweep) = ellipse_frame_2d(&source, ellipse_id);
    let d = [at[0] - center[0], at[1] - center[1]];
    let theta = ((d[0] * e2[0] + d[1] * e2[1]) / b).atan2((d[0] * e1[0] + d[1] * e1[1]) / a);
    assert!(
        (start - 1e-6..=start + sweep + 1e-6).contains(&theta),
        "the projected angle {theta} left the quarter arc [{start}, {}]",
        start + sweep
    );
    let base = (at[0] - source_point[0]).hypot(at[1] - source_point[1]);
    for delta in [1e-3, 1e-2, 0.2] {
        for angle in [theta - delta, theta + delta] {
            if angle < start || angle > start + sweep {
                continue;
            }
            let candidate = ellipse_point(center, e1, e2, a, b, angle);
            let distance = (candidate[0] - source_point[0]).hypot(candidate[1] - source_point[1]);
            assert!(
                distance + 1e-7 >= base,
                "theta {theta}: candidate {angle} at {distance} is closer than the projection \
                 {base}"
            );
        }
    }
    assert_state_close(ellipse_state(&source, ellipse_id), state_before);
}

#[test]
pub(crate) fn pierce_reverse_sweep_quarter_ellipse_uses_the_same_segment() {
    let mut source = controller();
    // start = pi/2, sweep = -pi/2 sweeps from (0, 3) back to (5, 0): the same
    // quarter arc as start = 0, sweep = +pi/2.
    let ellipse_id = create_ellipse(
        &mut source,
        [0.0, 0.0],
        [5.0, 0.0],
        0.6,
        std::f64::consts::FRAC_PI_2,
        -std::f64::consts::FRAC_PI_2,
    );
    let state_before = ellipse_state(&source, ellipse_id);
    let outside = create_point(&mut source, [-4.0, 4.0]);
    let inside = create_point(&mut source, [2.0, 1.0]);

    select(&mut source, &[outside, ellipse_id]);
    constrain(&mut source, SketchConstraint::Pierce);
    select(&mut source, &[inside, ellipse_id]);
    constrain(&mut source, SketchConstraint::Pierce);

    assert_eq!(source.session.constraint_relations.len(), 2);
    let at = point_of(&source, outside);
    close(at[0], 0.0);
    close(at[1], 3.0);
    assert_point_on_ellipse_arc(&source, inside, ellipse_id);
    let inside_at = point_of(&source, inside);
    assert!(
        (inside_at[0] - 2.0).abs() > 1e-3 || (inside_at[1] - 1.0).abs() > 1e-3,
        "the inside point moved onto the ellipse arc: {inside_at:?}"
    );
    assert_state_close(ellipse_state(&source, ellipse_id), state_before);
}

#[test]
pub(crate) fn pierce_tiny_sweep_ellipse_lands_on_its_endpoint() {
    let mut source = controller();
    // CreateEllipse refuses a zero sweep (it is a point, not an arc), so use a
    // tiny 1e-6 rad sweep: the arc is effectively the single endpoint (5, 0).
    // The solver itself treats sweep = 0 as that same endpoint.
    let ellipse_id = create_ellipse(&mut source, [0.0, 0.0], [5.0, 0.0], 0.6, 0.0, 1e-6);
    let state_before = ellipse_state(&source, ellipse_id);
    let point_id = create_point(&mut source, [2.0, 2.0]);
    select(&mut source, &[point_id, ellipse_id]);
    constrain(&mut source, SketchConstraint::Pierce);

    assert_eq!(source.session.constraint_relations.len(), 1);
    let at = point_of(&source, point_id);
    close(at[0], 5.0);
    close(at[1], 0.0);
    assert!(ellipse_residual(&source, point_id, ellipse_id).abs() < 1e-6);
    assert_state_close(ellipse_state(&source, ellipse_id), state_before);
}

#[test]
pub(crate) fn pierce_point_onto_full_ellipse_keeps_the_supporting_ellipse_result() {
    let mut source = controller();
    // A full ellipse (|sweep| = 2*pi) has no clamp; its results match the old
    // supporting-ellipse semantics.
    let ellipse_id = create_ellipse(
        &mut source,
        [0.0, 0.0],
        [5.0, 0.0],
        0.6,
        0.0,
        std::f64::consts::TAU,
    );
    let state_before = ellipse_state(&source, ellipse_id);
    let major_point = create_point(&mut source, [10.0, 0.0]);
    let minor_point = create_point(&mut source, [0.0, 10.0]);
    let off_axis = create_point(&mut source, [4.0, 5.0]);

    select(&mut source, &[major_point, ellipse_id]);
    constrain(&mut source, SketchConstraint::Pierce);
    select(&mut source, &[minor_point, ellipse_id]);
    constrain(&mut source, SketchConstraint::Pierce);
    select(&mut source, &[off_axis, ellipse_id]);
    constrain(&mut source, SketchConstraint::Pierce);

    assert_eq!(source.session.constraint_relations.len(), 3);
    let at = point_of(&source, major_point);
    close(at[0], 5.0);
    close(at[1], 0.0);
    let at = point_of(&source, minor_point);
    close(at[0], 0.0);
    close(at[1], 3.0);
    assert_point_on_ellipse_arc(&source, off_axis, ellipse_id);
    assert_state_close(ellipse_state(&source, ellipse_id), state_before);
}

#[test]
pub(crate) fn pierce_quarter_ellipse_with_negative_z_normal_uses_cross_normal_major_for_minor_axis() {
    let mut source = controller();
    // normal = -Z: minor = cross(normal, major) = cross(-Z, +X) = -Y, so the
    // quarter arc (start 0, sweep pi/2) runs from (5, 0) down to (0, -3). A
    // wrong e2 sign would put the arc in the upper-right quadrant and send
    // (-4, 4) to (0, 3) instead.
    let ellipse_id = create_ellipse_with_normal_z(
        &mut source,
        [0.0, 0.0],
        [5.0, 0.0],
        0.6,
        0.0,
        std::f64::consts::FRAC_PI_2,
        -1.0,
    );
    let state_before = ellipse_state(&source, ellipse_id);
    let point_id = create_point(&mut source, [-4.0, 4.0]);
    select(&mut source, &[point_id, ellipse_id]);
    constrain(&mut source, SketchConstraint::Pierce);

    assert_eq!(source.session.constraint_relations.len(), 1);
    let at = point_of(&source, point_id);
    close(at[0], 0.0);
    close(at[1], -3.0);
    assert!(ellipse_residual(&source, point_id, ellipse_id).abs() < 1e-6);
    assert_state_close(ellipse_state(&source, ellipse_id), state_before);
}

#[test]
pub(crate) fn pierce_ellipse_arc_conflict_leaves_geometry_and_relations_untouched() {
    let mut source = controller();
    let ellipse_id = create_ellipse(
        &mut source,
        [0.0, 0.0],
        [5.0, 0.0],
        0.6,
        0.0,
        std::f64::consts::FRAC_PI_2,
    );
    let point_id = create_point(&mut source, [-4.0, 4.0]);
    select(&mut source, &[point_id]);
    constrain(&mut source, SketchConstraint::Fix);
    assert_eq!(source.session.constraint_relations.len(), 1);
    let relations_before = source.session.constraint_relations.clone();
    let state_before = ellipse_state(&source, ellipse_id);
    let undo_before = undo_depth(&source);

    let error = pierce_error(&mut source, &[point_id, ellipse_id]);
    let text = format!("{error:?}");
    assert!(
        text.contains("constraint.conflict"),
        "a pinned off-arc point cannot also pierce the constant ellipse arc: {text}"
    );
    assert_eq!(source.session.constraint_relations, relations_before);
    assert_eq!(point_of(&source, point_id), [-4.0, 4.0]);
    assert_state_close(ellipse_state(&source, ellipse_id), state_before);
    assert_eq!(undo_depth(&source), undo_before);
}

#[test]
pub(crate) fn pierce_ellipse_arc_is_refused_in_viewer_mode_without_writing() {
    let mut source = controller();
    let ellipse_id = create_ellipse(
        &mut source,
        [0.0, 0.0],
        [5.0, 0.0],
        0.6,
        0.0,
        std::f64::consts::FRAC_PI_2,
    );
    let point_id = create_point(&mut source, [2.0, 1.0]);
    let before_point = point_of(&source, point_id);
    let before_state = ellipse_state(&source, ellipse_id);
    source
        .session
        .switch_mode(cad_app::AppMode::Viewer)
        .expect("viewer");

    let error = pierce_error(&mut source, &[point_id, ellipse_id]);
    assert!(
        matches!(error, cad_domain::CadError::PermissionDenied),
        "{error:?}"
    );
    assert!(source.session.constraint_relations.is_empty());
    assert_eq!(point_of(&source, point_id), before_point);
    assert_state_close(ellipse_state(&source, ellipse_id), before_state);
}

#[test]
pub(crate) fn pierce_on_ellipse_arc_is_idempotent_for_the_same_pair() {
    let mut source = controller();
    let ellipse_id = create_ellipse(
        &mut source,
        [0.0, 0.0],
        [5.0, 0.0],
        0.6,
        0.0,
        std::f64::consts::FRAC_PI_2,
    );
    let point_id = create_point(&mut source, [2.0, 1.0]);
    select(&mut source, &[point_id, ellipse_id]);
    constrain(&mut source, SketchConstraint::Pierce);
    let relations = source.session.constraint_relations.clone();
    let point_after = point_of(&source, point_id);
    let state_after = ellipse_state(&source, ellipse_id);

    select(&mut source, &[ellipse_id, point_id]);
    constrain(&mut source, SketchConstraint::Pierce);
    assert_eq!(source.session.constraint_relations.len(), 1);
    assert_eq!(source.session.constraint_relations, relations);
    assert_eq!(point_of(&source, point_id), point_after);
    assert_state_close(ellipse_state(&source, ellipse_id), state_after);
}

#[test]
pub(crate) fn undo_restores_point_after_pierce_on_ellipse_arc() {
    let mut source = controller();
    let ellipse_id = create_ellipse(
        &mut source,
        [0.0, 0.0],
        [5.0, 0.0],
        0.6,
        0.0,
        std::f64::consts::FRAC_PI_2,
    );
    let point_id = create_point(&mut source, [2.0, 1.0]);
    let point_before = point_of(&source, point_id);
    let state_before = ellipse_state(&source, ellipse_id);
    select(&mut source, &[point_id, ellipse_id]);
    constrain(&mut source, SketchConstraint::Pierce);
    assert_point_on_ellipse_arc(&source, point_id, ellipse_id);

    execute(&mut source, CommandId::Undo, CommandPayload::None);
    assert_eq!(point_of(&source, point_id), point_before);
    assert_state_close(ellipse_state(&source, ellipse_id), state_before);
}

#[test]
pub(crate) fn delconstraint_drops_pierce_ellipse_arc_and_frees_the_point() {
    let mut source = controller();
    let ellipse_id = create_ellipse(
        &mut source,
        [0.0, 0.0],
        [5.0, 0.0],
        0.6,
        0.0,
        std::f64::consts::FRAC_PI_2,
    );
    let point_id = create_point(&mut source, [2.0, 1.0]);
    select(&mut source, &[point_id, ellipse_id]);
    constrain(&mut source, SketchConstraint::Pierce);
    assert_eq!(source.session.constraint_relations.len(), 1);
    let snapshot = source.snapshot_document().expect("snapshot");
    assert!(snapshot.has_pierce_ellipse_constraint());
    let rows = snapshot
        .tables
        .get(cad_db::TableKind::Constraints)
        .expect("constraint table");
    assert_eq!(rows.len(), 1);
    let point_before = point_of(&source, point_id);
    let state_before = ellipse_state(&source, ellipse_id);
    let undo_before = undo_depth(&source);

    select(&mut source, &[point_id]);
    execute(
        &mut source,
        CommandId::Extended(ExtendedCommandId::DelConstraint),
        CommandPayload::None,
    );
    assert!(source.session.constraint_relations.is_empty());
    assert_eq!(point_of(&source, point_id), point_before);
    assert_state_close(ellipse_state(&source, ellipse_id), state_before);
    assert_eq!(undo_depth(&source), undo_before);
    let snapshot = source.snapshot_document().expect("snapshot");
    assert!(!snapshot.has_pierce_ellipse_constraint());
    assert!(
        snapshot
            .tables
            .get(cad_db::TableKind::Constraints)
            .is_none(),
        "a deleted pierce leaves no constraint table behind"
    );

    // With the relation gone a Y drive moves the point off the ellipse arc.
    select(&mut source, &[point_id]);
    execute(
        &mut source,
        CommandId::Extended(ExtendedCommandId::DimConstraint),
        CommandPayload::SketchDimension(SketchDimensionKind::CoordinateYPoint, 7.0),
    );
    close(point_of(&source, point_id)[1], 7.0);
}
