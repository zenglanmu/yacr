//! Constraint graph persistence contract: the session relations are written to
//! `tables/constraints.json` in the snapshot and restored into `SessionState` by
//! `install_snapshot`, with the loaded graph re-solved against the saved lines.

use cad_app::host::HostController;
use cad_app::{
    Command, CommandId, CommandPayload, ExtendedCommandId, PersistenceState, SelectionSet,
    SketchConstraint, SketchDimensionKind,
};
use cad_domain::{EntityId, InstancePath, Point3, SelectionRef};

fn controller() -> HostController {
    HostController::with_blank_document([800.0, 600.0]).expect("blank document")
}

fn execute(
    controller: &mut HostController,
    id: CommandId,
    payload: CommandPayload,
) -> cad_app::CommandOutcome {
    let document = controller.document_id;
    let viewport = controller.viewport_id;
    controller
        .application
        .execute(
            &mut controller.session,
            Command {
                schema_version: 1,
                id,
                document,
                viewport,
                payload,
            },
        )
        .expect("command")
}

fn line(controller: &mut HostController, start: [f64; 2], end: [f64; 2]) -> EntityId {
    let outcome = execute(
        controller,
        CommandId::CreateLine,
        CommandPayload::Points(vec![
            Point3 {
                x: start[0],
                y: start[1],
                z: 0.0,
            },
            Point3 {
                x: end[0],
                y: end[1],
                z: 0.0,
            },
        ]),
    );
    EntityId(outcome.objects[0].0)
}

fn select(controller: &mut HostController, ids: &[EntityId]) {
    let document = controller.document_id;
    controller.session.selection = SelectionSet::from_refs(ids.iter().map(|entity| SelectionRef {
        document,
        entity: *entity,
        instance: InstancePath::default(),
        sub_element: None,
    }));
}

fn constrain(controller: &mut HostController, kind: SketchConstraint) {
    execute(
        controller,
        CommandId::Extended(ExtendedCommandId::GeomConstraint),
        CommandPayload::SketchConstraint(kind),
    );
}

#[test]
fn a_constraint_graph_survives_snapshot_install() {
    let mut source = controller();
    let first = line(&mut source, [0.0, 0.0], [4.0, 3.0]);
    let second = line(&mut source, [0.0, 5.0], [4.0, 8.0]);
    select(&mut source, &[first]);
    constrain(&mut source, SketchConstraint::Horizontal);
    select(&mut source, &[second]);
    constrain(&mut source, SketchConstraint::Vertical);
    assert_eq!(source.session.constraint_relations.len(), 2);

    let snapshot = source.snapshot_document().expect("snapshot");
    let rows = snapshot
        .tables
        .get(cad_db::TableKind::Constraints)
        .expect("constraint table");
    assert_eq!(rows.len(), 2);

    let mut reopened = controller();
    reopened
        .install_snapshot(
            &snapshot,
            PersistenceState::untitled(),
            Some("roundtrip".into()),
        )
        .expect("install");
    assert_eq!(
        reopened.session.constraint_relations.len(),
        2,
        "the relations are reloaded into the session"
    );
    // The loaded graph is re-solved: both stored lines still satisfy it.
    let first_line = reopened
        .drawing()
        .expect("drawing")
        .entity(first)
        .expect("line")
        .geometry
        .clone();
    let second_line = reopened
        .drawing()
        .expect("drawing")
        .entity(second)
        .expect("line")
        .geometry
        .clone();
    let cad_domain::SemanticGeometry::Line { start: a0, end: a1 } = first_line else {
        panic!("first line");
    };
    let cad_domain::SemanticGeometry::Line { start: b0, end: b1 } = second_line else {
        panic!("second line");
    };
    assert!((a0.y - a1.y).abs() < 1e-6);
    assert!((b0.x - b1.x).abs() < 1e-6);
}

#[test]
fn erasing_a_constrained_line_drops_the_relation_before_save() {
    let mut source = controller();
    let first = line(&mut source, [0.0, 0.0], [4.0, 0.0]);
    let second = line(&mut source, [0.0, 5.0], [4.0, 5.0]);
    select(&mut source, &[first, second]);
    constrain(&mut source, SketchConstraint::Equal);
    assert_eq!(source.session.constraint_relations.len(), 1);

    select(&mut source, &[first]);
    execute(&mut source, CommandId::EraseEntities, CommandPayload::None);

    assert!(
        source.session.constraint_relations.is_empty(),
        "the relation naming the erased line is dropped with it"
    );
    let snapshot = source.snapshot_document().expect("snapshot");
    assert!(
        snapshot
            .tables
            .get(cad_db::TableKind::Constraints)
            .is_none(),
        "an empty relation set writes no table, so no orphan row can refuse reopen"
    );
    let mut reopened = controller();
    reopened
        .install_snapshot(
            &snapshot,
            PersistenceState::untitled(),
            Some("erased".into()),
        )
        .expect("the document reopens after erasing a constrained line");
    assert!(reopened
        .drawing()
        .expect("drawing")
        .entity(second)
        .is_some());
}

#[test]
fn a_driving_dimension_survives_snapshot_install() {
    let mut source = controller();
    let first = line(&mut source, [0.0, 0.0], [3.0, 4.0]);
    select(&mut source, &[first]);
    execute(
        &mut source,
        CommandId::Extended(ExtendedCommandId::DimConstraint),
        CommandPayload::SketchDimension(SketchDimensionKind::Length, 8.0),
    );
    let length = |controller: &HostController| {
        let entity = controller
            .drawing()
            .expect("drawing")
            .entity(first)
            .expect("line")
            .geometry
            .clone();
        let cad_domain::SemanticGeometry::Line { start, end } = entity else {
            panic!("line");
        };
        (end.x - start.x).hypot(end.y - start.y)
    };
    assert!((length(&source) - 8.0).abs() < 1e-6);
    assert_eq!(source.session.constraint_relations[0].value, Some(8.0));

    let snapshot = source.snapshot_document().expect("snapshot");
    let rows = snapshot
        .tables
        .get(cad_db::TableKind::Constraints)
        .expect("constraint table");
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0]["kind"], "length");
    assert_eq!(rows[0]["value"], 8.0);

    let mut reopened = controller();
    reopened
        .install_snapshot(
            &snapshot,
            PersistenceState::untitled(),
            Some("dimension".into()),
        )
        .expect("install");
    assert_eq!(reopened.session.constraint_relations.len(), 1);
    assert_eq!(
        reopened.session.constraint_relations[0].value,
        Some(8.0),
        "the driving value is restored, not merely the solved geometry"
    );
    assert!((length(&reopened) - 8.0).abs() < 1e-6);
}

#[test]
fn deleting_the_dimension_persists_an_empty_table() {
    let mut source = controller();
    let first = line(&mut source, [0.0, 0.0], [3.0, 4.0]);
    select(&mut source, &[first]);
    execute(
        &mut source,
        CommandId::Extended(ExtendedCommandId::DimConstraint),
        CommandPayload::SketchDimension(SketchDimensionKind::Length, 8.0),
    );
    assert_eq!(source.session.constraint_relations.len(), 1);

    execute(
        &mut source,
        CommandId::Extended(ExtendedCommandId::DelConstraint),
        CommandPayload::None,
    );
    assert!(source.session.constraint_relations.is_empty());
    let snapshot = source.snapshot_document().expect("snapshot");
    assert!(
        snapshot
            .tables
            .get(cad_db::TableKind::Constraints)
            .is_none(),
        "a deleted dimension leaves no row behind"
    );
    let mut reopened = controller();
    reopened
        .install_snapshot(
            &snapshot,
            PersistenceState::untitled(),
            Some("deleted".into()),
        )
        .expect("the document reopens");
    assert!(reopened.session.constraint_relations.is_empty());
}

#[test]
fn an_angular_dimension_survives_snapshot_install() {
    let mut source = controller();
    let first = line(&mut source, [0.0, 0.0], [10.0, 0.0]);
    let second = line(&mut source, [0.0, 0.0], [0.0, 10.0]);
    select(&mut source, &[first, second]);
    execute(
        &mut source,
        CommandId::Extended(ExtendedCommandId::DimConstraint),
        CommandPayload::SketchDimension(SketchDimensionKind::Angular, 45.0),
    );
    assert_eq!(
        source.session.constraint_relations[0].kind,
        SketchConstraint::Angle
    );
    assert_eq!(source.session.constraint_relations[0].value, Some(45.0));

    let snapshot = source.snapshot_document().expect("snapshot");
    let rows = snapshot
        .tables
        .get(cad_db::TableKind::Constraints)
        .expect("constraint table");
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0]["kind"], "angular");
    assert_eq!(rows[0]["value"], 45.0);

    let mut reopened = controller();
    reopened
        .install_snapshot(
            &snapshot,
            PersistenceState::untitled(),
            Some("angular".into()),
        )
        .expect("install");
    assert_eq!(reopened.session.constraint_relations.len(), 1);
    assert_eq!(
        reopened.session.constraint_relations[0].kind,
        SketchConstraint::Angle
    );
    assert_eq!(
        reopened.session.constraint_relations[0].value,
        Some(45.0),
        "the driving angle is restored"
    );
}

#[test]
fn a_radial_dimension_survives_snapshot_install() {
    let mut source = controller();
    let outcome = execute(
        &mut source,
        CommandId::CreateCircle,
        CommandPayload::Points(vec![
            Point3 {
                x: 0.0,
                y: 0.0,
                z: 0.0,
            },
            Point3 {
                x: 3.0,
                y: 0.0,
                z: 0.0,
            },
        ]),
    );
    let circle = EntityId(outcome.objects[0].0);
    select(&mut source, &[circle]);
    execute(
        &mut source,
        CommandId::Extended(ExtendedCommandId::DimConstraint),
        CommandPayload::SketchDimension(SketchDimensionKind::Radius, 5.0),
    );
    assert_eq!(
        source.session.constraint_relations[0].kind,
        SketchConstraint::Radius
    );
    assert_eq!(source.session.constraint_relations[0].value, Some(5.0));

    let snapshot = source.snapshot_document().expect("snapshot");
    let rows = snapshot
        .tables
        .get(cad_db::TableKind::Constraints)
        .expect("constraint table");
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0]["kind"], "radius");
    assert_eq!(rows[0]["value"], 5.0);

    let mut reopened = controller();
    reopened
        .install_snapshot(
            &snapshot,
            PersistenceState::untitled(),
            Some("radius".into()),
        )
        .expect("install");
    assert_eq!(reopened.session.constraint_relations.len(), 1);
    assert_eq!(
        reopened.session.constraint_relations[0].kind,
        SketchConstraint::Radius
    );
    assert_eq!(reopened.session.constraint_relations[0].value, Some(5.0));
    let geometry = reopened
        .drawing()
        .expect("drawing")
        .entity(circle)
        .expect("circle")
        .geometry
        .clone();
    let cad_domain::SemanticGeometry::Circle { radius, .. } = geometry else {
        panic!("circle geometry");
    };
    assert!((radius - 5.0).abs() < 1e-9, "{radius}");
}

#[test]
fn axis_and_coordinate_dimensions_survive_snapshot_install() {
    let mut source = controller();
    let first = line(&mut source, [0.0, 0.0], [10.0, 3.0]);
    select(&mut source, &[first]);
    for (kind, value) in [
        (SketchDimensionKind::HorizontalDistance, 9.0),
        (SketchDimensionKind::VerticalDistance, 5.0),
        (SketchDimensionKind::CoordinateX, -4.0),
        (SketchDimensionKind::CoordinateY, 7.0),
    ] {
        execute(
            &mut source,
            CommandId::Extended(ExtendedCommandId::DimConstraint),
            CommandPayload::SketchDimension(kind, value),
        );
    }
    assert_eq!(source.session.constraint_relations.len(), 4);
    let snapshot = source.snapshot_document().expect("snapshot");
    let rows = snapshot
        .tables
        .get(cad_db::TableKind::Constraints)
        .expect("constraint table");
    assert_eq!(rows.len(), 4);
    assert_eq!(rows[0]["kind"], "horizontal_distance");
    assert_eq!(rows[1]["kind"], "vertical_distance");
    assert_eq!(rows[2]["kind"], "coordinate_x");
    assert_eq!(rows[3]["kind"], "coordinate_y");

    let mut reopened = controller();
    reopened
        .install_snapshot(
            &snapshot,
            PersistenceState::untitled(),
            Some("coordinate".into()),
        )
        .expect("install");
    assert_eq!(reopened.session.constraint_relations.len(), 4);
    assert_eq!(
        reopened.session.constraint_relations[2].value,
        Some(-4.0),
        "the signed coordinate survives"
    );
    let entity = reopened
        .drawing()
        .expect("drawing")
        .entity(first)
        .expect("line")
        .geometry
        .clone();
    let cad_domain::SemanticGeometry::Line { start, end } = entity else {
        panic!("line");
    };
    assert!((start.x + 4.0).abs() < 1e-6, "{start:?}");
    assert!((start.y - 7.0).abs() < 1e-6, "{start:?}");
    assert!((end.x - start.x - 9.0).abs() < 1e-6, "{end:?}");
    assert!((end.y - start.y - 5.0).abs() < 1e-6, "{end:?}");
}

#[test]
fn end_point_coordinates_survive_snapshot_install() {
    let mut source = controller();
    let first = line(&mut source, [2.0, 3.0], [10.0, 3.0]);
    select(&mut source, &[first]);
    for (kind, value) in [
        (SketchDimensionKind::CoordinateXEnd, 12.0),
        (SketchDimensionKind::CoordinateYEnd, -5.0),
    ] {
        execute(
            &mut source,
            CommandId::Extended(ExtendedCommandId::DimConstraint),
            CommandPayload::SketchDimension(kind, value),
        );
    }
    let snapshot = source.snapshot_document().expect("snapshot");
    let rows = snapshot
        .tables
        .get(cad_db::TableKind::Constraints)
        .expect("constraint table");
    assert_eq!(rows[0]["kind"], "coordinate_x_end");
    assert_eq!(rows[1]["kind"], "coordinate_y_end");
    let mut reopened = controller();
    reopened
        .install_snapshot(
            &snapshot,
            PersistenceState::untitled(),
            Some("end-coordinate".into()),
        )
        .expect("install");
    assert_eq!(reopened.session.constraint_relations.len(), 2);
    let entity = reopened
        .drawing()
        .expect("drawing")
        .entity(first)
        .expect("line")
        .geometry
        .clone();
    let cad_domain::SemanticGeometry::Line { start, end } = entity else {
        panic!("line");
    };
    assert!((start.x - 2.0).abs() < 1e-6, "{start:?}");
    assert!((start.y - 3.0).abs() < 1e-6, "{start:?}");
    assert!((end.x - 12.0).abs() < 1e-6, "{end:?}");
    assert!((end.y + 5.0).abs() < 1e-6, "{end:?}");
}

#[test]
fn point_coordinates_survive_snapshot_install() {
    let mut source = controller();
    let point = source
        .application
        .execute(
            &mut source.session,
            Command {
                schema_version: 1,
                id: CommandId::CreatePoint,
                document: source.document_id,
                viewport: source.viewport_id,
                payload: CommandPayload::Points(vec![Point3 {
                    x: 2.0,
                    y: 3.0,
                    z: 0.0,
                }]),
            },
        )
        .expect("POINT")
        .objects[0];
    let point = EntityId(point.0);
    select(&mut source, &[point]);
    for (kind, value) in [
        (SketchDimensionKind::CoordinateXPoint, 7.0),
        (SketchDimensionKind::CoordinateYPoint, -4.0),
    ] {
        execute(
            &mut source,
            CommandId::Extended(ExtendedCommandId::DimConstraint),
            CommandPayload::SketchDimension(kind, value),
        );
    }
    let snapshot = source.snapshot_document().expect("snapshot");
    let rows = snapshot
        .tables
        .get(cad_db::TableKind::Constraints)
        .expect("constraint table");
    assert_eq!(rows[0]["kind"], "coordinate_x_point");
    assert_eq!(rows[1]["kind"], "coordinate_y_point");
    let mut reopened = controller();
    reopened
        .install_snapshot(
            &snapshot,
            PersistenceState::untitled(),
            Some("point-coordinate".into()),
        )
        .expect("install");
    assert_eq!(reopened.session.constraint_relations.len(), 2);
    let geometry = reopened
        .drawing()
        .expect("drawing")
        .entity(point)
        .expect("point")
        .geometry
        .clone();
    let cad_domain::SemanticGeometry::Point(position) = geometry else {
        panic!("point");
    };
    assert!((position.x - 7.0).abs() < 1e-6, "{position:?}");
    assert!((position.y + 4.0).abs() < 1e-6, "{position:?}");
}
