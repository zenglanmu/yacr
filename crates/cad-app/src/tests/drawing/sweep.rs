//! `SWEEP` multi-segment straight path: translated exact section chain.

use super::*;
use crate::tests::inquiry::app_from_builder;
use cad_geometry::clamped_uniform_knots;

fn line(id: u128, start: Point3, end: Point3) -> DbEntity {
    ent(id, SemanticGeometry::Line { start, end }, id as i64)
}

fn path(id: u128, points: Vec<Point3>) -> DbEntity {
    let n = points.len();
    ent(
        id,
        SemanticGeometry::Polyline {
            points,
            bulges: vec![0.0; n],
            closed: false,
            width: 0.0,
        },
        id as i64,
    )
}

fn rectangle(id: u128) -> Vec<DbEntity> {
    vec![
        line(id, p3(-2.0, -1.0, 0.0), p3(2.0, -1.0, 0.0)),
        line(id + 1, p3(2.0, -1.0, 0.0), p3(2.0, 1.0, 0.0)),
        line(id + 2, p3(2.0, 1.0, 0.0), p3(-2.0, 1.0, 0.0)),
        line(id + 3, p3(-2.0, 1.0, 0.0), p3(-2.0, -1.0, 0.0)),
    ]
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

fn select(session: &mut SessionState, ids: &[u128]) {
    let refs: Vec<SelectionRef> = ids
        .iter()
        .map(|id| SelectionRef {
            document: DocumentId(1),
            entity: EntityId(*id),
            instance: InstancePath::default(),
            sub_element: None,
        })
        .collect();
    session.selection.replace(refs);
}

fn run(app: &mut Application, session: &mut SessionState) -> CadResult<CommandOutcome> {
    let refs = session.selection.refs().to_vec();
    app.execute(
        session,
        Command {
            schema_version: 1,
            id: CommandId::Extended(ExtendedCommandId::Sweep),
            document: DocumentId(1),
            viewport: ViewportId(1),
            payload: CommandPayload::SweepProfile(refs),
        },
    )
}

#[test]
fn a_multi_segment_path_translates_the_section_into_one_solid() {
    let mut entities = rectangle(10);
    entities.push(path(
        20,
        vec![p3(0.0, 0.0, 0.0), p3(0.0, 0.0, 5.0), p3(3.0, 3.0, 5.0)],
    ));
    let (mut app, mut session) = app_with(entities);
    select(&mut session, &[10, 11, 12, 13, 20]);
    let before = app.workspace.documents[&DocumentId(1)].drawing.revision();
    let outcome = run(&mut app, &mut session).expect("SWEEP multi-segment");
    assert_eq!(outcome.objects.len(), 1);
    let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
    assert_eq!(drawing.revision(), Revision(before.0 + 1));
    assert!(drawing.entity(EntityId(10)).is_some(), "profile stays");
    assert!(drawing.entity(EntityId(20)).is_some(), "path stays");
    let solid = drawing
        .entities()
        .find(|entity| entity.object.type_key == "AcDb3dSolid")
        .expect("the swept solid");
    let SemanticGeometry::Body3d(body) = &solid.geometry else {
        panic!("not a body");
    };
    let brep = body.exact_brep().expect("exact solid");
    assert_eq!(brep.shells.len(), 1);
    assert_eq!(
        brep.shells[0].faces.len(),
        10,
        "two caps + two 4-quad bands"
    );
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
        .entities()
        .all(|entity| entity.object.type_key != "AcDb3dSolid"));
}

#[test]
fn a_path_that_moves_backwards_is_refused() {
    let mut entities = rectangle(10);
    entities.push(path(
        20,
        vec![p3(0.0, 0.0, 0.0), p3(0.0, 0.0, 5.0), p3(0.0, 0.0, -1.0)],
    ));
    let (mut app, mut session) = app_with(entities);
    select(&mut session, &[10, 11, 12, 13, 20]);
    let error = run(&mut app, &mut session).expect_err("backward segment");
    assert!(
        format!("{error}").contains("sweep.path_reversal"),
        "{error}"
    );
}

fn arc(id: u128, sweep: f64) -> DbEntity {
    ent(
        id,
        SemanticGeometry::Arc {
            center: p3(0.0, 0.0, 0.0),
            normal: p3(0.0, 0.0, 1.0),
            radius: 5.0,
            start: 0.0,
            sweep,
        },
        id as i64,
    )
}

#[test]
fn an_arc_path_is_sampled_and_labelled_approximate() {
    let mut entities = rectangle(10);
    entities.push(arc(20, std::f64::consts::FRAC_PI_4));
    let (mut app, mut session) = app_with(entities);
    select(&mut session, &[10, 11, 12, 13, 20]);
    let outcome = run(&mut app, &mut session).expect("SWEEP arc");
    assert!(outcome
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code == "sweep.approx_path"));
    let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
    let solid = drawing
        .entities()
        .find(|entity| entity.object.type_key == "AcDb3dSolid")
        .expect("the swept solid");
    let SemanticGeometry::Body3d(body) = &solid.geometry else {
        panic!("not a body");
    };
    assert_eq!(
        body.exact_brep().expect("exact").shells[0].faces.len(),
        66,
        "two caps + 16 sampled bands of four quads"
    );
}

#[test]
fn a_spline_path_is_sampled_and_labelled_approximate() {
    let mut entities = rectangle(10);
    entities.push(ent(
        20,
        SemanticGeometry::Spline {
            degree: 2,
            knots: clamped_uniform_knots(3, 2),
            control_points: vec![p3(0.0, 0.0, 0.0), p3(0.0, 0.0, 5.0), p3(3.0, 0.0, 5.0)],
            weights: vec![1.0; 3],
            closed: false,
        },
        20,
    ));
    let (mut app, mut session) = app_with(entities);
    select(&mut session, &[10, 11, 12, 13, 20]);
    let outcome = run(&mut app, &mut session).expect("SWEEP spline");
    assert!(outcome
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code == "sweep.approx_path"));
    let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
    let solid = drawing
        .entities()
        .find(|entity| entity.object.type_key == "AcDb3dSolid")
        .expect("the swept solid");
    let SemanticGeometry::Body3d(body) = &solid.geometry else {
        panic!("not a body");
    };
    assert!(body.exact_brep().expect("exact").shells[0].faces.len() > 2);
}

#[test]
fn a_full_circle_arc_path_is_refused_as_closed() {
    let mut entities = rectangle(10);
    entities.push(arc(20, std::f64::consts::TAU));
    let (mut app, mut session) = app_with(entities);
    select(&mut session, &[10, 11, 12, 13, 20]);
    let error = run(&mut app, &mut session).expect_err("closed arc");
    assert!(format!("{error}").contains("sweep.path_closed"), "{error}");
}

fn bulged_path(id: u128, points: Vec<Point3>, bulges: Vec<f64>) -> DbEntity {
    ent(
        id,
        SemanticGeometry::Polyline {
            points,
            bulges,
            closed: false,
            width: 0.0,
        },
        id as i64,
    )
}

#[test]
fn a_bulged_polyline_path_is_sampled_and_labelled_approximate() {
    let mut entities = rectangle(10);
    entities.push(bulged_path(
        20,
        vec![p3(0.0, 0.0, 0.0), p3(5.0, 0.0, 0.0), p3(10.0, 3.0, 0.0)],
        vec![0.0, 0.3],
    ));
    let (mut app, mut session) = app_with(entities);
    select(&mut session, &[10, 11, 12, 13, 20]);
    let outcome = run(&mut app, &mut session).expect("SWEEP bulged path");
    assert!(outcome
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code == "sweep.approx_path"));
    let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
    let solid = drawing
        .entities()
        .find(|entity| entity.object.type_key == "AcDb3dSolid")
        .expect("the swept solid");
    let SemanticGeometry::Body3d(body) = &solid.geometry else {
        panic!("not a body");
    };
    assert_eq!(
        body.exact_brep().expect("exact").shells[0].faces.len(),
        70,
        "two caps + 16 sampled bulge bands + one straight band"
    );
}

#[test]
fn a_bulged_polyline_path_with_a_backward_bulge_is_refused() {
    let mut entities = rectangle(10);
    entities.push(bulged_path(
        20,
        vec![p3(0.0, 0.0, 0.0), p3(5.0, 0.0, 0.0), p3(10.0, 3.0, 0.0)],
        vec![0.0, 4.0],
    ));
    let (mut app, mut session) = app_with(entities);
    select(&mut session, &[10, 11, 12, 13, 20]);
    let error = run(&mut app, &mut session).expect_err("bulge past a full turn");
    assert!(
        format!("{error}").contains("sweep.path_reversal")
            || format!("{error}").contains("sweep.path_unsupported"),
        "{error}"
    );
}

fn set_twist(session: &mut SessionState, degrees: f64) {
    session
        .set_tool_parameter(ToolParameter::SweepTwist, ToolValue::Number(degrees))
        .expect("sweepTwist");
}

fn brep_points(body: &Body3d) -> Vec<Point3> {
    let mut points = Vec::new();
    for face in &body.exact_brep().expect("exact").shells[0].faces {
        for edge in &face.loops[0].edges {
            if let BrepCurve::Line { start, end } = edge {
                points.push(*start);
                points.push(*end);
            }
        }
    }
    points
}

fn has_point(points: &[Point3], target: Point3) -> bool {
    points.iter().any(|point| {
        (point.x - target.x).abs() < 1e-9
            && (point.y - target.y).abs() < 1e-9
            && (point.z - target.z).abs() < 1e-9
    })
}

#[test]
fn a_straight_path_with_twist_rotates_the_section_and_labels_the_bands() {
    let mut entities = rectangle(10);
    entities.push(path(20, vec![p3(0.0, 0.0, 0.0), p3(0.0, 0.0, 5.0)]));
    let (mut app, mut session) = app_with(entities);
    set_twist(&mut session, 90.0);
    select(&mut session, &[10, 11, 12, 13, 20]);
    let outcome = run(&mut app, &mut session).expect("SWEEP twist");
    assert!(outcome
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code == "sweep.approx_twist"));
    let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
    let solid = drawing
        .entities()
        .find(|entity| entity.object.type_key == "AcDb3dSolid")
        .expect("the swept solid");
    let SemanticGeometry::Body3d(body) = &solid.geometry else {
        panic!("not a body");
    };
    assert_eq!(
        body.exact_brep().expect("exact").shells[0].faces.len(),
        10,
        "two caps + four side quads split into two triangles each"
    );
    // The profile corner (2, -1) turns +90 degrees about +Z at the end station.
    assert!(
        has_point(&brep_points(body), p3(1.0, 2.0, 5.0)),
        "the end section must be rotated about the path direction"
    );
}

#[test]
fn a_bent_path_with_twist_subdivides_bands_and_stays_closed() {
    let mut entities = rectangle(10);
    entities.push(path(
        20,
        vec![p3(0.0, 0.0, 0.0), p3(0.0, 0.0, 5.0), p3(3.0, 3.0, 5.0)],
    ));
    let (mut app, mut session) = app_with(entities);
    set_twist(&mut session, 360.0);
    select(&mut session, &[10, 11, 12, 13, 20]);
    let outcome = run(&mut app, &mut session).expect("SWEEP bent twist");
    assert!(outcome
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code == "sweep.approx_twist"));
    let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
    let solid = drawing
        .entities()
        .find(|entity| entity.object.type_key == "AcDb3dSolid")
        .expect("the swept solid");
    let SemanticGeometry::Body3d(body) = &solid.geometry else {
        panic!("not a body");
    };
    assert_eq!(
        body.exact_brep().expect("exact").shells[0].faces.len(),
        42,
        "two caps + five subdivided bands of four triangulated quads"
    );
}

#[test]
fn a_twist_that_needs_too_many_bands_is_refused_as_a_fold() {
    let mut entities = rectangle(10);
    entities.push(path(20, vec![p3(0.0, 0.0, 0.0), p3(0.0, 0.0, 5.0)]));
    let (mut app, mut session) = app_with(entities);
    set_twist(&mut session, 1800.0);
    select(&mut session, &[10, 11, 12, 13, 20]);
    let error = run(&mut app, &mut session).expect_err("five-turn twist");
    assert!(format!("{error}").contains("sweep.twist_fold"), "{error}");
}

#[test]
fn the_twist_parameter_refuses_a_value_beyond_ten_turns() {
    let (_app, mut session) = app_with(rectangle(10));
    let error = session
        .set_tool_parameter(ToolParameter::SweepTwist, ToolValue::Number(3700.0))
        .expect_err("out of range");
    assert!(format!("{error}").contains("sweepTwist"), "{error}");
}

#[test]
fn a_backward_path_with_twist_is_still_refused() {
    let mut entities = rectangle(10);
    entities.push(path(
        20,
        vec![p3(0.0, 0.0, 0.0), p3(0.0, 0.0, 5.0), p3(0.0, 0.0, 2.0)],
    ));
    let (mut app, mut session) = app_with(entities);
    set_twist(&mut session, 90.0);
    select(&mut session, &[10, 11, 12, 13, 20]);
    let error = run(&mut app, &mut session).expect_err("backward twisted path");
    assert!(
        format!("{error}").contains("sweep.path_reversal"),
        "{error}"
    );
}

fn guide_ring(id: u128, factor: f64) -> DbEntity {
    path(
        id,
        vec![
            p3(-2.0 * factor, -factor, 0.0),
            p3(2.0 * factor, -factor, 0.0),
            p3(2.0 * factor, factor, 0.0),
            p3(-2.0 * factor, factor, 0.0),
        ],
    )
}

#[test]
fn a_guide_maps_each_profile_vertex_to_its_guide_vertex() {
    let mut entities = rectangle(10);
    entities.push(path(20, vec![p3(0.0, 0.0, 0.0), p3(0.0, 0.0, 5.0)]));
    entities.push(guide_ring(30, 2.0));
    let (mut app, mut session) = app_with(entities);
    select(&mut session, &[10, 11, 12, 13, 20, 30]);
    let outcome = run(&mut app, &mut session).expect("SWEEP guide");
    assert!(outcome
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code == "sweep.guide_mapped"));
    assert!(!outcome
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code == "sweep.guide_scaled"));
    let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
    let solid = drawing
        .entities()
        .find(|entity| entity.object.type_key == "AcDb3dSolid")
        .expect("the swept solid");
    let SemanticGeometry::Body3d(body) = &solid.geometry else {
        panic!("not a body");
    };
    assert_eq!(
        body.exact_brep().expect("exact").shells[0].faces.len(),
        10,
        "two caps + one band of four triangulated quads"
    );
    let points = brep_points(body);
    assert!(
        has_point(&points, p3(2.0, -1.0, 0.0)),
        "the start section is the profile"
    );
    assert!(
        has_point(&points, p3(4.0, -2.0, 5.0)),
        "the end section is the corresponding guide vertex"
    );
}

#[test]
fn a_guide_with_a_different_vertex_count_is_refused_by_name() {
    let mut entities = rectangle(10);
    entities.push(path(20, vec![p3(0.0, 0.0, 0.0), p3(0.0, 0.0, 5.0)]));
    entities.push(path(
        30,
        vec![p3(-3.0, -1.0, 0.0), p3(3.0, -1.0, 0.0), p3(0.0, 1.0, 0.0)],
    ));
    let (mut app, mut session) = app_with(entities);
    select(&mut session, &[10, 11, 12, 13, 20, 30]);
    let error = run(&mut app, &mut session).expect_err("three-point guide");
    assert!(
        format!("{error}").contains("sweep.guide_vertex_count"),
        "{error}"
    );
}

#[test]
fn a_closed_guide_is_refused_by_name() {
    let mut entities = rectangle(10);
    entities.push(path(20, vec![p3(0.0, 0.0, 0.0), p3(0.0, 0.0, 5.0)]));
    entities.push(path(
        30,
        vec![
            p3(-4.0, -2.0, 0.0),
            p3(4.0, -2.0, 0.0),
            p3(4.0, 2.0, 0.0),
            p3(-4.0, -2.0, 0.0),
        ],
    ));
    let (mut app, mut session) = app_with(entities);
    select(&mut session, &[10, 11, 12, 13, 20, 30]);
    let error = run(&mut app, &mut session).expect_err("closed guide");
    assert!(format!("{error}").contains("sweep.guide_closed"), "{error}");
}

#[test]
fn a_non_coplanar_guide_is_refused_by_name() {
    let mut entities = rectangle(10);
    entities.push(path(20, vec![p3(0.0, 0.0, 0.0), p3(0.0, 0.0, 5.0)]));
    entities.push(path(
        30,
        vec![
            p3(-4.0, -2.0, 0.5),
            p3(4.0, -2.0, 0.5),
            p3(4.0, 2.0, 0.5),
            p3(-4.0, 2.0, 0.5),
        ],
    ));
    let (mut app, mut session) = app_with(entities);
    select(&mut session, &[10, 11, 12, 13, 20, 30]);
    let error = run(&mut app, &mut session).expect_err("non-coplanar guide");
    assert!(
        format!("{error}").contains("sweep.guide_not_coplanar"),
        "{error}"
    );
}

#[test]
fn a_guide_and_twist_compose() {
    let mut entities = rectangle(10);
    entities.push(path(20, vec![p3(0.0, 0.0, 0.0), p3(0.0, 0.0, 5.0)]));
    entities.push(guide_ring(30, 2.0));
    let (mut app, mut session) = app_with(entities);
    set_twist(&mut session, 90.0);
    select(&mut session, &[10, 11, 12, 13, 20, 30]);
    let outcome = run(&mut app, &mut session).expect("SWEEP guide + twist");
    assert!(outcome
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code == "sweep.guide_mapped"));
    assert!(outcome
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code == "sweep.approx_twist"));
    let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
    let solid = drawing
        .entities()
        .find(|entity| entity.object.type_key == "AcDb3dSolid")
        .expect("the swept solid");
    let SemanticGeometry::Body3d(body) = &solid.geometry else {
        panic!("not a body");
    };
    assert_eq!(
        body.exact_brep().expect("exact").shells[0].faces.len(),
        10,
        "two caps + four twisted bands split into triangles"
    );
}

fn exact_body(id: u128, brep: BrepData) -> DbEntity {
    ent(
        id,
        SemanticGeometry::Body3d(Box::new(Body3d {
            kind: BodyKind::Solid,
            exact: BodyExact::Exact(Box::new(brep)),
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

fn box_body(id: u128) -> DbEntity {
    exact_body(id, super::solids::unit_box())
}

fn whole(id: u128) -> SelectionRef {
    SelectionRef {
        document: DocumentId(1),
        entity: EntityId(id),
        instance: InstancePath::default(),
        sub_element: None,
    }
}

fn face(id: u128, key: &str) -> SelectionRef {
    SelectionRef {
        document: DocumentId(1),
        entity: EntityId(id),
        instance: InstancePath::default(),
        sub_element: Some(SubElementId {
            source_key: key.into(),
            topology_revision: Revision(0),
        }),
    }
}

#[test]
fn a_planar_face_sub_element_is_the_sweep_profile() {
    let mut entities = vec![box_body(10)];
    entities.push(path(
        20,
        vec![p3(0.5, 0.5, 1.0), p3(0.5, 0.5, 4.0), p3(2.0, 1.6, 4.5)],
    ));
    let (mut app, mut session) = app_with(entities);
    session
        .selection
        .replace(vec![face(10, "brep:face:0/1"), whole(20)]);
    let outcome = run(&mut app, &mut session).expect("SWEEP face profile");
    assert_eq!(outcome.objects.len(), 1);
    let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
    assert!(drawing.entity(EntityId(10)).is_some(), "source body stays");
    assert!(drawing.entity(EntityId(20)).is_some(), "path stays");
    let solid = drawing
        .entities()
        .find(|entity| entity.id != EntityId(10) && entity.object.type_key == "AcDb3dSolid")
        .expect("the swept solid");
    let SemanticGeometry::Body3d(body) = &solid.geometry else {
        panic!("not a body");
    };
    assert_eq!(
        body.exact_brep().expect("exact").shells[0].faces.len(),
        10,
        "two 4-edge caps + two bands of four quads"
    );
}

#[test]
fn a_non_planar_face_is_refused_by_name() {
    let (mut app, mut session) = app_with(vec![
        exact_body(10, super::solids::unsupported_surface_body()),
        path(
            20,
            vec![p3(0.0, 0.0, 0.0), p3(0.0, 0.0, 4.0), p3(2.0, 0.0, 4.0)],
        ),
    ]);
    session
        .selection
        .replace(vec![face(10, "brep:face:0/0"), whole(20)]);
    let error = run(&mut app, &mut session).expect_err("non-planar face");
    assert!(
        format!("{error}").contains("sweep.face_not_planar"),
        "{error}"
    );
}

#[test]
fn a_curved_face_boundary_is_refused_by_name() {
    let circle_face = BrepFace {
        id: 0,
        surface: BrepSurface::Plane {
            origin: p3(0.0, 0.0, 0.0),
            normal: p3(0.0, 0.0, 1.0),
            u_dir: p3(1.0, 0.0, 0.0),
        },
        reversed: false,
        loops: vec![BrepLoop {
            edges: vec![BrepCurve::Circle {
                center: p3(0.0, 0.0, 0.0),
                normal: p3(0.0, 0.0, 1.0),
                u_dir: p3(1.0, 0.0, 0.0),
                radius: 2.0,
            }],
        }],
        tolerance: None,
        domain: None,
    };
    let (mut app, mut session) = app_with(vec![
        exact_body(
            10,
            BrepData {
                shells: vec![BrepShell {
                    id: 0,
                    faces: vec![circle_face],
                }],
                placement: None,
                tolerance: None,
                kernel_record: None,
            },
        ),
        path(
            20,
            vec![p3(0.0, 0.0, 0.0), p3(0.0, 0.0, 4.0), p3(2.0, 0.0, 4.0)],
        ),
    ]);
    session
        .selection
        .replace(vec![face(10, "brep:face:0/0"), whole(20)]);
    let error = run(&mut app, &mut session).expect_err("curved face boundary");
    assert!(format!("{error}").contains("sweep.face_curved"), "{error}");
}

#[test]
fn a_compound_face_is_refused_by_name() {
    let mut face_body = super::solids::plane_face(
        0,
        &[
            p3(0.0, 0.0, 0.0),
            p3(4.0, 0.0, 0.0),
            p3(4.0, 4.0, 0.0),
            p3(0.0, 4.0, 0.0),
        ],
    );
    face_body.loops.push(BrepLoop {
        edges: vec![
            BrepCurve::Line {
                start: p3(1.0, 1.0, 0.0),
                end: p3(2.0, 1.0, 0.0),
            },
            BrepCurve::Line {
                start: p3(2.0, 1.0, 0.0),
                end: p3(2.0, 2.0, 0.0),
            },
            BrepCurve::Line {
                start: p3(2.0, 2.0, 0.0),
                end: p3(1.0, 1.0, 0.0),
            },
        ],
    });
    let (mut app, mut session) = app_with(vec![
        exact_body(
            10,
            BrepData {
                shells: vec![BrepShell {
                    id: 0,
                    faces: vec![face_body],
                }],
                placement: None,
                tolerance: None,
                kernel_record: None,
            },
        ),
        path(
            20,
            vec![p3(2.0, 2.0, 0.0), p3(2.0, 2.0, 4.0), p3(4.0, 2.0, 4.0)],
        ),
    ]);
    session
        .selection
        .replace(vec![face(10, "brep:face:0/0"), whole(20)]);
    let error = run(&mut app, &mut session).expect_err("compound face");
    assert!(
        format!("{error}").contains("sweep.face_compound"),
        "{error}"
    );
}

#[test]
fn a_mesh_sub_element_is_not_a_face_profile() {
    let (mut app, mut session) = app_with(vec![
        box_body(10),
        path(
            20,
            vec![p3(0.5, 0.5, 1.0), p3(0.5, 0.5, 4.0), p3(2.0, 0.5, 4.0)],
        ),
    ]);
    session
        .selection
        .replace(vec![face(10, "mesh:face:0/0"), whole(20)]);
    let error = run(&mut app, &mut session).expect_err("mesh sub-element");
    assert!(
        format!("{error}").contains("sweep.face_unsupported"),
        "{error}"
    );
}

fn set_law(session: &mut SessionState, value: f64) {
    session
        .set_tool_parameter(ToolParameter::SweepTwistLaw, ToolValue::Number(value))
        .expect("sweepTwistLaw");
}

fn signature(points: &[Point3]) -> Vec<(String, String, String)> {
    let mut signature: Vec<(String, String, String)> = points
        .iter()
        .map(|point| {
            (
                format!("{:.6}", point.x),
                format!("{:.6}", point.y),
                format!("{:.6}", point.z),
            )
        })
        .collect();
    signature.sort();
    signature
}

fn twisted_solid(app: &Application) -> Vec<(String, String, String)> {
    let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
    let solid = drawing
        .entities()
        .find(|entity| entity.object.type_key == "AcDb3dSolid")
        .expect("the swept solid");
    let SemanticGeometry::Body3d(body) = &solid.geometry else {
        panic!("not a body");
    };
    signature(&brep_points(body))
}

#[test]
fn a_per_segment_twist_law_differs_from_the_linear_default() {
    let entities = || {
        let mut entities = rectangle(10);
        entities.push(path(
            20,
            vec![p3(0.0, 0.0, 0.0), p3(0.0, 0.0, 1.0), p3(3.0, 3.0, 1.0)],
        ));
        entities
    };
    let (mut linear_app, mut linear_session) = app_with(entities());
    set_twist(&mut linear_session, 90.0);
    select(&mut linear_session, &[10, 11, 12, 13, 20]);
    run(&mut linear_app, &mut linear_session).expect("linear twist");
    let linear = twisted_solid(&linear_app);

    let (mut per_app, mut per_session) = app_with(entities());
    set_twist(&mut per_session, 90.0);
    set_law(&mut per_session, 1.0);
    select(&mut per_session, &[10, 11, 12, 13, 20]);
    let outcome = run(&mut per_app, &mut per_session).expect("per-segment twist");
    let message = outcome
        .diagnostics
        .iter()
        .find(|diagnostic| diagnostic.code == "sweep.approx_twist")
        .map(|diagnostic| diagnostic.message.clone())
        .expect("twist diagnostic");
    assert!(message.contains("per-segment"), "{message}");
    assert_ne!(
        linear,
        twisted_solid(&per_app),
        "equal segment shares must not reproduce arc-length-linear twist"
    );
}

#[test]
fn the_eased_twist_law_still_reaches_the_full_twist() {
    let mut entities = rectangle(10);
    entities.push(path(20, vec![p3(0.0, 0.0, 0.0), p3(0.0, 0.0, 5.0)]));
    let (mut app, mut session) = app_with(entities);
    set_twist(&mut session, 90.0);
    set_law(&mut session, 2.0);
    select(&mut session, &[10, 11, 12, 13, 20]);
    let outcome = run(&mut app, &mut session).expect("eased twist");
    let message = outcome
        .diagnostics
        .iter()
        .find(|diagnostic| diagnostic.code == "sweep.approx_twist")
        .map(|diagnostic| diagnostic.message.clone())
        .expect("twist diagnostic");
    assert!(message.contains("eased"), "{message}");
    let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
    let solid = drawing
        .entities()
        .find(|entity| entity.object.type_key == "AcDb3dSolid")
        .expect("the swept solid");
    let SemanticGeometry::Body3d(body) = &solid.geometry else {
        panic!("not a body");
    };
    assert!(
        has_point(&brep_points(body), p3(1.0, 2.0, 5.0)),
        "the end section must still carry the whole 90-degree twist"
    );
}

#[test]
fn the_twist_law_parameter_refuses_an_unknown_mode() {
    let (_app, mut session) = app_with(rectangle(10));
    let error = session
        .set_tool_parameter(ToolParameter::SweepTwistLaw, ToolValue::Number(3.0))
        .expect_err("unknown law");
    assert!(format!("{error}").contains("sweepTwistLaw"), "{error}");
}
