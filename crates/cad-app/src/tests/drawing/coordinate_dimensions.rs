//! `DIMCONSTRAINT` horizontal/vertical distance and coordinate dimensions.

use super::super::inquiry::app_from_builder;
use super::*;

fn p(x: f64, y: f64, z: f64) -> Point3 {
    Point3 { x, y, z }
}

fn line(id: u128, start: Point3, end: Point3) -> DbEntity {
    ent(id, SemanticGeometry::Line { start, end }, id as i64)
}

fn app_with(entities: Vec<DbEntity>) -> (Application, SessionState) {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    for entity in entities {
        builder.insert_entity(entity).unwrap();
    }
    let (app, session, _) = app_from_builder(builder);
    (app, session)
}

fn line_of(app: &Application, id: u128) -> (Point3, Point3) {
    let entity = app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity(EntityId(id))
        .expect("line");
    match &entity.geometry {
        SemanticGeometry::Line { start, end } => (*start, *end),
        other => panic!("expected a line, got {other:?}"),
    }
}

const LINE_A: u128 = 1201;

#[test]
fn dimconstraint_horizontal_and_vertical_distance_drive_one_line() {
    let (mut app, mut session) = app_with(vec![line(LINE_A, p(0.0, 0.0, 0.0), p(10.0, 3.0, 0.0))]);
    session.selection = SelectionSet::from_refs([ref_of(LINE_A)]);
    execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::DimConstraint),
        CommandPayload::SketchDimension(SketchDimensionKind::HorizontalDistance, 7.0),
    )
    .expect("HDIST 7");
    execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::DimConstraint),
        CommandPayload::SketchDimension(SketchDimensionKind::VerticalDistance, 5.0),
    )
    .expect("VDIST 5");
    let (start, end) = line_of(&app, LINE_A);
    assert!((end.x - start.x - 7.0).abs() < 1e-6, "{start:?} {end:?}");
    assert!((end.y - start.y - 5.0).abs() < 1e-6, "{start:?} {end:?}");
    assert_eq!(session.constraint_relations.len(), 2);
}

#[test]
fn dimconstraint_coordinate_drives_the_line_start_point() {
    let (mut app, mut session) = app_with(vec![line(LINE_A, p(2.0, 3.0, 0.0), p(10.0, 3.0, 0.0))]);
    session.selection = SelectionSet::from_refs([ref_of(LINE_A)]);
    execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::DimConstraint),
        CommandPayload::SketchDimension(SketchDimensionKind::CoordinateX, -4.0),
    )
    .expect("COORDX -4");
    execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::DimConstraint),
        CommandPayload::SketchDimension(SketchDimensionKind::CoordinateY, 7.0),
    )
    .expect("COORDY 7");
    let (start, end) = line_of(&app, LINE_A);
    assert!((start.x + 4.0).abs() < 1e-6, "{start:?}");
    assert!((start.y - 7.0).abs() < 1e-6, "{start:?}");
    assert!(
        (end.x - 10.0).abs() < 1e-6,
        "the other endpoint is untouched: {end:?}"
    );
}

#[test]
fn dimconstraint_end_coordinates_drive_the_other_endpoint() {
    let (mut app, mut session) = app_with(vec![line(LINE_A, p(2.0, 3.0, 0.0), p(10.0, 3.0, 0.0))]);
    session.selection = SelectionSet::from_refs([ref_of(LINE_A)]);
    execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::DimConstraint),
        CommandPayload::SketchDimension(SketchDimensionKind::CoordinateXEnd, 12.0),
    )
    .expect("COORDXEND 12");
    execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::DimConstraint),
        CommandPayload::SketchDimension(SketchDimensionKind::CoordinateYEnd, -5.0),
    )
    .expect("COORDYEND -5");
    let (start, end) = line_of(&app, LINE_A);
    assert!((start.x - 2.0).abs() < 1e-6, "{start:?}");
    assert!((start.y - 3.0).abs() < 1e-6, "{start:?}");
    assert!((end.x - 12.0).abs() < 1e-6, "{end:?}");
    assert!((end.y + 5.0).abs() < 1e-6, "{end:?}");
    assert_eq!(session.constraint_relations.len(), 2);
}

#[test]
fn dimconstraint_point_coordinates_drive_a_point_entity() {
    let (mut app, mut session) = app_with(vec![ent(
        LINE_A,
        SemanticGeometry::Point(p(2.0, 3.0, 0.0)),
        LINE_A as i64,
    )]);
    session.selection = SelectionSet::from_refs([ref_of(LINE_A)]);
    for (kind, value) in [
        (SketchDimensionKind::CoordinateXPoint, 7.0),
        (SketchDimensionKind::CoordinateYPoint, -4.0),
    ] {
        execute(
            &mut app,
            &mut session,
            CommandId::Extended(ExtendedCommandId::DimConstraint),
            CommandPayload::SketchDimension(kind, value),
        )
        .unwrap();
    }
    let entity = app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity(EntityId(LINE_A))
        .expect("point");
    let SemanticGeometry::Point(position) = entity.geometry else {
        panic!("point");
    };
    assert!((position.x - 7.0).abs() < 1e-6, "{position:?}");
    assert!((position.y + 4.0).abs() < 1e-6, "{position:?}");
    assert_eq!(session.constraint_relations.len(), 2);
}
