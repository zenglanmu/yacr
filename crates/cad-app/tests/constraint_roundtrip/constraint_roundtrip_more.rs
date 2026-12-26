#![allow(unused_imports, unused_macros)]
use super::*;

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

fn point_of(controller: &HostController, id: EntityId) -> [f64; 2] {
    let drawing = controller.drawing().expect("drawing");
    let entity = drawing.entity(id).expect("point");
    match &entity.geometry {
        cad_domain::SemanticGeometry::Point(position) => [position.x, position.y],
        other => panic!("not a POINT: {other:?}"),
    }
}

fn line_of(controller: &HostController, id: EntityId) -> ([f64; 2], [f64; 2]) {
    let drawing = controller.drawing().expect("drawing");
    let entity = drawing.entity(id).expect("line");
    match &entity.geometry {
        cad_domain::SemanticGeometry::Line { start, end } => ([start.x, start.y], [end.x, end.y]),
        other => panic!("not a LINE: {other:?}"),
    }
}

fn close(actual: f64, expected: f64) {
    assert!(
        (actual - expected).abs() < 1e-5,
        "{actual} != {expected} (within 1e-5)"
    );
}

/// Signed distance of `at` from the infinite line start -> end, positive on
/// the left of the segment.
fn signed_distance(line: ([f64; 2], [f64; 2]), at: [f64; 2]) -> f64 {
    let (start, end) = line;
    let ux = end[0] - start[0];
    let uy = end[1] - start[1];
    (ux * (at[1] - start[1]) - uy * (at[0] - start[0])) / ux.hypot(uy)
}

/// Reflection of `source` about the infinite line through `a` and `b`.
fn reflect(source: [f64; 2], a: [f64; 2], b: [f64; 2]) -> [f64; 2] {
    let ux = b[0] - a[0];
    let uy = b[1] - a[1];
    let length = ux.hypot(uy);
    let u = [ux / length, uy / length];
    let wx = source[0] - a[0];
    let wy = source[1] - a[1];
    let along = wx * u[0] + wy * u[1];
    [
        a[0] + 2.0 * along * u[0] - wx,
        a[1] + 2.0 * along * u[1] - wy,
    ]
}

fn assert_point_is_line_midpoint(
    controller: &HostController,
    point_id: EntityId,
    line_id: EntityId,
) {
    let point = point_of(controller, point_id);
    let (start, end) = line_of(controller, line_id);
    close(point[0], (start[0] + end[0]) * 0.5);
    close(point[1], (start[1] + end[1]) * 0.5);
}

fn assert_mirrored(controller: &HostController, first: EntityId, second: EntityId, axis: EntityId) {
    let (start, end) = line_of(controller, axis);
    let first_at = point_of(controller, first);
    let second_at = point_of(controller, second);
    let mirrored = reflect(first_at, start, end);
    close(mirrored[0], second_at[0]);
    close(mirrored[1], second_at[1]);
    // The pair keeps equal-and-opposite signed distances from the axis.
    close(
        signed_distance((start, end), first_at),
        -signed_distance((start, end), second_at),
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

fn midpoint_error(controller: &mut HostController, ids: &[EntityId]) -> cad_domain::CadError {
    select(controller, ids);
    let document = controller.document_id;
    let viewport = controller.viewport_id;
    controller
        .application
        .execute(
            &mut controller.session,
            Command {
                schema_version: 1,
                id: CommandId::Extended(ExtendedCommandId::GeomConstraint),
                document,
                viewport,
                payload: CommandPayload::SketchConstraint(SketchConstraint::Midpoint),
            },
        )
        .expect_err("the midpoint selection or solve is refused")
}

fn symmetric_error(controller: &mut HostController, ids: &[EntityId]) -> cad_domain::CadError {
    select(controller, ids);
    let document = controller.document_id;
    let viewport = controller.viewport_id;
    controller
        .application
        .execute(
            &mut controller.session,
            Command {
                schema_version: 1,
                id: CommandId::Extended(ExtendedCommandId::GeomConstraint),
                document,
                viewport,
                payload: CommandPayload::SketchConstraint(SketchConstraint::Symmetric),
            },
        )
        .expect_err("the symmetric selection or solve is refused")
}

fn dim(controller: &mut HostController, ids: &[EntityId], kind: SketchDimensionKind, value: f64) {
    select(controller, ids);
    execute(
        controller,
        CommandId::Extended(ExtendedCommandId::DimConstraint),
        CommandPayload::SketchDimension(kind, value),
    );
}

#[test]
pub(crate) fn midpoint_drives_the_point_to_the_line_midpoint_and_persists() {
    let mut source = controller();
    let line_id = line(&mut source, [0.0, 0.0], [10.0, 0.0]);
    let point_id = point(&mut source, [5.0, 5.0]);
    // Line first: the stored row is still normalized point-first.
    select(&mut source, &[line_id, point_id]);
    let before_undo = undo_depth(&source);
    constrain(&mut source, SketchConstraint::Midpoint);

    assert_eq!(source.session.constraint_relations.len(), 1);
    let relation = &source.session.constraint_relations[0];
    assert_eq!(relation.kind, SketchConstraint::Midpoint);
    assert_eq!(relation.entities, vec![point_id, line_id]);
    assert_eq!(relation.value, None);
    assert_point_is_line_midpoint(&source, point_id, line_id);
    assert_eq!(
        undo_depth(&source),
        before_undo + 1,
        "one transaction / one undo step"
    );

    let snapshot = source.snapshot_document().expect("snapshot");
    let rows = snapshot
        .tables
        .get(cad_db::TableKind::Constraints)
        .expect("constraint table");
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0]["kind"], "midpoint");
    assert_eq!(rows[0]["entities"].as_array().map(Vec::len), Some(2));
    assert!(rows[0].get("value").is_none());

    let mut reopened = controller();
    reopened
        .install_snapshot(
            &snapshot,
            PersistenceState::untitled(),
            Some("midpoint".into()),
        )
        .expect("install");
    assert_eq!(reopened.session.constraint_relations.len(), 1);
    assert_eq!(
        reopened.session.constraint_relations[0].kind,
        SketchConstraint::Midpoint
    );
    assert_eq!(
        reopened.session.constraint_relations[0].entities,
        vec![point_id, line_id]
    );
    assert_point_is_line_midpoint(&reopened, point_id, line_id);

    // Undo restores the geometry (the relation list is not part of the
    // drawing undo record, so it stays session-only).
    execute(&mut source, CommandId::Undo, CommandPayload::None);
    let (start, end) = line_of(&source, line_id);
    assert!(start[0].abs() < 1e-9 && start[1].abs() < 1e-9, "{start:?}");
    assert!(
        (end[0] - 10.0).abs() < 1e-9 && end[1].abs() < 1e-9,
        "{end:?}"
    );
    let restored = point_of(&source, point_id);
    assert!((restored[0] - 5.0).abs() < 1e-9, "{restored:?}");
    assert!((restored[1] - 5.0).abs() < 1e-9, "{restored:?}");
}

#[test]
pub(crate) fn midpoint_lands_on_a_pinned_line_at_the_line_midpoint() {
    let mut source = controller();
    let line_id = line(&mut source, [0.0, 0.0], [10.0, 0.0]);
    let point_id = point(&mut source, [5.0, 5.0]);
    dim(
        &mut source,
        &[line_id],
        SketchDimensionKind::CoordinateX,
        0.0,
    );
    dim(
        &mut source,
        &[line_id],
        SketchDimensionKind::CoordinateY,
        0.0,
    );
    dim(
        &mut source,
        &[line_id],
        SketchDimensionKind::CoordinateXEnd,
        10.0,
    );
    dim(
        &mut source,
        &[line_id],
        SketchDimensionKind::CoordinateYEnd,
        0.0,
    );

    select(&mut source, &[point_id, line_id]);
    constrain(&mut source, SketchConstraint::Midpoint);

    let at = point_of(&source, point_id);
    close(at[0], 5.0);
    close(at[1], 0.0);
    let (start, end) = line_of(&source, line_id);
    assert!(start[0].abs() < 1e-6 && start[1].abs() < 1e-6, "{start:?}");
    assert!(
        (end[0] - 10.0).abs() < 1e-6 && end[1].abs() < 1e-6,
        "{end:?}"
    );
    let midpoint = source
        .session
        .constraint_relations
        .iter()
        .find(|relation| relation.kind == SketchConstraint::Midpoint)
        .expect("midpoint relation");
    assert_eq!(midpoint.entities, vec![point_id, line_id]);
}

#[test]
pub(crate) fn symmetric_pairs_two_points_about_the_line_axis_and_persists() {
    let mut source = controller();
    let line_id = line(&mut source, [0.0, 0.0], [10.0, 0.0]);
    let first = point(&mut source, [2.0, 3.0]);
    let second = point(&mut source, [8.0, 1.0]);
    let (axis_start, axis_end) = line_of(&source, line_id);
    let first_before = point_of(&source, first);
    let second_before = point_of(&source, second);

    // Axis selected first: the stored row keeps the point order and puts the
    // axis last.
    select(&mut source, &[line_id, first, second]);
    let before_undo = undo_depth(&source);
    constrain(&mut source, SketchConstraint::Symmetric);

    assert_eq!(source.session.constraint_relations.len(), 1);
    let relation = &source.session.constraint_relations[0];
    assert_eq!(relation.kind, SketchConstraint::Symmetric);
    assert_eq!(relation.entities, vec![first, second, line_id]);
    assert_eq!(relation.value, None);
    assert_mirrored(&source, first, second, line_id);
    assert_eq!(
        undo_depth(&source),
        before_undo + 1,
        "one transaction / one undo step"
    );

    let snapshot = source.snapshot_document().expect("snapshot");
    let rows = snapshot
        .tables
        .get(cad_db::TableKind::Constraints)
        .expect("constraint table");
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0]["kind"], "symmetric");
    assert_eq!(rows[0]["entities"].as_array().map(Vec::len), Some(3));
    assert!(rows[0].get("value").is_none());

    let mut reopened = controller();
    reopened
        .install_snapshot(
            &snapshot,
            PersistenceState::untitled(),
            Some("symmetric".into()),
        )
        .expect("install");
    assert_eq!(reopened.session.constraint_relations.len(), 1);
    assert_eq!(
        reopened.session.constraint_relations[0].kind,
        SketchConstraint::Symmetric
    );
    assert_eq!(
        reopened.session.constraint_relations[0].entities,
        vec![first, second, line_id]
    );
    assert_mirrored(&reopened, first, second, line_id);

    execute(&mut source, CommandId::Undo, CommandPayload::None);
    assert_eq!(line_of(&source, line_id), (axis_start, axis_end));
    assert_eq!(point_of(&source, first), first_before);
    assert_eq!(point_of(&source, second), second_before);
}

#[test]
pub(crate) fn symmetric_keeps_the_point_order_and_is_idempotent_for_the_same_pair() {
    let mut source = controller();
    let line_id = line(&mut source, [0.0, 0.0], [10.0, 0.0]);
    let first = point(&mut source, [2.0, 3.0]);
    let second = point(&mut source, [8.0, 1.0]);

    // Points selected in the opposite order: the row keeps that order.
    select(&mut source, &[second, line_id, first]);
    constrain(&mut source, SketchConstraint::Symmetric);
    assert_eq!(source.session.constraint_relations.len(), 1);
    assert_eq!(
        source.session.constraint_relations[0].entities,
        vec![second, first, line_id]
    );

    // The same pair in the other point order is the same relation: no second
    // row is added and the stored order is unchanged.
    select(&mut source, &[first, second, line_id]);
    constrain(&mut source, SketchConstraint::Symmetric);
    assert_eq!(
        source.session.constraint_relations.len(),
        1,
        "a symmetric pair and its axis are one relation"
    );
    assert_eq!(
        source.session.constraint_relations[0].entities,
        vec![second, first, line_id]
    );
    assert_mirrored(&source, first, second, line_id);
}

#[test]
pub(crate) fn midpoint_and_symmetric_refuse_wrong_selections_by_name() {
    let mut source = controller();
    let first_line = line(&mut source, [0.0, 0.0], [2.0, 0.0]);
    let second_line = line(&mut source, [0.0, 3.0], [2.0, 3.0]);
    let circle_id = execute(
        &mut source,
        CommandId::CreateCircle,
        CommandPayload::Points(vec![
            Point3 {
                x: 5.0,
                y: 5.0,
                z: 0.0,
            },
            Point3 {
                x: 7.0,
                y: 5.0,
                z: 0.0,
            },
        ]),
    )
    .objects[0]
        .0;
    let circle_id = EntityId(circle_id);
    let first_point = point(&mut source, [1.0, 1.0]);
    let second_point = point(&mut source, [2.0, 2.0]);
    let before_undo = undo_depth(&source);

    for (ids, expected) in [
        (vec![], "constraint.selection_required"),
        (vec![first_line], "constraint.midpoint_entities"),
        (
            vec![first_line, second_line],
            "constraint.midpoint_entities",
        ),
        (
            vec![first_point, second_point],
            "constraint.midpoint_entities",
        ),
        (vec![first_line, circle_id], "constraint.midpoint_entities"),
        (
            vec![first_point, second_point, first_line],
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

    for (ids, expected) in [
        (vec![], "constraint.selection_required"),
        (
            vec![first_point, second_point],
            "constraint.symmetric_entities",
        ),
        (
            vec![first_point, first_line, second_line],
            "constraint.symmetric_entities",
        ),
        (
            vec![first_line, second_line, first_point],
            "constraint.symmetric_entities",
        ),
        (
            vec![first_point, second_point, circle_id],
            "constraint.symmetric_entities",
        ),
        (
            vec![first_point, second_point, first_line, second_line],
            "constraint.symmetric_entities",
        ),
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
}

#[test]
pub(crate) fn midpoint_and_symmetric_are_refused_in_viewer_mode_without_writing() {
    let mut source = controller();
    let line_id = line(&mut source, [0.0, 0.0], [10.0, 0.0]);
    let first = point(&mut source, [5.0, 5.0]);
    let second = point(&mut source, [2.0, 3.0]);
    let line_before = line_of(&source, line_id);
    let first_before = point_of(&source, first);
    let second_before = point_of(&source, second);
    source
        .session
        .switch_mode(cad_app::AppMode::Viewer)
        .expect("viewer");

    let error = midpoint_error(&mut source, &[first, line_id]);
    assert!(
        matches!(error, cad_domain::CadError::PermissionDenied),
        "{error:?}"
    );
    let error = symmetric_error(&mut source, &[first, second, line_id]);
    assert!(
        matches!(error, cad_domain::CadError::PermissionDenied),
        "{error:?}"
    );
    assert!(source.session.constraint_relations.is_empty());
    assert_eq!(line_of(&source, line_id), line_before);
    assert_eq!(point_of(&source, first), first_before);
    assert_eq!(point_of(&source, second), second_before);
}

#[test]
pub(crate) fn delconstraint_drops_midpoint_and_symmetric_relations_without_moving_geometry() {
    // MIDPOINT: deleting the line drops the relation; the solved geometry is
    // kept.
    let mut midpoint = controller();
    let line_id = line(&mut midpoint, [0.0, 0.0], [10.0, 0.0]);
    let point_id = point(&mut midpoint, [5.0, 5.0]);
    select(&mut midpoint, &[point_id, line_id]);
    constrain(&mut midpoint, SketchConstraint::Midpoint);
    let line_before = line_of(&midpoint, line_id);
    let point_before = point_of(&midpoint, point_id);
    let undo_before = undo_depth(&midpoint);
    select(&mut midpoint, &[line_id]);
    execute(
        &mut midpoint,
        CommandId::Extended(ExtendedCommandId::DelConstraint),
        CommandPayload::None,
    );
    assert!(midpoint.session.constraint_relations.is_empty());
    assert_eq!(line_of(&midpoint, line_id), line_before);
    assert_eq!(point_of(&midpoint, point_id), point_before);
    assert_eq!(undo_depth(&midpoint), undo_before);
    let snapshot = midpoint.snapshot_document().expect("snapshot");
    assert!(
        snapshot
            .tables
            .get(cad_db::TableKind::Constraints)
            .is_none(),
        "a deleted midpoint leaves no table behind"
    );

    // SYMMETRIC: deleting either point drops the relation.
    let mut symmetric = controller();
    let axis = line(&mut symmetric, [0.0, 0.0], [10.0, 0.0]);
    let first = point(&mut symmetric, [2.0, 3.0]);
    let second = point(&mut symmetric, [8.0, 1.0]);
    select(&mut symmetric, &[first, second, axis]);
    constrain(&mut symmetric, SketchConstraint::Symmetric);
    let axis_before = line_of(&symmetric, axis);
    let first_before = point_of(&symmetric, first);
    let second_before = point_of(&symmetric, second);
    let undo_before = undo_depth(&symmetric);
    select(&mut symmetric, &[first]);
    execute(
        &mut symmetric,
        CommandId::Extended(ExtendedCommandId::DelConstraint),
        CommandPayload::None,
    );
    assert!(symmetric.session.constraint_relations.is_empty());
    assert_eq!(line_of(&symmetric, axis), axis_before);
    assert_eq!(point_of(&symmetric, first), first_before);
    assert_eq!(point_of(&symmetric, second), second_before);
    assert_eq!(undo_depth(&symmetric), undo_before);
    let snapshot = symmetric.snapshot_document().expect("snapshot");
    assert!(
        snapshot
            .tables
            .get(cad_db::TableKind::Constraints)
            .is_none(),
        "a deleted symmetric relation leaves no table behind"
    );
}

#[test]
pub(crate) fn midpoint_conflict_leaves_geometry_and_relations_untouched() {
    let mut source = controller();
    let first_line = line(&mut source, [0.0, 0.0], [10.0, 0.0]);
    let second_line = line(&mut source, [0.0, 3.0], [10.0, 3.0]);
    let hub = point(&mut source, [5.0, 0.0]);

    // Pin the hub's height and the second line's height so the two midpoint
    // relations have no common point: line2 wants the midpoint at y = 3 while
    // the hub is pinned to y = 0.
    dim(
        &mut source,
        &[hub],
        SketchDimensionKind::CoordinateYPoint,
        0.0,
    );
    dim(
        &mut source,
        &[second_line],
        SketchDimensionKind::CoordinateY,
        3.0,
    );
    dim(
        &mut source,
        &[second_line],
        SketchDimensionKind::CoordinateYEnd,
        3.0,
    );
    select(&mut source, &[hub, first_line]);
    constrain(&mut source, SketchConstraint::Midpoint);

    let relations_before = source.session.constraint_relations.clone();
    let hub_before = point_of(&source, hub);
    let first_before = line_of(&source, first_line);
    let second_before = line_of(&source, second_line);
    let undo_before = undo_depth(&source);

    let error = midpoint_error(&mut source, &[hub, second_line]);
    let text = format!("{error:?}");
    assert!(
        text.contains("constraint.conflict"),
        "a pinned contradictory midpoint pair is a conflict: {text}"
    );
    assert_eq!(
        source.session.constraint_relations, relations_before,
        "the conflicting relation is not kept"
    );
    assert_eq!(
        point_of(&source, hub),
        hub_before,
        "the geometry is unchanged"
    );
    assert_eq!(
        line_of(&source, first_line),
        first_before,
        "the geometry is unchanged"
    );
    assert_eq!(
        line_of(&source, second_line),
        second_before,
        "the geometry is unchanged"
    );
    assert_eq!(
        undo_depth(&source),
        undo_before,
        "no transaction is written"
    );
}

#[test]
pub(crate) fn symmetric_conflict_leaves_geometry_and_relations_untouched() {
    let mut source = controller();
    let first_line = line(&mut source, [0.0, 0.0], [10.0, 0.0]);
    let second_line = line(&mut source, [0.0, 3.0], [10.0, 3.0]);
    let first = point(&mut source, [2.0, 3.0]);
    let second = point(&mut source, [2.0, -3.0]);

    // Pin the pair across y = 0, so the first axis is consistent, and pin the
    // second axis at y = 3: a reflection about y = 3 cannot keep the pinned
    // pair where it is.
    dim(
        &mut source,
        &[first],
        SketchDimensionKind::CoordinateYPoint,
        3.0,
    );
    dim(
        &mut source,
        &[second],
        SketchDimensionKind::CoordinateYPoint,
        -3.0,
    );
    dim(
        &mut source,
        &[first],
        SketchDimensionKind::CoordinateXPoint,
        2.0,
    );
    dim(
        &mut source,
        &[second],
        SketchDimensionKind::CoordinateXPoint,
        2.0,
    );
    dim(
        &mut source,
        &[second_line],
        SketchDimensionKind::CoordinateY,
        3.0,
    );
    dim(
        &mut source,
        &[second_line],
        SketchDimensionKind::CoordinateYEnd,
        3.0,
    );
    dim(
        &mut source,
        &[second_line],
        SketchDimensionKind::CoordinateX,
        0.0,
    );
    dim(
        &mut source,
        &[second_line],
        SketchDimensionKind::CoordinateXEnd,
        10.0,
    );
    select(&mut source, &[first, second, first_line]);
    constrain(&mut source, SketchConstraint::Symmetric);

    let relations_before = source.session.constraint_relations.clone();
    let first_before = point_of(&source, first);
    let second_before = point_of(&source, second);
    let undo_before = undo_depth(&source);

    let error = symmetric_error(&mut source, &[first, second, second_line]);
    let text = format!("{error:?}");
    assert!(
        text.contains("constraint.conflict"),
        "a pinned contradictory symmetric pair is a conflict: {text}"
    );
    assert_eq!(
        source.session.constraint_relations, relations_before,
        "the conflicting relation is not kept"
    );
    assert_eq!(
        point_of(&source, first),
        first_before,
        "the geometry is unchanged"
    );
    assert_eq!(
        point_of(&source, second),
        second_before,
        "the geometry is unchanged"
    );
    assert_eq!(
        undo_depth(&source),
        undo_before,
        "no transaction is written"
    );
}
