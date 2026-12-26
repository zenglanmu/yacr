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

fn point(controller: &mut HostController, at: [f64; 2]) -> EntityId {
    let outcome = execute(
        controller,
        CommandId::CreatePoint,
        CommandPayload::Points(vec![at_point(at)]),
    );
    EntityId(outcome.objects[0].0)
}

fn circle(controller: &mut HostController, center: [f64; 2], rim: [f64; 2]) -> EntityId {
    let outcome = execute(
        controller,
        CommandId::CreateCircle,
        CommandPayload::Points(vec![at_point(center), at_point(rim)]),
    );
    EntityId(outcome.objects[0].0)
}

fn at_point(value: [f64; 2]) -> Point3 {
    Point3 {
        x: value[0],
        y: value[1],
        z: 0.0,
    }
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

fn close(actual: f64, expected: f64) {
    assert!(
        (actual - expected).abs() < 1e-5,
        "{actual} != {expected} (within 1e-5)"
    );
}

fn undo_depth(controller: &HostController) -> usize {
    controller
        .application
        .history
        .get(&controller.document_id)
        .map(|history| history.undo_depth())
        .unwrap_or(0)
}

fn midpoint_once(
    controller: &mut HostController,
) -> cad_domain::CadResult<cad_app::CommandOutcome> {
    let document = controller.document_id;
    let viewport = controller.viewport_id;
    controller.application.execute(
        &mut controller.session,
        Command {
            schema_version: 1,
            id: CommandId::Extended(ExtendedCommandId::GeomConstraint),
            document,
            viewport,
            payload: CommandPayload::SketchConstraint(SketchConstraint::Midpoint),
        },
    )
}

fn midpoint_error(controller: &mut HostController, ids: &[EntityId]) -> cad_domain::CadError {
    select(controller, ids);
    midpoint_once(controller).expect_err("the midpoint selection or solve is refused")
}

fn assert_point_on_arc_midpoint(controller: &HostController, point_id: EntityId, arc_id: EntityId) {
    let (center, radius, start, sweep) = arc_of(controller, arc_id);
    let angle = start + sweep * 0.5;
    let expected = [
        center[0] + radius * angle.cos(),
        center[1] + radius * angle.sin(),
    ];
    let actual = point_of(controller, point_id);
    close(actual[0], expected[0]);
    close(actual[1], expected[1]);
}

#[test]
pub(crate) fn midpoint_point_and_arc_normalize_point_first_and_persist() {
    let mut source = controller();
    let arc_id = create_arc(&mut source, [10.0, 10.0], 5.0, 0.0, std::f64::consts::PI);
    let point_id = point(&mut source, [12.0, 12.0]);
    let point_before = point_of(&source, point_id);
    let arc_before = arc_of(&source, arc_id);
    let before_undo = undo_depth(&source);

    // Arc selected first: the stored row is still normalized point-first.
    select(&mut source, &[arc_id, point_id]);
    constrain(&mut source, SketchConstraint::Midpoint);

    assert_eq!(source.session.constraint_relations.len(), 1);
    let relation = &source.session.constraint_relations[0];
    assert_eq!(relation.kind, SketchConstraint::Midpoint);
    assert_eq!(relation.entities, vec![point_id, arc_id]);
    assert_eq!(relation.value, None);
    assert!(relation.fixed.is_empty());
    assert_point_on_arc_midpoint(&source, point_id, arc_id);
    // The arc's own angles never move; center/radius are free solver variables.
    let (_, _, start_after, sweep_after) = arc_of(&source, arc_id);
    close(start_after, arc_before.2);
    close(sweep_after, arc_before.3);
    assert_eq!(
        undo_depth(&source),
        before_undo + 1,
        "one transaction / one undo step"
    );

    let snapshot = source.snapshot_document().expect("snapshot");
    assert!(snapshot.has_midpoint_arc_constraint());
    let rows = snapshot
        .tables
        .get(cad_db::TableKind::Constraints)
        .expect("constraint table");
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0]["kind"], "midpoint");
    assert_eq!(
        rows[0]["entities"],
        serde_json::json!([point_id.0, arc_id.0])
    );
    assert!(rows[0].get("value").is_none());

    let mut reopened = controller();
    reopened
        .install_snapshot(
            &snapshot,
            PersistenceState::untitled(),
            Some("midpoint-arc".into()),
        )
        .expect("install");
    assert_eq!(reopened.session.constraint_relations.len(), 1);
    assert_eq!(
        reopened.session.constraint_relations[0].kind,
        SketchConstraint::Midpoint
    );
    assert_eq!(
        reopened.session.constraint_relations[0].entities,
        vec![point_id, arc_id]
    );
    assert_point_on_arc_midpoint(&reopened, point_id, arc_id);

    // Undo restores the pre-constraint point and arc geometry.
    execute(&mut source, CommandId::Undo, CommandPayload::None);
    assert_eq!(point_of(&source, point_id), point_before);
    assert_eq!(arc_of(&source, arc_id), arc_before);
}

#[test]
pub(crate) fn midpoint_point_on_a_fixed_arc_lands_on_the_mid_sweep_point() {
    let mut source = controller();
    let arc_id = create_arc(&mut source, [10.0, 10.0], 5.0, 0.0, std::f64::consts::PI);
    select(&mut source, &[arc_id]);
    constrain(&mut source, SketchConstraint::Fix);
    let arc_fixed = arc_of(&source, arc_id);
    let point_id = point(&mut source, [12.0, 12.0]);

    select(&mut source, &[point_id, arc_id]);
    constrain(&mut source, SketchConstraint::Midpoint);

    // Start 0, sweep pi CCW: the mid-sweep angle is pi/2, so the point lands
    // at center + radius * (0, 1) = (10, 15).
    let at = point_of(&source, point_id);
    close(at[0], 10.0);
    close(at[1], 15.0);
    assert_eq!(
        arc_of(&source, arc_id),
        arc_fixed,
        "the FIXed arc center/radius/angles do not move"
    );
    assert_point_on_arc_midpoint(&source, point_id, arc_id);
}

#[test]
pub(crate) fn midpoint_point_on_a_rotated_reversed_arc_uses_the_mid_sweep_angle() {
    let mut source = controller();
    // Start pi/2, sweep -pi/2 (clockwise): the mid-sweep angle is pi/4.
    let arc_id = create_arc(
        &mut source,
        [2.0, 3.0],
        4.0,
        std::f64::consts::FRAC_PI_2,
        -std::f64::consts::FRAC_PI_2,
    );
    select(&mut source, &[arc_id]);
    constrain(&mut source, SketchConstraint::Fix);
    let point_id = point(&mut source, [0.0, 0.0]);

    select(&mut source, &[arc_id, point_id]);
    constrain(&mut source, SketchConstraint::Midpoint);

    let e = [
        std::f64::consts::FRAC_1_SQRT_2,
        std::f64::consts::FRAC_1_SQRT_2,
    ];
    let at = point_of(&source, point_id);
    close(at[0], 2.0 + 4.0 * e[0]);
    close(at[1], 3.0 + 4.0 * e[1]);
    assert_point_on_arc_midpoint(&source, point_id, arc_id);
}

#[test]
pub(crate) fn midpoint_on_arc_is_idempotent_for_the_same_pair() {
    let mut source = controller();
    let arc_id = create_arc(&mut source, [10.0, 10.0], 5.0, 0.0, std::f64::consts::PI);
    let point_id = point(&mut source, [12.0, 12.0]);

    select(&mut source, &[point_id, arc_id]);
    constrain(&mut source, SketchConstraint::Midpoint);
    let relations = source.session.constraint_relations.clone();

    // The same pair in the other selection order is the same relation.
    select(&mut source, &[arc_id, point_id]);
    constrain(&mut source, SketchConstraint::Midpoint);
    assert_eq!(source.session.constraint_relations.len(), 1);
    assert_eq!(source.session.constraint_relations, relations);
    assert_point_on_arc_midpoint(&source, point_id, arc_id);
}

#[test]
pub(crate) fn midpoint_arc_conflict_leaves_geometry_and_relations_untouched() {
    let mut source = controller();
    let arc_id = create_arc(&mut source, [10.0, 10.0], 5.0, 0.0, std::f64::consts::PI);
    let point_id = point(&mut source, [0.0, 0.0]);
    // Pin the arc at its mid-sweep point (10, 15) and the point at (0, 0):
    // the midpoint relation has no common solution.
    select(&mut source, &[arc_id]);
    constrain(&mut source, SketchConstraint::Fix);
    select(&mut source, &[point_id]);
    constrain(&mut source, SketchConstraint::Fix);

    let relations_before = source.session.constraint_relations.clone();
    let point_before = point_of(&source, point_id);
    let arc_before = arc_of(&source, arc_id);
    let undo_before = undo_depth(&source);

    let error = midpoint_error(&mut source, &[point_id, arc_id]);
    let text = format!("{error:?}");
    assert!(
        text.contains("constraint.conflict"),
        "two pinned endpoints cannot share the arc midpoint: {text}"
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
pub(crate) fn midpoint_arc_refuses_wrong_selections_by_name() {
    let mut source = controller();
    let arc_id = create_arc(&mut source, [10.0, 10.0], 5.0, 0.0, std::f64::consts::PI);
    let second_arc = create_arc(&mut source, [30.0, 10.0], 5.0, 0.0, std::f64::consts::PI);
    let circle_id = circle(&mut source, [5.0, 5.0], [7.0, 5.0]);
    let line_id = line(&mut source, [0.0, 0.0], [10.0, 0.0]);
    let first_point = point(&mut source, [1.0, 1.0]);
    let second_point = point(&mut source, [2.0, 2.0]);
    let before_undo = undo_depth(&source);

    for (ids, expected) in [
        (vec![], "constraint.selection_required"),
        (vec![arc_id], "constraint.midpoint_entities"),
        (vec![first_point, circle_id], "constraint.midpoint_entities"),
        (vec![line_id, arc_id], "constraint.midpoint_entities"),
        (vec![arc_id, second_arc], "constraint.midpoint_entities"),
        (
            vec![first_point, second_point],
            "constraint.midpoint_entities",
        ),
        (
            vec![first_point, line_id, arc_id],
            "constraint.midpoint_entities",
        ),
    ] {
        let error = midpoint_error(&mut source, &ids);
        let text = format!("{error:?}");
        assert!(text.contains(expected), "MIDPOINT {expected}: {text}");
        assert!(
            source.session.constraint_relations.is_empty(),
            "a refusal writes no relation: {ids:?}"
        );
        assert_eq!(
            undo_depth(&source),
            before_undo,
            "a refusal writes no transaction: {ids:?}"
        );
    }

    // A reference to another document is refused by name.
    let document = source.document_id;
    source.session.selection = SelectionSet::from_refs(vec![SelectionRef {
        document: cad_domain::DocumentId(document.0.saturating_add(999)),
        entity: arc_id,
        instance: InstancePath::default(),
        sub_element: None,
    }]);
    let error = midpoint_once(&mut source).expect_err("a foreign reference is refused");
    let text = format!("{error:?}");
    assert!(text.contains("constraint.foreign_document"), "{text}");

    // A sub-element reference is refused by name.
    source.session.selection = SelectionSet::from_refs(vec![SelectionRef {
        document,
        entity: arc_id,
        instance: InstancePath::default(),
        sub_element: Some(cad_domain::SubElementId {
            source_key: "edge:1".into(),
            topology_revision: cad_domain::Revision(0),
        }),
    }]);
    let error = midpoint_once(&mut source).expect_err("a sub-element reference is refused");
    let text = format!("{error:?}");
    assert!(text.contains("constraint.not_addressable"), "{text}");

    assert!(source.session.constraint_relations.is_empty());
    assert_eq!(undo_depth(&source), before_undo);
}

#[test]
pub(crate) fn midpoint_arc_is_refused_in_viewer_mode_without_writing() {
    let mut source = controller();
    let arc_id = create_arc(&mut source, [10.0, 10.0], 5.0, 0.0, std::f64::consts::PI);
    let point_id = point(&mut source, [12.0, 12.0]);
    let arc_before = arc_of(&source, arc_id);
    let point_before = point_of(&source, point_id);
    source
        .session
        .switch_mode(cad_app::AppMode::Viewer)
        .expect("viewer");

    let error = midpoint_error(&mut source, &[point_id, arc_id]);
    assert!(
        matches!(error, cad_domain::CadError::PermissionDenied),
        "{error:?}"
    );
    assert!(source.session.constraint_relations.is_empty());
    assert_eq!(arc_of(&source, arc_id), arc_before);
    assert_eq!(point_of(&source, point_id), point_before);
}

#[test]
pub(crate) fn delconstraint_drops_midpoint_arc_and_frees_the_point() {
    let mut source = controller();
    let arc_id = create_arc(&mut source, [10.0, 10.0], 5.0, 0.0, std::f64::consts::PI);
    let point_id = point(&mut source, [12.0, 12.0]);
    select(&mut source, &[point_id, arc_id]);
    constrain(&mut source, SketchConstraint::Midpoint);
    let point_before = point_of(&source, point_id);
    let arc_before = arc_of(&source, arc_id);
    let undo_before = undo_depth(&source);

    select(&mut source, &[arc_id]);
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
    assert!(!snapshot.has_midpoint_arc_constraint());
    assert!(
        snapshot
            .tables
            .get(cad_db::TableKind::Constraints)
            .is_none(),
        "a deleted midpoint relation leaves no constraint table behind"
    );

    // With the relation gone a POINT coordinate drive moves the point again.
    select(&mut source, &[point_id]);
    execute(
        &mut source,
        CommandId::Extended(ExtendedCommandId::DimConstraint),
        CommandPayload::SketchDimension(SketchDimensionKind::CoordinateXPoint, 42.0),
    );
    close(point_of(&source, point_id)[0], 42.0);
}
