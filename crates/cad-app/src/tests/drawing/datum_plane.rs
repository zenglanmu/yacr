//! `DATUMPLANE`: named world-parallel reference planes as persisted outlines.

use super::*;
use crate::tests::inquiry::app_from_builder;

fn app() -> (Application, SessionState) {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    let (app, session, _) = app_from_builder(builder);
    (app, session)
}

fn execute(
    app: &mut Application,
    session: &mut SessionState,
    payload: CommandPayload,
) -> CadResult<CommandOutcome> {
    app.execute(
        session,
        Command {
            schema_version: 1,
            id: CommandId::DatumPlane,
            document: DocumentId(1),
            viewport: ViewportId(1),
            payload,
        },
    )
}

#[test]
fn datum_plane_creates_a_named_layer_and_rectangle_in_one_undo() {
    let (mut app, mut session) = app();
    let before = app.workspace.documents[&DocumentId(1)].drawing.revision();
    let outcome = execute(
        &mut app,
        &mut session,
        CommandPayload::DatumPlane(DatumPlaneInput {
            axis: "Z".into(),
            offset: 10.0,
            name: Some("Top".into()),
        }),
    )
    .expect("DATUMPLANE");
    assert_eq!(outcome.objects.len(), 4);
    let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
    assert_eq!(drawing.revision(), Revision(before.0 + 1));
    let layer = drawing
        .layers()
        .find(|layer| layer.name == "DATUM_Top")
        .expect("datum layer");
    let lines: Vec<_> = drawing
        .entities()
        .filter(|entity| entity.layer == layer.id)
        .collect();
    assert_eq!(lines.len(), 4, "a closed rectangular outline");
    for entity in &lines {
        let SemanticGeometry::Line { start, end } = &entity.geometry else {
            panic!("datum outline is made of LINE rows");
        };
        assert!((start.z - 10.0).abs() < 1e-12 && (end.z - 10.0).abs() < 1e-12);
    }
    app.execute(
        &mut session,
        Command {
            schema_version: 1,
            id: CommandId::Undo,
            document: DocumentId(1),
            viewport: ViewportId(1),
            payload: CommandPayload::None,
        },
    )
    .expect("undo");
    assert!(app.workspace.documents[&DocumentId(1)]
        .drawing
        .layers()
        .all(|layer| layer.name != "DATUM_Top"));
}

#[test]
fn a_bare_datum_plane_reads_the_axis_and_offset_and_auto_names_the_layer() {
    let (mut app, mut session) = app();
    session
        .set_tool_parameter(ToolParameter::DatumPlaneAxis, ToolValue::Number(0.0))
        .expect("axis");
    session
        .set_tool_parameter(ToolParameter::DatumPlaneOffset, ToolValue::Number(-5.0))
        .expect("offset");
    let outcome = execute(&mut app, &mut session, CommandPayload::None).expect("interactive");
    assert_eq!(outcome.objects.len(), 4);
    let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
    let layer = drawing
        .layers()
        .find(|layer| layer.name == "DATUM_Datum Plane 1")
        .expect("auto-named datum layer");
    for entity in drawing.entities().filter(|entity| entity.layer == layer.id) {
        let SemanticGeometry::Line { start, end } = &entity.geometry else {
            panic!("datum outline is made of LINE rows");
        };
        assert!((start.x + 5.0).abs() < 1e-12 && (end.x + 5.0).abs() < 1e-12);
    }
}

#[test]
fn a_duplicate_datum_name_is_refused_by_name() {
    let (mut app, mut session) = app();
    execute(
        &mut app,
        &mut session,
        CommandPayload::DatumPlane(DatumPlaneInput {
            axis: "Y".into(),
            offset: 0.0,
            name: Some("Base".into()),
        }),
    )
    .expect("first datum");
    let error = execute(
        &mut app,
        &mut session,
        CommandPayload::DatumPlane(DatumPlaneInput {
            axis: "Y".into(),
            offset: 1.0,
            name: Some("Base".into()),
        }),
    )
    .expect_err("duplicate name");
    assert!(format!("{error}").contains("datum.name_exists"), "{error}");
}

fn execute_axis(
    app: &mut Application,
    session: &mut SessionState,
    payload: CommandPayload,
) -> CadResult<CommandOutcome> {
    app.execute(
        session,
        Command {
            schema_version: 1,
            id: CommandId::DatumAxis,
            document: DocumentId(1),
            viewport: ViewportId(1),
            payload,
        },
    )
}

#[test]
fn datum_axis_creates_a_named_line_and_undo_removes_it() {
    let (mut app, mut session) = app();
    let before = app.workspace.documents[&DocumentId(1)].drawing.revision();
    let outcome = execute_axis(
        &mut app,
        &mut session,
        CommandPayload::DatumAxis(DatumAxisInput {
            axis: "Z".into(),
            offset: 10.0,
            name: Some("ZAxis".into()),
        }),
    )
    .expect("DATUMAXIS");
    assert_eq!(outcome.objects.len(), 1);
    let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
    assert_eq!(drawing.revision(), Revision(before.0 + 1));
    let layer = drawing
        .layers()
        .find(|layer| layer.name == "DATUM_ZAxis")
        .expect("datum axis layer");
    let lines: Vec<_> = drawing
        .entities()
        .filter(|entity| entity.layer == layer.id)
        .collect();
    assert_eq!(lines.len(), 1);
    let SemanticGeometry::Line { start, end } = &lines[0].geometry else {
        panic!("datum axis is a LINE row");
    };
    assert!((start.x - 10.0).abs() < 1e-12 && (end.x - 10.0).abs() < 1e-12);
    assert!(start.z < 0.0 && end.z > 0.0, "the line runs along Z");
    app.execute(
        &mut session,
        Command {
            schema_version: 1,
            id: CommandId::Undo,
            document: DocumentId(1),
            viewport: ViewportId(1),
            payload: CommandPayload::None,
        },
    )
    .expect("undo");
    assert!(app.workspace.documents[&DocumentId(1)]
        .drawing
        .layers()
        .all(|layer| layer.name != "DATUM_ZAxis"));
}

#[test]
fn a_bare_datum_axis_reads_the_parameters_and_auto_names_the_layer() {
    let (mut app, mut session) = app();
    session
        .set_tool_parameter(ToolParameter::DatumAxisAxis, ToolValue::Number(0.0))
        .expect("axis");
    session
        .set_tool_parameter(ToolParameter::DatumAxisOffset, ToolValue::Number(4.0))
        .expect("offset");
    execute_axis(&mut app, &mut session, CommandPayload::None).expect("interactive");
    let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
    let layer = drawing
        .layers()
        .find(|layer| layer.name == "DATUM_Datum Axis 1")
        .expect("auto-named datum axis layer");
    let entity = drawing
        .entities()
        .find(|entity| entity.layer == layer.id)
        .expect("axis line");
    let SemanticGeometry::Line { start, end } = &entity.geometry else {
        panic!("datum axis is a LINE row");
    };
    assert!((start.y - 4.0).abs() < 1e-12 && (end.y - 4.0).abs() < 1e-12);
    assert!(start.x < 0.0 && end.x > 0.0, "the line runs along X");
}

#[test]
fn a_duplicate_datum_axis_name_is_refused_by_name() {
    let (mut app, mut session) = app();
    execute_axis(
        &mut app,
        &mut session,
        CommandPayload::DatumAxis(DatumAxisInput {
            axis: "X".into(),
            offset: 0.0,
            name: Some("Axis A".into()),
        }),
    )
    .expect("first axis");
    let error = execute_axis(
        &mut app,
        &mut session,
        CommandPayload::DatumAxis(DatumAxisInput {
            axis: "X".into(),
            offset: 1.0,
            name: Some("Axis A".into()),
        }),
    )
    .expect_err("duplicate name");
    assert!(format!("{error}").contains("datum.name_exists"), "{error}");
}
