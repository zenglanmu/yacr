//! `LOFT`: two parallel closed profiles joined into an exact solid.

use super::*;
use crate::tests::inquiry::app_from_builder;

fn line(id: u128, start: Point3, end: Point3) -> DbEntity {
    ent(id, SemanticGeometry::Line { start, end }, id as i64)
}

fn polyline(id: u128, points: Vec<Point3>) -> DbEntity {
    let n = points.len();
    ent(
        id,
        SemanticGeometry::Polyline {
            points,
            bulges: vec![0.0; n],
            closed: true,
            width: 0.0,
        },
        id as i64,
    )
}

fn square(id: u128, half: f64, z: f64) -> DbEntity {
    polyline(
        id,
        vec![
            p3(-half, -half, z),
            p3(half, -half, z),
            p3(half, half, z),
            p3(-half, half, z),
        ],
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

fn run(
    app: &mut Application,
    session: &mut SessionState,
    payload: CommandPayload,
) -> CadResult<CommandOutcome> {
    app.execute(
        session,
        Command {
            schema_version: 1,
            id: CommandId::Extended(ExtendedCommandId::Loft),
            document: DocumentId(1),
            viewport: ViewportId(1),
            payload,
        },
    )
}

fn refs(session: &SessionState) -> CommandPayload {
    CommandPayload::ProfileRefs(session.selection.refs().to_vec())
}

#[test]
fn loft_joins_two_parallel_squares_into_a_six_face_solid_and_undoes() {
    let (mut app, mut session) = app_with(vec![square(10, 5.0, 0.0), square(20, 3.0, 5.0)]);
    select(&mut session, &[10, 20]);
    let payload = refs(&session);
    let before = app.workspace.documents[&DocumentId(1)].drawing.revision();
    let outcome = run(&mut app, &mut session, payload).expect("LOFT");
    assert_eq!(outcome.objects.len(), 1);
    let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
    assert_eq!(drawing.revision(), Revision(before.0 + 1));
    assert!(drawing.entity(EntityId(10)).is_some(), "profiles stay");
    assert!(drawing.entity(EntityId(20)).is_some(), "profiles stay");
    let solid = drawing
        .entities()
        .find(|entity| entity.object.type_key == "AcDb3dSolid")
        .expect("the lofted solid");
    let SemanticGeometry::Body3d(body) = &solid.geometry else {
        panic!("not a body");
    };
    let brep = body.exact_brep().expect("exact solid");
    assert_eq!(brep.shells.len(), 1);
    assert_eq!(brep.shells[0].faces.len(), 6, "two caps + four sides");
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
fn loft_refuses_mismatched_counts_and_a_single_profile_but_accepts_skewed_planes() {
    let (mut app, mut session) = app_with(vec![
        square(10, 5.0, 0.0),
        polyline(
            20,
            vec![p3(0.0, 0.0, 5.0), p3(3.0, 0.0, 5.0), p3(0.0, 3.0, 5.0)],
        ),
        polyline(
            30,
            vec![
                p3(0.0, 0.0, 5.0),
                p3(6.0, 0.0, 5.0),
                p3(6.0, 6.0, 6.0),
                p3(0.0, 6.0, 6.0),
            ],
        ),
    ]);
    select(&mut session, &[10, 20]);
    let payload = refs(&session);
    let error = run(&mut app, &mut session, payload).expect_err("3 vs 4 vertices");
    assert!(format!("{error}").contains("loft.vertex_count"), "{error}");
    select(&mut session, &[10, 30]);
    let payload = refs(&session);
    let outcome = run(&mut app, &mut session, payload).expect("skewed planes");
    assert_eq!(outcome.objects.len(), 1);
    assert!(outcome
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code == "loft.skewed_sections"));
    select(&mut session, &[10]);
    let payload = refs(&session);
    let error = run(&mut app, &mut session, payload).expect_err("one profile");
    assert!(format!("{error}").contains("loft.profile_count"), "{error}");
}

#[test]
fn loft_joins_three_sections_into_two_bands() {
    let (mut app, mut session) = app_with(vec![
        square(10, 5.0, 0.0),
        square(20, 4.0, 5.0),
        square(30, 3.0, 10.0),
    ]);
    select(&mut session, &[10, 20, 30]);
    let payload = refs(&session);
    let outcome = run(&mut app, &mut session, payload).expect("LOFT");
    assert_eq!(outcome.objects.len(), 1);
    let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
    let solid = drawing
        .entities()
        .find(|entity| entity.object.type_key == "AcDb3dSolid")
        .expect("the lofted solid");
    let SemanticGeometry::Body3d(body) = &solid.geometry else {
        panic!("not a body");
    };
    let brep = body.exact_brep().expect("exact solid");
    assert_eq!(
        brep.shells[0].faces.len(),
        10,
        "two caps + two 4-quad bands"
    );
}

#[test]
fn a_third_section_with_a_different_vertex_count_is_refused() {
    let (mut app, mut session) = app_with(vec![
        square(10, 5.0, 0.0),
        polyline(
            20,
            vec![p3(0.0, 0.0, 5.0), p3(3.0, 0.0, 5.0), p3(0.0, 3.0, 5.0)],
        ),
        square(30, 3.0, 10.0),
    ]);
    select(&mut session, &[10, 20, 30]);
    let payload = refs(&session);
    let error = run(&mut app, &mut session, payload).expect_err("3 vs 4 vertices");
    assert!(format!("{error}").contains("loft.vertex_count"), "{error}");
}

fn circle(id: u128, z: f64, radius: f64) -> DbEntity {
    ent(
        id,
        SemanticGeometry::Circle {
            center: p3(0.0, 0.0, z),
            normal: p3(0.0, 0.0, 1.0),
            radius,
        },
        id as i64,
    )
}

#[test]
fn loft_samples_two_circles_into_a_polygonal_approximation() {
    let (mut app, mut session) = app_with(vec![circle(10, 0.0, 5.0), circle(20, 5.0, 3.0)]);
    select(&mut session, &[10, 20]);
    let payload = refs(&session);
    let outcome = run(&mut app, &mut session, payload).expect("LOFT circles");
    assert_eq!(outcome.objects.len(), 1);
    assert!(
        outcome
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == "loft.approx_section"),
        "a sampled circle must be labelled approximate"
    );
    let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
    let solid = drawing
        .entities()
        .find(|entity| entity.object.type_key == "AcDb3dSolid")
        .expect("the lofted solid");
    let SemanticGeometry::Body3d(body) = &solid.geometry else {
        panic!("not a body");
    };
    assert_eq!(
        body.exact_brep().expect("exact").shells[0].faces.len(),
        50,
        "two 48-gon caps + 48 side quads"
    );
}

#[test]
fn a_lone_partial_ellipse_is_an_open_profile() {
    let (mut app, mut session) = app_with(vec![
        circle(10, 0.0, 5.0),
        ent(
            20,
            SemanticGeometry::Ellipse {
                center: p3(0.0, 0.0, 5.0),
                normal: p3(0.0, 0.0, 1.0),
                major_axis: p3(3.0, 0.0, 0.0),
                ratio: 0.5,
                start: 0.0,
                sweep: 2.0,
            },
            20,
        ),
    ]);
    select(&mut session, &[10, 20]);
    let payload = refs(&session);
    let error = run(&mut app, &mut session, payload).expect_err("partial ellipse alone is open");
    assert!(format!("{error}").contains("loft.profile_open"), "{error}");
}

fn arc(id: u128, center: Point3, radius: f64, start: f64, sweep: f64) -> DbEntity {
    ent(
        id,
        SemanticGeometry::Arc {
            center,
            normal: p3(0.0, 0.0, 1.0),
            radius,
            start,
            sweep,
        },
        id as i64,
    )
}

fn stadium(id: u128, z: f64) -> Vec<DbEntity> {
    let p = |x: f64, y: f64| p3(x, y, z);
    vec![
        line(id, p(-2.0, -1.0), p(2.0, -1.0)),
        arc(
            id + 1,
            p(2.0, 0.0),
            1.0,
            -std::f64::consts::FRAC_PI_2,
            std::f64::consts::PI,
        ),
        line(id + 2, p(2.0, 1.0), p(-2.0, 1.0)),
        arc(
            id + 3,
            p(-2.0, 0.0),
            1.0,
            std::f64::consts::FRAC_PI_2,
            std::f64::consts::PI,
        ),
    ]
}

#[test]
fn loft_samples_a_closed_arc_chain_into_a_polygonal_approximation() {
    let mut entities = stadium(10, 0.0);
    entities.extend(stadium(20, 5.0));
    let (mut app, mut session) = app_with(entities);
    select(&mut session, &[10, 11, 12, 13, 20, 21, 22, 23]);
    let payload = refs(&session);
    let outcome = run(&mut app, &mut session, payload).expect("LOFT stadium");
    assert!(outcome
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code == "loft.approx_section"));
    let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
    let solid = drawing
        .entities()
        .find(|entity| entity.object.type_key == "AcDb3dSolid")
        .expect("the lofted solid");
    let SemanticGeometry::Body3d(body) = &solid.geometry else {
        panic!("not a body");
    };
    assert_eq!(
        body.exact_brep().expect("exact").shells[0].faces.len(),
        36,
        "two caps + 34 sampled side quads"
    );
}

#[test]
fn loft_samples_partial_ellipses_into_a_closed_ring() {
    let mut entities = Vec::new();
    for (base, z) in [(10u128, 0.0), (20u128, 5.0)] {
        for (offset, start) in [(0u128, 0.0), (1u128, std::f64::consts::PI)] {
            entities.push(ent(
                base + offset,
                SemanticGeometry::Ellipse {
                    center: p3(0.0, 0.0, z),
                    normal: p3(0.0, 0.0, 1.0),
                    major_axis: p3(3.0, 0.0, 0.0),
                    ratio: 0.5,
                    start,
                    sweep: std::f64::consts::PI,
                },
                (base + offset) as i64,
            ));
        }
    }
    let (mut app, mut session) = app_with(entities);
    select(&mut session, &[10, 11, 20, 21]);
    let payload = refs(&session);
    let outcome = run(&mut app, &mut session, payload).expect("LOFT partial ellipses");
    assert!(outcome
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code == "loft.approx_section"));
    let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
    let solid = drawing
        .entities()
        .find(|entity| entity.object.type_key == "AcDb3dSolid")
        .expect("the lofted solid");
    let SemanticGeometry::Body3d(body) = &solid.geometry else {
        panic!("not a body");
    };
    assert_eq!(
        body.exact_brep().expect("exact").shells[0].faces.len(),
        34,
        "two caps + 32 sampled side quads"
    );
}

#[test]
fn a_non_planar_side_quad_is_split_into_two_triangles() {
    let (mut app, mut session) = app_with(vec![
        square(10, 5.0, 0.0),
        polyline(
            20,
            vec![
                p3(-5.0, 0.0, 5.0),
                p3(0.0, -5.0, 5.0),
                p3(5.0, 0.0, 5.0),
                p3(0.0, 5.0, 5.0),
            ],
        ),
    ]);
    select(&mut session, &[10, 20]);
    let payload = refs(&session);
    let outcome = run(&mut app, &mut session, payload).expect("rotated square");
    assert!(outcome
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code == "loft.approx_side"));
    let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
    let solid = drawing
        .entities()
        .find(|entity| entity.object.type_key == "AcDb3dSolid")
        .expect("the lofted solid");
    let SemanticGeometry::Body3d(body) = &solid.geometry else {
        panic!("not a body");
    };
    assert_eq!(
        body.exact_brep().expect("exact").shells[0].faces.len(),
        10,
        "two caps + four side bands split into two triangles each"
    );
}

fn tilted_square(id: u128) -> DbEntity {
    polyline(
        id,
        vec![
            p3(-5.0, -5.0, 5.0),
            p3(5.0, -5.0, 5.0),
            p3(5.0, 5.0, 6.0),
            p3(-5.0, 5.0, 6.0),
        ],
    )
}

#[test]
fn loft_joins_skewed_planes_through_planar_side_quads() {
    let (mut app, mut session) = app_with(vec![square(10, 5.0, 0.0), tilted_square(20)]);
    select(&mut session, &[10, 20]);
    let payload = refs(&session);
    let outcome = run(&mut app, &mut session, payload).expect("skewed LOFT");
    assert!(outcome
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code == "loft.skewed_sections"));
    assert!(
        !outcome
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == "loft.approx_side"),
        "this tilt keeps every side quad planar"
    );
    let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
    let solid = drawing
        .entities()
        .find(|entity| entity.object.type_key == "AcDb3dSolid")
        .expect("the lofted solid");
    let SemanticGeometry::Body3d(body) = &solid.geometry else {
        panic!("not a body");
    };
    assert_eq!(
        body.exact_brep().expect("exact").shells[0].faces.len(),
        6,
        "two caps + four planar side quads"
    );
}

#[test]
fn loft_refuses_sections_that_project_to_the_same_station() {
    let (mut app, mut session) = app_with(vec![
        square(10, 5.0, 0.0),
        polyline(
            20,
            vec![
                p3(-5.0, 0.0, -5.0),
                p3(5.0, 0.0, -5.0),
                p3(5.0, 0.0, 5.0),
                p3(-5.0, 0.0, 5.0),
            ],
        ),
    ]);
    select(&mut session, &[10, 20]);
    let payload = refs(&session);
    let error = run(&mut app, &mut session, payload).expect_err("same station");
    assert!(format!("{error}").contains("loft.section_order"), "{error}");
}
