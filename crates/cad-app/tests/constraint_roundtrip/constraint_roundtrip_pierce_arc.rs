#![allow(unused_imports, unused_macros)]
use super::*;

fn at(value: [f64; 2]) -> Point3 {
    Point3 {
        x: value[0],
        y: value[1],
        z: 0.0,
    }
}

/// Author an ARC with explicit center/radius/start/sweep through the
/// programmatic geometry payload.
fn create_arc(
    controller: &mut HostController,
    center: [f64; 2],
    radius: f64,
    start: f64,
    sweep: f64,
) -> EntityId {
    let outcome = execute(
        controller,
        CommandId::CreateArc,
        CommandPayload::Geometry(Box::new(cad_domain::SemanticGeometry::Arc {
            center: at(center),
            normal: Point3 {
                x: 0.0,
                y: 0.0,
                z: 1.0,
            },
            radius,
            start,
            sweep,
        })),
    );
    EntityId(outcome.objects[0].0)
}

fn point(controller: &mut HostController, position: [f64; 2]) -> EntityId {
    let outcome = execute(
        controller,
        CommandId::CreatePoint,
        CommandPayload::Points(vec![at(position)]),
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

/// `(center, radius, start, sweep)` of one ARC.
fn arc_of(controller: &HostController, id: EntityId) -> ([f64; 2], f64, f64, f64) {
    let drawing = controller.drawing().expect("drawing");
    let entity = drawing.entity(id).expect("arc");
    match &entity.geometry {
        cad_domain::SemanticGeometry::Arc {
            center,
            radius,
            start,
            sweep,
            ..
        } => ([center.x, center.y], *radius, *start, *sweep),
        other => panic!("not an ARC: {other:?}"),
    }
}

fn arc_span(controller: &HostController, id: EntityId) -> (f64, f64) {
    let (_, _, start, sweep) = arc_of(controller, id);
    (start, sweep)
}

fn close(actual: f64, expected: f64) {
    assert!(
        (actual - expected).abs() < 1e-5,
        "{actual} != {expected} (within 1e-5)"
    );
}

/// The solver may leave sub-nanometre round-off in a FIXed centre, so compare
/// the whole arc with the same tolerance as scalar coordinates.
fn assert_arc_close(actual: ([f64; 2], f64, f64, f64), expected: ([f64; 2], f64, f64, f64)) {
    close(actual.0[0], expected.0[0]);
    close(actual.0[1], expected.0[1]);
    close(actual.1, expected.1);
    close(actual.2, expected.2);
    close(actual.3, expected.3);
}

fn undo_depth(controller: &HostController) -> usize {
    controller
        .application
        .history
        .get(&controller.document_id)
        .map(|history| history.undo_depth())
        .unwrap_or(0)
}

fn wrap(angle: f64) -> f64 {
    let tau = std::f64::consts::TAU;
    let mut delta = angle % tau;
    if delta < 0.0 {
        delta += tau;
    }
    delta
}

/// The POINT lies on the solved ARC **segment**: same radius from the solved
/// center and its angle inside the stored signed sweep (endpoints included).
fn assert_point_on_arc_segment(controller: &HostController, point_id: EntityId, arc_id: EntityId) {
    let (center, radius, start, sweep) = arc_of(controller, arc_id);
    let position = point_of(controller, point_id);
    let vx = position[0] - center[0];
    let vy = position[1] - center[1];
    let distance = vx.hypot(vy);
    close(distance, radius);
    let phi = vy.atan2(vx);
    let inside = if sweep >= 0.0 {
        wrap(phi - start) <= sweep + 1e-6
    } else {
        wrap(start - phi) <= -sweep + 1e-6
    };
    assert!(
        inside,
        "the point angle {phi} is outside start {start} sweep {sweep}: point={position:?} \
         center={center:?}"
    );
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
pub(crate) fn pierce_point_onto_arc_in_sweep_solves_on_the_segment_and_persists() {
    let mut source = controller();
    // Upper semicircle: center (0, 0), radius 5, start 0, sweep pi.
    let arc_id = create_arc(&mut source, [0.0, 0.0], 5.0, 0.0, std::f64::consts::PI);
    let span_before = arc_span(&source, arc_id);
    // (8, 4) is at ~26.6 degrees, inside [0, pi].
    let point_id = point(&mut source, [8.0, 4.0]);
    let before_undo = undo_depth(&source);

    // Arc selected first: the stored row is still normalized point-first.
    select(&mut source, &[arc_id, point_id]);
    constrain(&mut source, SketchConstraint::Pierce);

    assert_eq!(source.session.constraint_relations.len(), 1);
    let relation = &source.session.constraint_relations[0];
    assert_eq!(relation.kind, SketchConstraint::Pierce);
    assert_eq!(relation.entities, vec![point_id, arc_id]);
    assert_eq!(relation.value, None);
    assert!(relation.fixed.is_empty());
    assert_point_on_arc_segment(&source, point_id, arc_id);
    assert_eq!(
        arc_span(&source, arc_id),
        span_before,
        "PIERCE moves the arc center/radius at most but preserves start/sweep"
    );
    assert_eq!(
        undo_depth(&source),
        before_undo + 1,
        "one transaction / one undo step"
    );

    let snapshot = source.snapshot_document().expect("snapshot");
    assert!(snapshot.has_pierce_arc_constraint());
    let rows = snapshot
        .tables
        .get(cad_db::TableKind::Constraints)
        .expect("constraint table");
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0]["kind"], "pierce");
    assert_eq!(
        rows[0]["entities"],
        serde_json::json!([point_id.0, arc_id.0])
    );
    assert!(rows[0].get("value").is_none());
    assert!(rows[0].get("fixed").is_none());

    // Reopen: the relation row is rebuilt as PointOnArc and the loaded graph
    // re-solves to residual 0 (the snapshot install refuses a conflicting
    // graph), with the point still on the arc segment.
    let mut reopened = controller();
    reopened
        .install_snapshot(
            &snapshot,
            PersistenceState::untitled(),
            Some("pierce-arc".into()),
        )
        .expect("install");
    assert_eq!(reopened.session.constraint_relations.len(), 1);
    let loaded = &reopened.session.constraint_relations[0];
    assert_eq!(loaded.kind, SketchConstraint::Pierce);
    assert_eq!(loaded.entities, vec![point_id, arc_id]);
    assert_eq!(loaded.value, None);
    assert_point_on_arc_segment(&reopened, point_id, arc_id);

    // Repeating the same pair (in the other selection order) is idempotent.
    select(&mut reopened, &[point_id, arc_id]);
    constrain(&mut reopened, SketchConstraint::Pierce);
    assert_eq!(reopened.session.constraint_relations.len(), 1);
    assert_point_on_arc_segment(&reopened, point_id, arc_id);
}

#[test]
pub(crate) fn pierce_point_outside_arc_sweep_lands_on_the_nearest_endpoint() {
    let mut source = controller();
    let arc_id = create_arc(&mut source, [0.0, 0.0], 5.0, 0.0, std::f64::consts::PI);
    select(&mut source, &[arc_id]);
    constrain(&mut source, SketchConstraint::Fix);
    let fixed_arc = arc_of(&source, arc_id);
    // (-8, -4) is at ~206.6 degrees, outside the upper half [0, pi]. It is 5
    // units from the arc endpoint (-5, 0) and ~13.6 from (5, 0). The old
    // supporting-circle semantics would have kept it on the circle at
    // (-4.472, -2.236); the arc-segment semantics clamps it to (-5, 0).
    let point_id = point(&mut source, [-8.0, -4.0]);
    select(&mut source, &[point_id, arc_id]);
    constrain(&mut source, SketchConstraint::Pierce);

    assert_eq!(source.session.constraint_relations.len(), 2);
    let at = point_of(&source, point_id);
    close(at[0], -5.0);
    close(at[1], 0.0);
    assert_arc_close(arc_of(&source, arc_id), fixed_arc);
    let relation = &source.session.constraint_relations[1];
    assert_eq!(relation.kind, SketchConstraint::Pierce);
    assert_eq!(relation.entities, vec![point_id, arc_id]);
}

#[test]
pub(crate) fn pierce_point_inside_fixed_arc_lands_on_the_segment() {
    let mut source = controller();
    let arc_id = create_arc(&mut source, [0.0, 0.0], 5.0, 0.0, std::f64::consts::PI);
    select(&mut source, &[arc_id]);
    constrain(&mut source, SketchConstraint::Fix);
    let fixed_arc = arc_of(&source, arc_id);
    // (2, 2) is inside the circle at 45 degrees, inside the upper half. Its
    // angle is in range, so it projects radially OUT to radius 5 at
    // (5/sqrt(2), 5/sqrt(2)).
    let point_id = point(&mut source, [2.0, 2.0]);
    select(&mut source, &[arc_id, point_id]);
    constrain(&mut source, SketchConstraint::Pierce);

    let scale = 5.0 * std::f64::consts::FRAC_1_SQRT_2;
    let at = point_of(&source, point_id);
    close(at[0], scale);
    close(at[1], scale);
    assert_arc_close(arc_of(&source, arc_id), fixed_arc);
}

#[test]
pub(crate) fn pierce_point_onto_full_turn_arc_uses_the_whole_circle() {
    let mut source = controller();
    let arc_id = create_arc(&mut source, [0.0, 0.0], 5.0, 0.0, std::f64::consts::TAU);
    select(&mut source, &[arc_id]);
    constrain(&mut source, SketchConstraint::Fix);
    // With sweep = 2*pi every angle is inside the sweep, so (0, -8) projects
    // radially onto the supporting circle at (0, -5), like PointOnCircle.
    let point_id = point(&mut source, [0.0, -8.0]);
    select(&mut source, &[point_id, arc_id]);
    constrain(&mut source, SketchConstraint::Pierce);

    let at = point_of(&source, point_id);
    close(at[0], 0.0);
    close(at[1], -5.0);
    assert_point_on_arc_segment(&source, point_id, arc_id);
}

#[test]
pub(crate) fn pierce_on_arc_is_idempotent_for_the_same_pair() {
    let mut source = controller();
    let arc_id = create_arc(&mut source, [0.0, 0.0], 5.0, 0.0, std::f64::consts::PI);
    let point_id = point(&mut source, [8.0, 4.0]);
    select(&mut source, &[point_id, arc_id]);
    constrain(&mut source, SketchConstraint::Pierce);
    let relations = source.session.constraint_relations.clone();
    let point_after = point_of(&source, point_id);
    let arc_after = arc_of(&source, arc_id);

    // The same pair in the other selection order is the same relation.
    select(&mut source, &[arc_id, point_id]);
    constrain(&mut source, SketchConstraint::Pierce);
    assert_eq!(source.session.constraint_relations.len(), 1);
    assert_eq!(source.session.constraint_relations, relations);
    assert_eq!(point_of(&source, point_id), point_after);
    assert_eq!(arc_of(&source, arc_id), arc_after);
}

#[test]
pub(crate) fn undo_restores_point_and_arc_after_pierce_on_arc() {
    let mut source = controller();
    let arc_id = create_arc(&mut source, [0.0, 0.0], 5.0, 0.0, std::f64::consts::PI);
    let point_id = point(&mut source, [8.0, 4.0]);
    let point_before = point_of(&source, point_id);
    let arc_before = arc_of(&source, arc_id);
    select(&mut source, &[point_id, arc_id]);
    constrain(&mut source, SketchConstraint::Pierce);
    assert_point_on_arc_segment(&source, point_id, arc_id);

    execute(&mut source, CommandId::Undo, CommandPayload::None);
    assert_eq!(point_of(&source, point_id), point_before);
    assert_eq!(arc_of(&source, arc_id), arc_before);
}

#[test]
pub(crate) fn pierce_arc_conflict_leaves_geometry_and_relations_untouched() {
    let mut source = controller();
    let arc_id = create_arc(&mut source, [0.0, 0.0], 5.0, 0.0, std::f64::consts::PI);
    select(&mut source, &[arc_id]);
    constrain(&mut source, SketchConstraint::Fix);
    // Pin the point below the arc at (0, -8): it is not on the upper
    // semicircle's segment (the nearest endpoints are (5, 0) and (-5, 0)),
    // and both the point and the arc are fixed, so the relation conflicts.
    let point_id = point(&mut source, [0.0, -8.0]);
    select(&mut source, &[point_id]);
    constrain(&mut source, SketchConstraint::Fix);
    let relations_before = source.session.constraint_relations.clone();
    let point_before = point_of(&source, point_id);
    let arc_before = arc_of(&source, arc_id);
    let undo_before = undo_depth(&source);

    let error = pierce_error(&mut source, &[point_id, arc_id]);
    let text = format!("{error:?}");
    assert!(
        text.contains("constraint.conflict"),
        "two pinned rows with no common arc-segment point conflict: {text}"
    );
    assert_eq!(
        source.session.constraint_relations, relations_before,
        "the conflicting relation is not kept"
    );
    assert_eq!(point_of(&source, point_id), point_before);
    assert_eq!(arc_of(&source, arc_id), arc_before);
    assert_eq!(
        undo_depth(&source),
        undo_before,
        "no transaction is written"
    );
}

#[test]
pub(crate) fn delconstraint_drops_pierce_arc_and_frees_the_point() {
    let mut source = controller();
    let arc_id = create_arc(&mut source, [0.0, 0.0], 5.0, 0.0, std::f64::consts::PI);
    let point_id = point(&mut source, [8.0, 4.0]);
    select(&mut source, &[point_id, arc_id]);
    constrain(&mut source, SketchConstraint::Pierce);
    assert_eq!(source.session.constraint_relations.len(), 1);
    let point_before = point_of(&source, point_id);
    let arc_before = arc_of(&source, arc_id);
    let undo_before = undo_depth(&source);

    select(&mut source, &[point_id]);
    execute(
        &mut source,
        CommandId::Extended(ExtendedCommandId::DelConstraint),
        CommandPayload::None,
    );
    assert!(source.session.constraint_relations.is_empty());
    assert_eq!(point_of(&source, point_id), point_before);
    assert_eq!(arc_of(&source, arc_id), arc_before);
    assert_eq!(undo_depth(&source), undo_before);
    let snapshot = source.snapshot_document().expect("snapshot");
    assert!(!snapshot.has_pierce_arc_constraint());
    assert!(
        snapshot
            .tables
            .get(cad_db::TableKind::Constraints)
            .is_none(),
        "a deleted pierce relation leaves no constraint table behind"
    );

    // With the relation gone a POINT coordinate drive moves the point off the
    // arc again.
    select(&mut source, &[point_id]);
    execute(
        &mut source,
        CommandId::Extended(ExtendedCommandId::DimConstraint),
        CommandPayload::SketchDimension(SketchDimensionKind::CoordinateXPoint, 42.0),
    );
    close(point_of(&source, point_id)[0], 42.0);
}
