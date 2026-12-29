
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
