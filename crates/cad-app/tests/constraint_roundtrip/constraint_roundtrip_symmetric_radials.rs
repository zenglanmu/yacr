#![allow(unused_imports, unused_macros)]
use super::*;

fn close(actual: f64, expected: f64) {
    assert!(
        (actual - expected).abs() < 1e-5,
        "{actual} != {expected} (within 1e-5)"
    );
}

fn circle(controller: &mut HostController, center: [f64; 2], rim: [f64; 2]) -> EntityId {
    let outcome = execute(
        controller,
        CommandId::CreateCircle,
        CommandPayload::Points(vec![
            Point3 {
                x: center[0],
                y: center[1],
                z: 0.0,
            },
            Point3 {
                x: rim[0],
                y: rim[1],
                z: 0.0,
            },
        ]),
    );
    EntityId(outcome.objects[0].0)
}

fn arc(
    controller: &mut HostController,
    first: [f64; 2],
    second: [f64; 2],
    third: [f64; 2],
) -> EntityId {
    let at = |value: [f64; 2]| Point3 {
        x: value[0],
        y: value[1],
        z: 0.0,
    };
    let outcome = execute(
        controller,
        CommandId::CreateArc,
        CommandPayload::Points(vec![at(first), at(second), at(third)]),
    );
    EntityId(outcome.objects[0].0)
}

fn point(controller: &mut HostController, at: [f64; 2]) -> EntityId {
    let outcome = execute(
        controller,
        CommandId::CreatePoint,
        CommandPayload::Points(vec![Point3 {
            x: at[0],
            y: at[1],
            z: 0.0,
        }]),
    );
    EntityId(outcome.objects[0].0)
}

fn line_of(controller: &HostController, id: EntityId) -> ([f64; 2], [f64; 2]) {
    let drawing = controller.drawing().expect("drawing");
    let entity = drawing.entity(id).expect("line");
    match &entity.geometry {
        cad_domain::SemanticGeometry::Line { start, end } => ([start.x, start.y], [end.x, end.y]),
        other => panic!("not a LINE: {other:?}"),
    }
}

fn radial_of(controller: &HostController, id: EntityId) -> ([f64; 2], f64) {
    let drawing = controller.drawing().expect("drawing");
    let entity = drawing.entity(id).expect("radial");
    match &entity.geometry {
        cad_domain::SemanticGeometry::Circle { center, radius, .. }
        | cad_domain::SemanticGeometry::Arc { center, radius, .. } => {
            ([center.x, center.y], *radius)
        }
        other => panic!("not a CIRCLE/ARC: {other:?}"),
    }
}

fn arc_span(controller: &HostController, id: EntityId) -> (f64, f64) {
    let drawing = controller.drawing().expect("drawing");
    let entity = drawing.entity(id).expect("arc");
    match &entity.geometry {
        cad_domain::SemanticGeometry::Arc { start, sweep, .. } => (*start, *sweep),
        other => panic!("not an ARC: {other:?}"),
    }
}

fn undo_depth(controller: &HostController) -> usize {
    controller
        .application
        .history
        .get(&controller.document_id)
        .map(|history| history.undo_depth())
        .unwrap_or(0)
}

fn symmetric_once(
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
            payload: CommandPayload::SketchConstraint(SketchConstraint::Symmetric),
        },
    )
}

fn symmetric_error(controller: &mut HostController, ids: &[EntityId]) -> cad_domain::CadError {
    select(controller, ids);
    symmetric_once(controller).expect_err("the symmetric selection or solve is refused")
}

/// The two radial centers are reflections about the axis and the radii match:
/// the midpoint lies on the axis (`mid` on the line) and the center-to-center
/// segment is perpendicular to it.
fn assert_radials_mirrored(
    controller: &HostController,
    first: EntityId,
    second: EntityId,
    axis: EntityId,
) {
    let (axis_start, axis_end) = line_of(controller, axis);
    let ux = axis_end[0] - axis_start[0];
    let uy = axis_end[1] - axis_start[1];
    let length = ux.hypot(uy);
    let u = [ux / length, uy / length];
    let (first_center, first_radius) = radial_of(controller, first);
    let (second_center, second_radius) = radial_of(controller, second);
    let mid = [
        (first_center[0] + second_center[0]) * 0.5,
        (first_center[1] + second_center[1]) * 0.5,
    ];
    let cross = u[0] * (mid[1] - axis_start[1]) - u[1] * (mid[0] - axis_start[0]);
    close(cross, 0.0);
    let dot =
        u[0] * (second_center[0] - first_center[0]) + u[1] * (second_center[1] - first_center[1]);
    close(dot, 0.0);
    close(first_radius, second_radius);
}

#[test]
pub(crate) fn symmetric_radials_pair_two_circles_about_the_axis_and_persist() {
    let mut source = controller();
    let first = circle(&mut source, [2.0, 3.0], [4.0, 3.0]);
    let second = circle(&mut source, [12.0, 6.0], [16.0, 6.0]);
    let axis = line(&mut source, [5.0, 0.0], [5.0, 10.0]);
    let first_before = radial_of(&source, first);
    let second_before = radial_of(&source, second);
    let axis_before = line_of(&source, axis);

    // Selection order: the first two CIRCLEs are mirrored, the third entity is
    // the axis LINE; the row keeps that order.
    select(&mut source, &[first, second, axis]);
    let before_undo = undo_depth(&source);
    constrain(&mut source, SketchConstraint::Symmetric);

    assert_eq!(source.session.constraint_relations.len(), 1);
    let relation = &source.session.constraint_relations[0];
    assert_eq!(relation.kind, SketchConstraint::Symmetric);
    assert_eq!(relation.entities, vec![first, second, axis]);
    assert_eq!(relation.value, None);
    assert!(relation.fixed.is_empty());
    assert_radials_mirrored(&source, first, second, axis);
    assert_eq!(
        undo_depth(&source),
        before_undo + 1,
        "one transaction / one undo step"
    );
    assert!(
        radial_of(&source, first) != first_before || radial_of(&source, second) != second_before,
        "the solve writes the solved center/radius back"
    );

    let snapshot = source.snapshot_document().expect("snapshot");
    let rows = snapshot
        .tables
        .get(cad_db::TableKind::Constraints)
        .expect("constraint table");
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0]["kind"], "symmetric");
    assert_eq!(
        rows[0]["entities"],
        serde_json::json!([first.0, second.0, axis.0])
    );
    assert!(rows[0].get("value").is_none());
    assert!(rows[0].get("fixed").is_none());

    let mut reopened = controller();
    reopened
        .install_snapshot(
            &snapshot,
            PersistenceState::untitled(),
            Some("symmetric-radials".into()),
        )
        .expect("install");
    assert_eq!(reopened.session.constraint_relations.len(), 1);
    assert_eq!(
        reopened.session.constraint_relations[0].kind,
        SketchConstraint::Symmetric
    );
    assert_eq!(
        reopened.session.constraint_relations[0].entities,
        vec![first, second, axis]
    );
    assert_radials_mirrored(&reopened, first, second, axis);

    execute(&mut source, CommandId::Undo, CommandPayload::None);
    assert_eq!(radial_of(&source, first), first_before);
    assert_eq!(radial_of(&source, second), second_before);
    assert_eq!(line_of(&source, axis), axis_before);
}

#[test]
pub(crate) fn symmetric_radials_mirror_a_fixed_circle_about_a_fixed_axis() {
    let mut source = controller();
    let first = circle(&mut source, [2.0, 3.0], [4.0, 3.0]);
    let second = circle(&mut source, [12.0, 6.0], [16.0, 6.0]);
    let axis = line(&mut source, [5.0, 0.0], [5.0, 10.0]);
    select(&mut source, &[first]);
    constrain(&mut source, SketchConstraint::Fix);
    select(&mut source, &[axis]);
    constrain(&mut source, SketchConstraint::Fix);

    select(&mut source, &[first, second, axis]);
    constrain(&mut source, SketchConstraint::Symmetric);
    assert_eq!(source.session.constraint_relations.len(), 3);
    let symmetric = source
        .session
        .constraint_relations
        .iter()
        .find(|relation| relation.kind == SketchConstraint::Symmetric)
        .expect("symmetric relation");
    assert_eq!(symmetric.entities, vec![first, second, axis]);

    // The fixed CIRCLE and axis stay put, so the mirrored CIRCLE lands on the
    // exact mirror center (8, 3) and copies the fixed radius 2.
    let (first_center, first_radius) = radial_of(&source, first);
    close(first_center[0], 2.0);
    close(first_center[1], 3.0);
    close(first_radius, 2.0);
    let (axis_start, axis_end) = line_of(&source, axis);
    close(axis_start[0], 5.0);
    close(axis_start[1], 0.0);
    close(axis_end[0], 5.0);
    close(axis_end[1], 10.0);
    let (center, radius) = radial_of(&source, second);
    close(center[0], 8.0);
    close(center[1], 3.0);
    close(radius, 2.0);
    assert_radials_mirrored(&source, first, second, axis);
}

#[test]
pub(crate) fn symmetric_radials_accept_circle_arc_and_arc_pairings_preserving_spans() {
    // CIRCLE + ARC about x = 5.
    let mut source = controller();
    let circle_id = circle(&mut source, [2.0, 3.0], [4.0, 3.0]);
    // Three points on the circle centered at (12, 6) with radius 4.
    let arc_id = arc(&mut source, [8.0, 6.0], [12.0, 10.0], [16.0, 6.0]);
    let axis = line(&mut source, [5.0, 0.0], [5.0, 10.0]);
    let span_before = arc_span(&source, arc_id);
    select(&mut source, &[circle_id, arc_id, axis]);
    constrain(&mut source, SketchConstraint::Symmetric);
    assert_eq!(source.session.constraint_relations.len(), 1);
    assert_eq!(
        source.session.constraint_relations[0].entities,
        vec![circle_id, arc_id, axis]
    );
    assert_radials_mirrored(&source, circle_id, arc_id, axis);
    assert_eq!(
        arc_span(&source, arc_id),
        span_before,
        "the ARC start/sweep are untouched by the solve"
    );

    // ARC + ARC about x = 5.
    let mut source = controller();
    let first_arc = arc(&mut source, [0.0, 3.0], [2.0, 5.0], [4.0, 3.0]);
    let second_arc = arc(&mut source, [8.0, 6.0], [12.0, 10.0], [16.0, 6.0]);
    let axis = line(&mut source, [5.0, 0.0], [5.0, 10.0]);
    let first_span = arc_span(&source, first_arc);
    let second_span = arc_span(&source, second_arc);
    select(&mut source, &[first_arc, second_arc, axis]);
    constrain(&mut source, SketchConstraint::Symmetric);
    assert_eq!(source.session.constraint_relations.len(), 1);
    assert_eq!(
        source.session.constraint_relations[0].entities,
        vec![first_arc, second_arc, axis]
    );
    assert_radials_mirrored(&source, first_arc, second_arc, axis);
    assert_eq!(arc_span(&source, first_arc), first_span);
    assert_eq!(arc_span(&source, second_arc), second_span);
}

#[test]
pub(crate) fn symmetric_radials_keep_selection_order_and_are_idempotent() {
    let mut source = controller();
    let first = circle(&mut source, [2.0, 3.0], [4.0, 3.0]);
    let second = circle(&mut source, [12.0, 6.0], [16.0, 6.0]);
    let axis = line(&mut source, [5.0, 0.0], [5.0, 10.0]);

    // The mirrored circles are selected in the opposite order: the row keeps it.
    select(&mut source, &[second, first, axis]);
    constrain(&mut source, SketchConstraint::Symmetric);
    assert_eq!(source.session.constraint_relations.len(), 1);
    assert_eq!(
        source.session.constraint_relations[0].entities,
        vec![second, first, axis]
    );

    // The same pair in the other order is the same relation: no second row is
    // added and the stored order is unchanged.
    select(&mut source, &[first, second, axis]);
    constrain(&mut source, SketchConstraint::Symmetric);
    assert_eq!(
        source.session.constraint_relations.len(),
        1,
        "two mirrored CIRCLEs and their axis are one relation"
    );
    assert_eq!(
        source.session.constraint_relations[0].entities,
        vec![second, first, axis]
    );
    assert_radials_mirrored(&source, first, second, axis);
}

#[test]
pub(crate) fn symmetric_radials_refuse_wrong_selections_by_name() {
    let mut source = controller();
    let first = circle(&mut source, [2.0, 3.0], [4.0, 3.0]);
    let second = circle(&mut source, [12.0, 6.0], [16.0, 6.0]);
    let third = circle(&mut source, [20.0, 6.0], [22.0, 6.0]);
    let first_line = line(&mut source, [0.0, 0.0], [2.0, 0.0]);
    let second_line = line(&mut source, [0.0, 3.0], [2.0, 3.0]);
    let axis = line(&mut source, [5.0, 0.0], [5.0, 10.0]);
    let first_point = point(&mut source, [1.0, 1.0]);
    let before_undo = undo_depth(&source);

    for (ids, expected) in [
        (vec![], "constraint.selection_required"),
        (vec![first, second], "constraint.symmetric_entities"),
        (
            vec![first, first_point, axis],
            "constraint.symmetric_entities",
        ),
        (
            vec![first, first_line, axis],
            "constraint.symmetric_entities",
        ),
        (vec![first, second, third], "constraint.symmetric_entities"),
        (
            vec![first, second, axis, first_point],
            "constraint.symmetric_entities",
        ),
        (vec![first, first, axis], "constraint.symmetric_entities"),
        (
            vec![first_line, second_line, first],
            "constraint.symmetric_entities",
        ),
        (
            vec![first_line, second_line, first_point],
            "constraint.symmetric_entities",
        ),
        (vec![axis, first, second], "constraint.symmetric_entities"),
        (vec![first, axis, second], "constraint.symmetric_entities"),
    ] {
        let error = symmetric_error(&mut source, &ids);
        let text = format!("{error:?}");
        assert!(text.contains(expected), "SYMMETRIC {expected}: {text}");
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
        entity: first,
        instance: InstancePath::default(),
        sub_element: None,
    }]);
    let error = symmetric_once(&mut source).expect_err("a foreign reference is refused");
    let text = format!("{error:?}");
    assert!(text.contains("constraint.foreign_document"), "{text}");

    // A sub-element reference is refused by name.
    source.session.selection = SelectionSet::from_refs(vec![SelectionRef {
        document,
        entity: first,
        instance: InstancePath::default(),
        sub_element: Some(cad_domain::SubElementId {
            source_key: "edge:1".into(),
            topology_revision: cad_domain::Revision(0),
        }),
    }]);
    let error = symmetric_once(&mut source).expect_err("a sub-element reference is refused");
    let text = format!("{error:?}");
    assert!(text.contains("constraint.not_addressable"), "{text}");
    assert!(source.session.constraint_relations.is_empty());
    assert_eq!(undo_depth(&source), before_undo);
}

#[test]
pub(crate) fn symmetric_radials_conflict_leaves_geometry_and_relations_untouched() {
    let mut source = controller();
    let first = circle(&mut source, [2.0, 3.0], [4.0, 3.0]);
    let second = circle(&mut source, [12.0, 6.0], [16.0, 6.0]);
    let axis = line(&mut source, [5.0, 0.0], [5.0, 10.0]);
    for id in [first, axis, second] {
        select(&mut source, &[id]);
        constrain(&mut source, SketchConstraint::Fix);
    }
    let relations_before = source.session.constraint_relations.clone();
    let first_before = radial_of(&source, first);
    let second_before = radial_of(&source, second);
    let axis_before = line_of(&source, axis);
    let undo_before = undo_depth(&source);

    let error = symmetric_error(&mut source, &[first, second, axis]);
    let text = format!("{error:?}");
    assert!(
        text.contains("constraint.conflict"),
        "three pinned circles/axis that cannot mirror are a conflict: {text}"
    );
    assert_eq!(
        source.session.constraint_relations, relations_before,
        "the conflicting relation is not kept"
    );
    assert_eq!(radial_of(&source, first), first_before);
    assert_eq!(radial_of(&source, second), second_before);
    assert_eq!(line_of(&source, axis), axis_before);
    assert_eq!(undo_depth(&source), undo_before);
}

#[test]
pub(crate) fn symmetric_radials_are_refused_in_viewer_mode_without_writing() {
    let mut source = controller();
    let first = circle(&mut source, [2.0, 3.0], [4.0, 3.0]);
    let second = circle(&mut source, [12.0, 6.0], [16.0, 6.0]);
    let axis = line(&mut source, [5.0, 0.0], [5.0, 10.0]);
    let first_before = radial_of(&source, first);
    let second_before = radial_of(&source, second);
    let axis_before = line_of(&source, axis);
    source
        .session
        .switch_mode(cad_app::AppMode::Viewer)
        .expect("viewer");

    let error = symmetric_error(&mut source, &[first, second, axis]);
    assert!(
        matches!(error, cad_domain::CadError::PermissionDenied),
        "{error:?}"
    );
    assert!(source.session.constraint_relations.is_empty());
    assert_eq!(radial_of(&source, first), first_before);
    assert_eq!(radial_of(&source, second), second_before);
    assert_eq!(line_of(&source, axis), axis_before);
}

#[test]
pub(crate) fn delconstraint_drops_symmetric_radials_and_frees_the_radials() {
    let mut source = controller();
    let first = circle(&mut source, [2.0, 3.0], [4.0, 3.0]);
    let second = circle(&mut source, [12.0, 6.0], [16.0, 6.0]);
    let axis = line(&mut source, [5.0, 0.0], [5.0, 10.0]);
    select(&mut source, &[first, second, axis]);
    constrain(&mut source, SketchConstraint::Symmetric);
    let first_before = radial_of(&source, first);
    let second_before = radial_of(&source, second);
    let axis_before = line_of(&source, axis);
    let undo_before = undo_depth(&source);

    select(&mut source, &[second]);
    execute(
        &mut source,
        CommandId::Extended(ExtendedCommandId::DelConstraint),
        CommandPayload::None,
    );
    assert!(source.session.constraint_relations.is_empty());
    assert_eq!(radial_of(&source, first), first_before);
    assert_eq!(radial_of(&source, second), second_before);
    assert_eq!(line_of(&source, axis), axis_before);
    assert_eq!(undo_depth(&source), undo_before);
    let snapshot = source.snapshot_document().expect("snapshot");
    assert!(
        snapshot
            .tables
            .get(cad_db::TableKind::Constraints)
            .is_none(),
        "a deleted symmetric-radials relation leaves no table behind"
    );
}
