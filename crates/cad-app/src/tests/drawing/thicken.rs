//! `THICKEN`: offset one planar sheet body into a closed solid.

use super::*;
use crate::tests::inquiry::app_from_builder;

fn plane_face(id: u32, cycle: &[Point3]) -> BrepFace {
    let origin = cycle[0];
    let edge = |a: Point3, b: Point3| Point3 {
        x: b.x - a.x,
        y: b.y - a.y,
        z: b.z - a.z,
    };
    let cross = |a: Point3, b: Point3| Point3 {
        x: a.y * b.z - a.z * b.y,
        y: a.z * b.x - a.x * b.z,
        z: a.x * b.y - a.y * b.x,
    };
    let unit = |v: Point3| {
        let length = v.x.hypot(v.y).hypot(v.z);
        Point3 {
            x: v.x / length,
            y: v.y / length,
            z: v.z / length,
        }
    };
    BrepFace {
        id,
        surface: BrepSurface::Plane {
            origin,
            normal: unit(cross(edge(origin, cycle[1]), edge(origin, cycle[2]))),
            u_dir: unit(edge(origin, cycle[1])),
        },
        reversed: false,
        loops: vec![BrepLoop {
            edges: (0..cycle.len())
                .map(|index| BrepCurve::Line {
                    start: cycle[index],
                    end: cycle[(index + 1) % cycle.len()],
                })
                .collect(),
        }],
        tolerance: None,
        domain: None,
    }
}

fn square_sheet(id: u128) -> DbEntity {
    let cycle = [
        p3(0.0, 0.0, 0.0),
        p3(10.0, 0.0, 0.0),
        p3(10.0, 10.0, 0.0),
        p3(0.0, 10.0, 0.0),
    ];
    ent(
        id,
        SemanticGeometry::Body3d(Box::new(Body3d {
            kind: BodyKind::Sheet,
            exact: BodyExact::Exact(Box::new(BrepData {
                shells: vec![BrepShell {
                    id: 0,
                    faces: vec![plane_face(0, &cycle)],
                }],
                placement: None,
                tolerance: None,
                kernel_record: None,
            })),
            display: BodyDisplay {
                mesh: Mesh::default(),
                edges: Vec::new(),
                tolerance: None,
                precision: Precision::Analytic,
                completeness: Completeness::Complete,
            },
        })),
        id as i64,
    )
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

fn select(session: &mut SessionState, id: u128) {
    session.selection.replace(vec![SelectionRef {
        document: DocumentId(1),
        entity: EntityId(id),
        instance: InstancePath::default(),
        sub_element: None,
    }]);
}

fn run(
    app: &mut Application,
    session: &mut SessionState,
    payload: CommandPayload,
) -> CadResult<CommandOutcome> {
    app.execute(
        session,
        Command {
            schema_version: 1,
            id: CommandId::Extended(ExtendedCommandId::Thicken),
            document: DocumentId(1),
            viewport: ViewportId(1),
            payload,
        },
    )
}

#[test]
fn thicken_replaces_a_square_sheet_with_a_six_face_solid_and_undoes() {
    let (mut app, mut session) = app_with(vec![square_sheet(10)]);
    select(&mut session, 10);
    let before = app.workspace.documents[&DocumentId(1)].drawing.revision();
    let outcome = run(&mut app, &mut session, CommandPayload::Thicken(2.0)).expect("THICKEN");
    assert_eq!(outcome.objects.len(), 1);
    let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
    assert_eq!(drawing.revision(), Revision(before.0 + 1));
    assert!(
        drawing.entity(EntityId(10)).is_none(),
        "the sheet is consumed"
    );
    let solid = drawing
        .entities()
        .find(|entity| entity.object.type_key == "AcDb3dSolid")
        .expect("the new solid");
    let SemanticGeometry::Body3d(body) = &solid.geometry else {
        panic!("not a body");
    };
    assert_eq!(body.kind, BodyKind::Solid);
    let brep = body.exact_brep().expect("exact solid");
    assert_eq!(brep.shells.len(), 1);
    assert_eq!(brep.shells[0].faces.len(), 6, "two caps + four walls");
    for face in &brep.shells[0].faces {
        for edge in &face.loops[0].edges {
            let BrepCurve::Line { start, end } = edge else {
                panic!("prism edges are lines");
            };
            assert!(start.z.abs() < 1e-12 || (start.z - 2.0).abs() < 1e-12);
            assert!(end.z.abs() < 1e-12 || (end.z - 2.0).abs() < 1e-12);
        }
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
    let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
    assert!(
        drawing.entity(EntityId(10)).is_some(),
        "undo restores the sheet"
    );
    assert!(drawing
        .entities()
        .all(|entity| entity.object.type_key != "AcDb3dSolid"));
}

#[test]
fn a_bare_thicken_reads_the_session_distance() {
    let (mut app, mut session) = app_with(vec![square_sheet(10)]);
    select(&mut session, 10);
    session
        .set_tool_parameter(ToolParameter::ThickenDistance, ToolValue::Number(3.0))
        .expect("distance");
    run(&mut app, &mut session, CommandPayload::None).expect("interactive THICKEN");
    let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
    let solid = drawing
        .entities()
        .find(|entity| entity.object.type_key == "AcDb3dSolid")
        .expect("solid");
    let SemanticGeometry::Body3d(body) = &solid.geometry else {
        panic!("not a body");
    };
    let brep = body.exact_brep().expect("exact solid");
    let max_z = brep.shells[0]
        .faces
        .iter()
        .flat_map(|face| &face.loops[0].edges)
        .filter_map(|edge| match edge {
            BrepCurve::Line { start, .. } => Some(start.z),
            _ => None,
        })
        .fold(0.0_f64, f64::max);
    assert!((max_z - 3.0).abs() < 1e-12, "{max_z}");
}

#[test]
fn thicken_refuses_solids_bad_distances_and_missing_selection() {
    let (mut app, mut session) = app_with(vec![square_sheet(10)]);
    let error =
        run(&mut app, &mut session, CommandPayload::Thicken(1.0)).expect_err("no selection");
    assert!(format!("{error}").contains("thicken.selection"), "{error}");
    select(&mut session, 10);
    for value in [0.0, -1.0, f64::NAN, 2_000_000.0] {
        let error = run(&mut app, &mut session, CommandPayload::Thicken(value))
            .expect_err("invalid distance");
        assert!(format!("{error}").contains("thicken.distance"), "{error}");
    }
    let error = run(&mut app, &mut session, CommandPayload::Points(vec![])).expect_err("payload");
    assert!(
        format!("{error}").contains("thicken.invalid_payload"),
        "{error}"
    );
}
