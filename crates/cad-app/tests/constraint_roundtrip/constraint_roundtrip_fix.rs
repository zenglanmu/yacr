#![allow(unused_imports, unused_macros)]
use super::*;

fn at(value: [f64; 2]) -> Point3 {
    Point3 {
        x: value[0],
        y: value[1],
        z: 0.0,
    }
}

fn point(controller: &mut HostController, position: [f64; 2]) -> EntityId {
    let outcome = execute(
        controller,
        CommandId::CreatePoint,
        CommandPayload::Points(vec![at(position)]),
    );
    EntityId(outcome.objects[0].0)
}

fn circle(controller: &mut HostController, center: [f64; 2], rim: [f64; 2]) -> EntityId {
    let outcome = execute(
        controller,
        CommandId::CreateCircle,
        CommandPayload::Points(vec![at(center), at(rim)]),
    );
    EntityId(outcome.objects[0].0)
}

fn arc(
    controller: &mut HostController,
    first: [f64; 2],
    second: [f64; 2],
    third: [f64; 2],
) -> EntityId {
    let outcome = execute(
        controller,
        CommandId::CreateArc,
        CommandPayload::Points(vec![at(first), at(second), at(third)]),
    );
    EntityId(outcome.objects[0].0)
}

fn polyline(controller: &mut HostController) -> EntityId {
    let outcome = execute(
        controller,
        CommandId::CreatePolyline,
        CommandPayload::Points(vec![at([0.0, 0.0]), at([2.0, 0.0]), at([2.0, 2.0])]),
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

fn point_of(controller: &HostController, id: EntityId) -> [f64; 2] {
    let drawing = controller.drawing().expect("drawing");
    let entity = drawing.entity(id).expect("point");
    match &entity.geometry {
        cad_domain::SemanticGeometry::Point(position) => [position.x, position.y],
        other => panic!("not a POINT: {other:?}"),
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

fn fix_once(controller: &mut HostController) -> cad_domain::CadResult<cad_app::CommandOutcome> {
    let document = controller.document_id;
    let viewport = controller.viewport_id;
    controller.application.execute(
        &mut controller.session,
        Command {
            schema_version: 1,
            id: CommandId::Extended(ExtendedCommandId::GeomConstraint),
            document,
            viewport,
            payload: CommandPayload::SketchConstraint(SketchConstraint::Fix),
        },
    )
}

fn fix_error(controller: &mut HostController, ids: &[EntityId]) -> cad_domain::CadError {
    select(controller, ids);
    fix_once(controller).expect_err("the fix selection or solve is refused")
}

fn dim_error(
    controller: &mut HostController,
    ids: &[EntityId],
    kind: SketchDimensionKind,
    value: f64,
) -> cad_domain::CadError {
    select(controller, ids);
    let document = controller.document_id;
    let viewport = controller.viewport_id;
    controller
        .application
        .execute(
            &mut controller.session,
            Command {
                schema_version: 1,
                id: CommandId::Extended(ExtendedCommandId::DimConstraint),
                document,
                viewport,
                payload: CommandPayload::SketchDimension(kind, value),
            },
        )
        .expect_err("the driving dimension is refused")
}

#[test]
pub(crate) fn fix_line_locks_its_endpoints_and_persists() {
    let mut source = controller();
    let line_id = line(&mut source, [0.0, 0.0], [10.0, 5.0]);
    let before = line_of(&source, line_id);
    let before_undo = undo_depth(&source);
    select(&mut source, &[line_id]);
    constrain(&mut source, SketchConstraint::Fix);

    assert_eq!(source.session.constraint_relations.len(), 1);
    let relation = &source.session.constraint_relations[0];
    assert_eq!(relation.kind, SketchConstraint::Fix);
    assert_eq!(relation.kind.token(), "FIX");
    assert_eq!(relation.entities, vec![line_id]);
    assert_eq!(relation.value, None);
    assert_eq!(relation.fixed, vec![0.0, 0.0, 10.0, 5.0]);
    assert_eq!(line_of(&source, line_id), before, "FIX keeps the geometry");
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
    assert_eq!(rows[0]["kind"], "fix");
    assert_eq!(rows[0]["entities"], serde_json::json!([line_id.0]));
    assert_eq!(rows[0]["fixed"], serde_json::json!([0.0, 0.0, 10.0, 5.0]));
    assert!(rows[0].get("value").is_none());

    let mut reopened = controller();
    reopened
        .install_snapshot(
            &snapshot,
            PersistenceState::untitled(),
            Some("fix-line".into()),
        )
        .expect("install");
    assert_eq!(reopened.session.constraint_relations.len(), 1);
    let loaded = &reopened.session.constraint_relations[0];
    assert_eq!(loaded.kind, SketchConstraint::Fix);
    assert_eq!(loaded.entities, vec![line_id]);
    assert_eq!(loaded.fixed, vec![0.0, 0.0, 10.0, 5.0]);
    assert_eq!(
        line_of(&reopened, line_id),
        before,
        "the reopened geometry stays at the stored fixed target"
    );

    // After the reload the fixed line refuses a conflicting drive without
    // moving or writing anything.
    let relations_before = reopened.session.constraint_relations.clone();
    let undo_before = undo_depth(&reopened);
    let error = dim_error(
        &mut reopened,
        &[line_id],
        SketchDimensionKind::Length,
        20.0,
    );
    let message = format!("{error:?}");
    assert!(
        message.contains("constraint.conflict"),
        "a drive that would move the fixed line conflicts: {message}"
    );
    assert_eq!(reopened.session.constraint_relations, relations_before);
    assert_eq!(line_of(&reopened, line_id), before);
    assert_eq!(undo_depth(&reopened), undo_before);
}

#[test]
pub(crate) fn fix_point_pins_the_point() {
    let mut source = controller();
    let point_id = point(&mut source, [3.0, 4.0]);
    let before_undo = undo_depth(&source);
    select(&mut source, &[point_id]);
    constrain(&mut source, SketchConstraint::Fix);

    assert_eq!(source.session.constraint_relations.len(), 1);
    let relation = &source.session.constraint_relations[0];
    assert_eq!(relation.kind, SketchConstraint::Fix);
    assert_eq!(relation.entities, vec![point_id]);
    assert_eq!(relation.fixed, vec![3.0, 4.0]);
    assert_eq!(relation.value, None);
    assert_eq!(point_of(&source, point_id), [3.0, 4.0]);
    assert_eq!(undo_depth(&source), before_undo + 1);

    let snapshot = source.snapshot_document().expect("snapshot");
    let rows = snapshot
        .tables
        .get(cad_db::TableKind::Constraints)
        .expect("constraint table");
    assert_eq!(rows[0]["kind"], "fix");
    assert_eq!(rows[0]["fixed"], serde_json::json!([3.0, 4.0]));

    let relations_before = source.session.constraint_relations.clone();
    let error = dim_error(
        &mut source,
        &[point_id],
        SketchDimensionKind::CoordinateXPoint,
        9.0,
    );
    let message = format!("{error:?}");
    assert!(
        message.contains("constraint.conflict"),
        "a fixed point refuses a new X drive: {message}"
    );
    assert_eq!(source.session.constraint_relations, relations_before);
    assert_eq!(point_of(&source, point_id), [3.0, 4.0]);
}

#[test]
pub(crate) fn fix_circle_and_arc_pin_center_and_radius() {
    let mut source = controller();
    let circle_id = circle(&mut source, [5.0, 5.0], [7.0, 5.0]);
    select(&mut source, &[circle_id]);
    constrain(&mut source, SketchConstraint::Fix);

    let relation = &source.session.constraint_relations[0];
    assert_eq!(relation.kind, SketchConstraint::Fix);
    assert_eq!(relation.entities, vec![circle_id]);
    assert_eq!(relation.fixed, vec![5.0, 5.0, 2.0]);
    assert_eq!(radial_of(&source, circle_id), ([5.0, 5.0], 2.0));

    let relations_before = source.session.constraint_relations.clone();
    let error = dim_error(
        &mut source,
        &[circle_id],
        SketchDimensionKind::Radius,
        4.0,
    );
    let message = format!("{error:?}");
    assert!(
        message.contains("constraint.conflict"),
        "a fixed circle refuses a radius drive: {message}"
    );
    assert_eq!(source.session.constraint_relations, relations_before);
    assert_eq!(radial_of(&source, circle_id), ([5.0, 5.0], 2.0));

    // An ARC is fixed by the same `[cx, cy, r]` target and keeps its angular
    // span.
    let arc_id = arc(&mut source, [0.0, 0.0], [5.0, 5.0], [10.0, 0.0]);
    let (center, radius) = radial_of(&source, arc_id);
    let span = {
        let drawing = source.drawing().expect("drawing");
        let entity = drawing.entity(arc_id).expect("arc");
        match &entity.geometry {
            cad_domain::SemanticGeometry::Arc { start, sweep, .. } => (*start, *sweep),
            other => panic!("not an ARC: {other:?}"),
        }
    };
    select(&mut source, &[arc_id]);
    constrain(&mut source, SketchConstraint::Fix);
    let arc_relation = source
        .session
        .constraint_relations
        .iter()
        .find(|relation| relation.entities == vec![arc_id])
        .expect("fix relation for the arc");
    assert_eq!(arc_relation.kind, SketchConstraint::Fix);
    assert_eq!(arc_relation.fixed, vec![center[0], center[1], radius]);
    assert_eq!(radial_of(&source, arc_id), (center, radius));
    let after = {
        let drawing = source.drawing().expect("drawing");
        let entity = drawing.entity(arc_id).expect("arc");
        match &entity.geometry {
            cad_domain::SemanticGeometry::Arc { start, sweep, .. } => (*start, *sweep),
            other => panic!("not an ARC: {other:?}"),
        }
    };
    assert_eq!(after, span, "FIX preserves the arc span");
}

#[test]
pub(crate) fn fix_line_then_midpoint_stays_put() {
    let mut source = controller();
    let line_id = line(&mut source, [0.0, 0.0], [10.0, 0.0]);
    let point_id = point(&mut source, [5.0, 5.0]);
    select(&mut source, &[line_id]);
    constrain(&mut source, SketchConstraint::Fix);
    select(&mut source, &[point_id, line_id]);
    constrain(&mut source, SketchConstraint::Midpoint);

    assert_eq!(source.session.constraint_relations.len(), 2);
    let fix = source
        .session
        .constraint_relations
        .iter()
        .find(|relation| relation.kind == SketchConstraint::Fix)
        .expect("fix relation");
    assert_eq!(fix.entities, vec![line_id]);
    assert_eq!(fix.fixed, vec![0.0, 0.0, 10.0, 0.0]);
    let (start, end) = line_of(&source, line_id);
    close(start[0], 0.0);
    close(start[1], 0.0);
    close(end[0], 10.0);
    close(end[1], 0.0);
    let midpoint = point_of(&source, point_id);
    close(midpoint[0], 5.0);
    close(midpoint[1], 0.0);
}

#[test]
pub(crate) fn fix_replaces_the_stored_targets_on_the_same_entity() {
    let mut source = controller();
    let line_id = line(&mut source, [0.0, 0.0], [10.0, 0.0]);
    select(&mut source, &[line_id]);
    constrain(&mut source, SketchConstraint::Fix);
    assert_eq!(
        source.session.constraint_relations[0].fixed,
        vec![0.0, 0.0, 10.0, 0.0]
    );

    let document = source.document_id;
    execute(
        &mut source,
        CommandId::MoveEntities,
        CommandPayload::Move {
            refs: vec![SelectionRef {
                document,
                entity: line_id,
                instance: InstancePath::default(),
                sub_element: None,
            }],
            delta: Point3 {
                x: 2.0,
                y: 3.0,
                z: 0.0,
            },
        },
    );
    assert_eq!(line_of(&source, line_id), ([2.0, 3.0], [12.0, 3.0]));

    // Re-FIXing the moved line replaces the stored target instead of adding a
    // second row.
    select(&mut source, &[line_id]);
    constrain(&mut source, SketchConstraint::Fix);
    assert_eq!(source.session.constraint_relations.len(), 1);
    let relation = &source.session.constraint_relations[0];
    assert_eq!(relation.kind, SketchConstraint::Fix);
    assert_eq!(relation.fixed, vec![2.0, 3.0, 12.0, 3.0]);
    assert_eq!(line_of(&source, line_id), ([2.0, 3.0], [12.0, 3.0]));

    // Repeating the same FIX is idempotent.
    select(&mut source, &[line_id]);
    constrain(&mut source, SketchConstraint::Fix);
    assert_eq!(source.session.constraint_relations.len(), 1);
    assert_eq!(
        source.session.constraint_relations[0].fixed,
        vec![2.0, 3.0, 12.0, 3.0]
    );

    let snapshot = source.snapshot_document().expect("snapshot");
    let rows = snapshot
        .tables
        .get(cad_db::TableKind::Constraints)
        .expect("constraint table");
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0]["fixed"], serde_json::json!([2.0, 3.0, 12.0, 3.0]));
}

#[test]
pub(crate) fn delconstraint_drops_fix_and_unlocks_the_entity() {
    let mut source = controller();
    let line_id = line(&mut source, [0.0, 0.0], [10.0, 0.0]);
    select(&mut source, &[line_id]);
    constrain(&mut source, SketchConstraint::Fix);
    let before = line_of(&source, line_id);
    let undo_before = undo_depth(&source);

    select(&mut source, &[line_id]);
    execute(
        &mut source,
        CommandId::Extended(ExtendedCommandId::DelConstraint),
        CommandPayload::None,
    );
    assert!(source.session.constraint_relations.is_empty());
    assert_eq!(line_of(&source, line_id), before);
    assert_eq!(undo_depth(&source), undo_before);
    let snapshot = source.snapshot_document().expect("snapshot");
    assert!(
        snapshot
            .tables
            .get(cad_db::TableKind::Constraints)
            .is_none(),
        "a deleted fix leaves no constraint table behind"
    );

    // With the relation gone a driving length moves the line again.
    select(&mut source, &[line_id]);
    execute(
        &mut source,
        CommandId::Extended(ExtendedCommandId::DimConstraint),
        CommandPayload::SketchDimension(SketchDimensionKind::Length, 20.0),
    );
    let (start, end) = line_of(&source, line_id);
    close((end[0] - start[0]).hypot(end[1] - start[1]), 20.0);
}

#[test]
pub(crate) fn fix_refuses_wrong_selections_by_name() {
    let mut source = controller();
    let first_line = line(&mut source, [0.0, 0.0], [2.0, 0.0]);
    let second_line = line(&mut source, [0.0, 3.0], [2.0, 3.0]);
    let circle_id = circle(&mut source, [5.0, 5.0], [7.0, 5.0]);
    let polyline_id = polyline(&mut source);
    let before_undo = undo_depth(&source);

    for (ids, expected) in [
        (vec![], "constraint.selection_required"),
        (vec![first_line, second_line], "constraint.fix_one_entity"),
        (vec![first_line, circle_id], "constraint.fix_one_entity"),
        (vec![polyline_id], "constraint.fix_one_entity"),
    ] {
        let error = fix_error(&mut source, &ids);
        let text = format!("{error:?}");
        assert!(text.contains(expected), "FIX {expected}: {text}");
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
        entity: first_line,
        instance: InstancePath::default(),
        sub_element: None,
    }]);
    let error = fix_once(&mut source).expect_err("a foreign reference is refused");
    let text = format!("{error:?}");
    assert!(text.contains("constraint.foreign_document"), "{text}");

    // A sub-element reference is refused by name.
    source.session.selection = SelectionSet::from_refs(vec![SelectionRef {
        document,
        entity: first_line,
        instance: InstancePath::default(),
        sub_element: Some(cad_domain::SubElementId {
            source_key: "edge:1".into(),
            topology_revision: cad_domain::Revision(0),
        }),
    }]);
    let error = fix_once(&mut source).expect_err("a sub-element reference is refused");
    let text = format!("{error:?}");
    assert!(text.contains("constraint.not_addressable"), "{text}");

    assert!(source.session.constraint_relations.is_empty());
    assert_eq!(undo_depth(&source), before_undo);
}

#[test]
pub(crate) fn fix_is_refused_in_viewer_mode_without_writing() {
    let mut source = controller();
    let line_id = line(&mut source, [0.0, 0.0], [10.0, 5.0]);
    let before = line_of(&source, line_id);
    source
        .session
        .switch_mode(cad_app::AppMode::Viewer)
        .expect("viewer");

    let error = fix_error(&mut source, &[line_id]);
    assert!(
        matches!(error, cad_domain::CadError::PermissionDenied),
        "{error:?}"
    );
    assert!(source.session.constraint_relations.is_empty());
    assert_eq!(line_of(&source, line_id), before);
}

#[test]
pub(crate) fn fix_rows_reject_missing_and_bad_fixed_values() {
    use cad_domain::constraint::{ConstraintKind, ConstraintRow, ConstraintTable};

    let missing = serde_json::json!({ "kind": "fix", "entities": [7] });
    let error = ConstraintTable::from_json(&[missing]).expect_err("no fixed target");
    assert!(error.starts_with("constraint.fixed:"), "{error}");

    for fixed in [
        vec![1.0],
        vec![1.0, 2.0, 3.0, 4.0, 5.0],
        vec![f64::NAN, 2.0],
    ] {
        let table = ConstraintTable::from_rows(vec![ConstraintRow {
            kind: ConstraintKind::Fix,
            entities: vec![7],
            value: None,
            fixed,
        }]);
        assert!(
            matches!(&table, Err(error) if error.starts_with("constraint.fixed:")),
            "{table:?}"
        );
    }

    let valued = ConstraintTable::from_rows(vec![ConstraintRow {
        kind: ConstraintKind::Fix,
        entities: vec![7],
        value: Some(1.0),
        fixed: vec![1.0, 2.0],
    }]);
    assert!(
        matches!(&valued, Err(error) if error.starts_with("constraint.value:")),
        "{valued:?}"
    );

    let stray = ConstraintTable::from_rows(vec![ConstraintRow {
        kind: ConstraintKind::Horizontal,
        entities: vec![7],
        value: None,
        fixed: vec![1.0, 2.0],
    }]);
    assert!(
        matches!(&stray, Err(error) if error.starts_with("constraint.fixed:")),
        "{stray:?}"
    );
}
