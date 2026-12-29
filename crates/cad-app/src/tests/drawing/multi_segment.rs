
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
