#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn axis_and_coordinate_dimensions_survive_snapshot_install() {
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
pub(crate) fn end_point_coordinates_survive_snapshot_install() {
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
pub(crate) fn point_coordinates_survive_snapshot_install() {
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
