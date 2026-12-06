#![allow(unused_imports, unused_macros)]
use super::*;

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

fn center_of(controller: &HostController, id: EntityId) -> [f64; 2] {
    let drawing = controller.drawing().expect("drawing");
    let entity = drawing.entity(id).expect("entity");
    match &entity.geometry {
        cad_domain::SemanticGeometry::Circle { center, .. }
        | cad_domain::SemanticGeometry::Arc { center, .. } => [center.x, center.y],
        other => panic!("not a radial: {other:?}"),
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

#[test]
pub(crate) fn concentric_on_two_circles_persists_one_relation_and_solves_centers() {
    let mut source = controller();
    let first = circle(&mut source, [0.0, 0.0], [2.0, 0.0]);
    let second = circle(&mut source, [10.0, 4.0], [11.5, 4.0]);
    let before_undo = undo_depth(&source);

    select(&mut source, &[first, second]);
    constrain(&mut source, SketchConstraint::Concentric);

    assert_eq!(
        source.session.constraint_relations.len(),
        1,
        "one persisted relation"
    );
    let relation = &source.session.constraint_relations[0];
    assert_eq!(relation.kind, SketchConstraint::Concentric);
    assert_eq!(relation.entities, vec![first, second]);
    assert_eq!(relation.value, None);

    let first_center = center_of(&source, first);
    let second_center = center_of(&source, second);
    assert!(
        (first_center[0] - second_center[0]).abs() < 1e-6
            && (first_center[1] - second_center[1]).abs() < 1e-6,
        "the centers are pinned together: {first_center:?} vs {second_center:?}"
    );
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
    assert_eq!(rows[0]["kind"], "concentric");

    let mut reopened = controller();
    reopened
        .install_snapshot(
            &snapshot,
            PersistenceState::untitled(),
            Some("concentric".into()),
        )
        .expect("install");
    assert_eq!(reopened.session.constraint_relations.len(), 1);
    assert_eq!(
        reopened.session.constraint_relations[0].kind,
        SketchConstraint::Concentric
    );
    let first_center = center_of(&reopened, first);
    let second_center = center_of(&reopened, second);
    assert!(
        (first_center[0] - second_center[0]).abs() < 1e-6
            && (first_center[1] - second_center[1]).abs() < 1e-6,
        "the loaded graph re-solves the centers together"
    );
}

#[test]
pub(crate) fn aligned_distance_between_two_points_drives_and_persists() {
    let mut source = controller();
    let first = point(&mut source, [0.0, 0.0]);
    let second = point(&mut source, [3.0, 4.0]);
    select(&mut source, &[first, second]);
    execute(
        &mut source,
        CommandId::Extended(ExtendedCommandId::DimConstraint),
        CommandPayload::SketchDimension(SketchDimensionKind::Distance, 10.0),
    );
    assert_eq!(source.session.constraint_relations.len(), 1);
    let relation = &source.session.constraint_relations[0];
    assert_eq!(relation.kind, SketchConstraint::Distance);
    assert_eq!(relation.entities, vec![first, second]);
    assert_eq!(relation.value, Some(10.0));
    let distance = |controller: &HostController| {
        let a = point_of(controller, first);
        let b = point_of(controller, second);
        (b[0] - a[0]).hypot(b[1] - a[1])
    };
    assert!(
        (distance(&source) - 10.0).abs() < 1e-6,
        "the drive is applied: {}",
        distance(&source)
    );

    let snapshot = source.snapshot_document().expect("snapshot");
    let rows = snapshot
        .tables
        .get(cad_db::TableKind::Constraints)
        .expect("constraint table");
    assert_eq!(rows[0]["kind"], "distance");
    assert_eq!(rows[0]["value"], 10.0);

    let mut reopened = controller();
    reopened
        .install_snapshot(
            &snapshot,
            PersistenceState::untitled(),
            Some("distance".into()),
        )
        .expect("install");
    assert_eq!(reopened.session.constraint_relations.len(), 1);
    assert_eq!(
        reopened.session.constraint_relations[0].kind,
        SketchConstraint::Distance
    );
    assert_eq!(reopened.session.constraint_relations[0].value, Some(10.0));
    assert!(
        (distance(&reopened) - 10.0).abs() < 1e-6,
        "the loaded graph re-solves the distance"
    );
}

fn point_of(controller: &HostController, id: EntityId) -> [f64; 2] {
    let drawing = controller.drawing().expect("drawing");
    let entity = drawing.entity(id).expect("entity");
    match &entity.geometry {
        cad_domain::SemanticGeometry::Point(position) => [position.x, position.y],
        other => panic!("not a POINT: {other:?}"),
    }
}

#[test]
pub(crate) fn aligned_distance_refuses_a_line_pair_by_name() {
    let mut source = controller();
    let first = line(&mut source, [0.0, 0.0], [2.0, 0.0]);
    let second = line(&mut source, [5.0, 0.0], [7.0, 0.0]);
    select(&mut source, &[first, second]);
    let error = source
        .application
        .execute(
            &mut source.session,
            Command {
                schema_version: 1,
                id: CommandId::Extended(ExtendedCommandId::DimConstraint),
                document: source.document_id,
                viewport: source.viewport_id,
                payload: CommandPayload::SketchDimension(SketchDimensionKind::Distance, 8.0),
            },
        )
        .expect_err("two LINEs cannot persist the driven endpoint pair");
    let text = format!("{error:?}");
    assert!(
        text.contains("constraint.aligned_line_endpoints_unsupported"),
        "{text}"
    );
    assert!(
        source.session.constraint_relations.is_empty(),
        "the refusal happens before any write"
    );
}

#[test]
pub(crate) fn aligned_distance_refuses_a_mixed_or_wrong_count_selection() {
    let mut source = controller();
    let point_entity = point(&mut source, [0.0, 0.0]);
    let line_entity = line(&mut source, [1.0, 0.0], [2.0, 0.0]);
    select(&mut source, &[point_entity, line_entity]);
    let error = source
        .application
        .execute(
            &mut source.session,
            Command {
                schema_version: 1,
                id: CommandId::Extended(ExtendedCommandId::DimConstraint),
                document: source.document_id,
                viewport: source.viewport_id,
                payload: CommandPayload::SketchDimension(SketchDimensionKind::Distance, 4.0),
            },
        )
        .expect_err("a mixed selection is refused");
    assert!(format!("{error:?}").contains("constraint.needs_two_points"));

    let only = point(&mut source, [3.0, 0.0]);
    select(&mut source, &[only]);
    let error = source
        .application
        .execute(
            &mut source.session,
            Command {
                schema_version: 1,
                id: CommandId::Extended(ExtendedCommandId::DimConstraint),
                document: source.document_id,
                viewport: source.viewport_id,
                payload: CommandPayload::SketchDimension(SketchDimensionKind::Distance, 4.0),
            },
        )
        .expect_err("one POINT is refused");
    assert!(format!("{error:?}").contains("constraint.needs_two_entities"));
    assert!(source.session.constraint_relations.is_empty());
}

#[test]
pub(crate) fn concentric_refuses_a_non_circle_selection_by_name() {
    let mut source = controller();
    let first = circle(&mut source, [0.0, 0.0], [2.0, 0.0]);
    let line = line(&mut source, [1.0, 0.0], [2.0, 0.0]);
    select(&mut source, &[first, line]);
    let error = source
        .application
        .execute(
            &mut source.session,
            Command {
                schema_version: 1,
                id: CommandId::Extended(ExtendedCommandId::GeomConstraint),
                document: source.document_id,
                viewport: source.viewport_id,
                payload: CommandPayload::SketchConstraint(SketchConstraint::Concentric),
            },
        )
        .expect_err("a LINE is not a radial");
    assert!(format!("{error:?}").contains("constraint.not_a_circle"));
    assert!(source.session.constraint_relations.is_empty());
}
