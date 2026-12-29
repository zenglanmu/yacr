use cad_domain::{
    Body3d, BodyDisplay, BodyExact, BodyKind, BrepData, BrepFace, BrepPlacement, BrepShell,
    BrepSurface, CadError, Completeness, DatabaseId, EntityId, InstancePath, LayerId, Mesh,
    ObjectId, Point3, Precision, Revision, SelectionRef, SemanticGeometry, SpaceId, SubElementId,
};

type BodyPlacement = ([[f64; 3]; 3], Point3, f64);
type Edge = (Point3, Point3);
type DistanceRefsCase<'a> = ([(u128, Option<&'a str>); 2], &'a str);

/// The canonical persisted key of the mesh body's first triangle edge (0 -> 1).
const EDGE: &str = "mesh:edge-vertices:0:1";

fn p(x: f64, y: f64, z: f64) -> Point3 {
    Point3 { x, y, z }
}

fn add(a: Point3, b: Point3) -> Point3 {
    p(a.x + b.x, a.y + b.y, a.z + b.z)
}

fn sub(a: Point3, b: Point3) -> Point3 {
    p(a.x - b.x, a.y - b.y, a.z - b.z)
}

fn scale(v: Point3, factor: f64) -> Point3 {
    p(v.x * factor, v.y * factor, v.z * factor)
}

fn dot(a: Point3, b: Point3) -> f64 {
    a.x * b.x + a.y * b.y + a.z * b.z
}

fn cross(a: Point3, b: Point3) -> Point3 {
    p(
        a.y * b.z - a.z * b.y,
        a.z * b.x - a.x * b.z,
        a.x * b.y - a.y * b.x,
    )
}

fn length(v: Point3) -> f64 {
    v.x.hypot(v.y).hypot(v.z)
}

fn unit(v: Point3) -> Point3 {
    let len = length(v);
    p(v.x / len, v.y / len, v.z / len)
}

fn approx(actual: f64, expected: f64, label: &str) {
    assert!(
        (actual - expected).abs() < 1e-9,
        "{label}: got {actual}, wanted {expected}"
    );
}

fn approx_point(actual: Point3, expected: Point3, label: &str) {
    approx(actual.x, expected.x, label);
    approx(actual.y, expected.y, label);
    approx(actual.z, expected.z, label);
}

fn planar_face(id: u32, origin: Point3, normal: Point3, u_dir: Point3) -> BrepFace {
    BrepFace {
        id,
        surface: BrepSurface::Plane {
            origin,
            normal,
            u_dir,
        },
        reversed: false,
        loops: Vec::new(),
        tolerance: None,
        domain: None,
    }
}

fn body(id: u128, faces: Vec<BrepFace>, vertices: Vec<Point3>) -> DbEntity {
    DbEntity {
        object: DbObject {
            id: ObjectId(id),
            type_key: "AcDb3dSolid".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(id),
        layer: LayerId(0),
        space: SpaceId::Model,
        geometry: SemanticGeometry::Body3d(Box::new(Body3d {
            kind: BodyKind::Solid,
            exact: BodyExact::Exact(Box::new(BrepData {
                shells: vec![BrepShell { id: 0, faces }],
                placement: None,
                tolerance: None,
                kernel_record: None,
            })),
            display: BodyDisplay {
                mesh: Mesh {
                    vertices,
                    triangles: vec![[0, 1, 2]],
                    normals: Vec::new(),
                    face_sources: Vec::new(),
                    colors: Vec::new(),
                    uvs: Vec::new(),
                    texture: None,
                    pbr: None,
                },
                edges: Vec::new(),
                tolerance: None,
                precision: Precision::Analytic,
                completeness: Completeness::Complete,
            },
        })),
        draw_order: id as i64,
    }
}

/// One solid body (one planar face, so `BodyKind::Solid` passes validation)
/// whose display mesh is a single triangle; the `0:1` edge runs from `start` to
/// `end`, so its supporting line has midpoint `(start+end)/2` and unit
/// direction `unit(end-start)`. `side` is the third vertex offset from `start`.
fn edge_body(id: u128, start: Point3, end: Point3, side: Point3) -> DbEntity {
    let u = unit(sub(end, start));
    let normal = unit(cross(u, side));
    let third = add(start, side);
    body(
        id,
        vec![planar_face(0, start, normal, u)],
        vec![start, end, third],
    )
}

/// One solid body whose face 0 is the plane through `origin` with unit normal.
fn plane_body(id: u128, origin: [f64; 3], normal: [f64; 3]) -> DbEntity {
    let o = p(origin[0], origin[1], origin[2]);
    let n = unit(p(normal[0], normal[1], normal[2]));
    let helper = if n.x.abs() < 0.9 {
        p(1.0, 0.0, 0.0)
    } else {
        p(0.0, 1.0, 0.0)
    };
    let u = unit(cross(n, helper));
    let vertices = vec![o, add(o, u), add(o, n)];
    body(id, vec![planar_face(0, o, n, u)], vertices)
}

/// One solid body whose face 0 is a sphere centred at `center`.
fn sphere_body(id: u128, center: [f64; 3], radius: f64) -> DbEntity {
    let c = p(center[0], center[1], center[2]);
    let faces = vec![
        BrepFace {
            id: 0,
            surface: BrepSurface::Sphere {
                center: c,
                radius,
                u_dir: p(1.0, 0.0, 0.0),
                pole: p(0.0, 0.0, 1.0),
            },
            reversed: false,
            loops: Vec::new(),
            tolerance: None,
            domain: None,
        },
        planar_face(1, c, p(0.0, 0.0, 1.0), p(1.0, 0.0, 0.0)),
    ];
    body(
        id,
        faces,
        vec![c, p(c.x + radius, c.y, c.z), p(c.x, c.y + radius, c.z)],
    )
}

/// Fixture bodies:
/// - 200: mesh edge 0:1 along +X through (0, 0, 0), anchor (5, 0, 0)
/// - 201: mesh edge 0:1 along +X through (20, 8, 0), anchor (25, 8, 0)
///   (parallel to 200, separation 8 along +Y)
/// - 203: mesh edge 0:1 along +Z through (0, 4, 0), anchor (0, 4, 5)
///   (skew to 200, common-perpendicular separation 4 along Y)
/// - 204: mesh edge 0:1 along +X collinear with 200's line, anchor (5.5, 0, 0)
/// - 205: mesh edge 0:1 along +X coincident with 200's segment
/// - 210: planar face (normal +Z) parallel to edge 200's line (the face/edge
///   pair is covered by `assembly_distance_face_edge`)
/// - 212: spherical centre (line/centre distance fixture)
fn database() -> DrawingDatabase {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .expect("layer");
    let bodies = vec![
        edge_body(200, p(0.0, 0.0, 0.0), p(10.0, 0.0, 0.0), p(0.0, 0.0, 1.0)),
        edge_body(201, p(20.0, 8.0, 0.0), p(30.0, 8.0, 0.0), p(0.0, 0.0, 1.0)),
        edge_body(203, p(0.0, 4.0, 0.0), p(0.0, 4.0, 10.0), p(1.0, 0.0, 0.0)),
        edge_body(204, p(3.0, 0.0, 0.0), p(8.0, 0.0, 0.0), p(0.0, 0.0, 1.0)),
        edge_body(205, p(0.0, 0.0, 0.0), p(10.0, 0.0, 0.0), p(0.0, 0.0, 1.0)),
        plane_body(210, [0.0, 0.0, 5.0], [0.0, 0.0, 1.0]),
        sphere_body(212, [12.0, 3.0, 5.0], 2.0),
    ];
    for entity in bodies {
        builder.insert_entity(entity).expect("body");
    }
    builder.finish().expect("database")
}

fn install(controller: &mut HostController, drawing: DrawingDatabase) {
    let document = controller.document_id;
    controller
        .application
        .workspace
        .documents
        .get_mut(&document)
        .expect("document")
        .drawing = Arc::new(drawing);
}

fn controller_with(drawing: DrawingDatabase) -> HostController {
    let mut controller = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    install(&mut controller, drawing);
    controller
}

fn select(controller: &mut HostController, refs: &[(u128, Option<&str>)]) {
    let document = controller.document_id;
    controller.session.selection =
        SelectionSet::from_refs(refs.iter().map(|(entity, key)| SelectionRef {
            document,
            entity: EntityId(*entity),
            instance: InstancePath::default(),
            sub_element: key.map(|key| SubElementId {
                source_key: key.to_string(),
                topology_revision: Revision(0),
            }),
        }));
}

fn execute(
    controller: &mut HostController,
    id: CommandId,
    payload: CommandPayload,
) -> Result<CommandOutcome, CadError> {
    let document = controller.document_id;
    let viewport = controller.viewport_id;
    controller.application.execute(
        &mut controller.session,
        Command {
            schema_version: 1,
            id,
            document,
            viewport,
            payload,
        },
    )
}

fn mate(
    controller: &mut HostController,
    kind: MateKind,
    value: Option<f64>,
) -> Result<CommandOutcome, CadError> {
    execute(
        controller,
        CommandId::Mate,
        CommandPayload::Mate(AssemblyMateSpec { kind, value }),
    )
}

fn distance(controller: &mut HostController, value: f64) -> Result<CommandOutcome, CadError> {
    mate(controller, MateKind::Distance, Some(value))
}

fn mateflip(controller: &mut HostController) -> Result<CommandOutcome, CadError> {
    execute(controller, CommandId::MateFlip, CommandPayload::None)
}

fn undo_depth(controller: &HostController) -> usize {
    let document = controller.document_id;
    controller
        .application
        .history
        .get(&document)
        .map(|history| history.undo_depth())
        .unwrap_or(0)
}

fn has_diagnostic(outcome: &CommandOutcome, code: &str) -> bool {
    outcome
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code == code)
}

fn applied_message(outcome: &CommandOutcome) -> &str {
    outcome
        .diagnostics
        .iter()
        .find(|diagnostic| diagnostic.code == "mateflip.applied")
        .map(|diagnostic| diagnostic.message.as_str())
        .expect("mateflip.applied")
}

/// The world anchor (edge midpoint) and unit direction of the body's `0:1`
/// mesh edge, read from the current display mesh vertices.
fn body_edge(controller: &HostController, id: u128) -> Edge {
    let drawing = controller.drawing().expect("drawing");
    let entity = drawing.entity(EntityId(id)).expect("body");
    let SemanticGeometry::Body3d(body) = &entity.geometry else {
        panic!("not a body");
    };
    let mesh = &body.display.mesh;
    let (start, end) = (mesh.vertices[0], mesh.vertices[1]);
    let anchor = Point3 {
        x: (start.x + end.x) * 0.5,
        y: (start.y + end.y) * 0.5,
        z: (start.z + end.z) * 0.5,
    };
    (anchor, unit(sub(end, start)))
}

/// The exact B-rep placement matrix, translation and scale of a body.
fn body_placement(controller: &HostController, id: u128) -> BodyPlacement {
    let drawing = controller.drawing().expect("drawing");
    let entity = drawing.entity(EntityId(id)).expect("body");
    let SemanticGeometry::Body3d(body) = &entity.geometry else {
        panic!("not a body");
    };
    let BodyExact::Exact(brep) = &body.exact else {
        panic!("not an exact body");
    };
    let placement = brep.placement.unwrap_or_else(BrepPlacement::identity);
    (placement.matrix, placement.translation, placement.scale)
}

fn assert_same_matrix(before: &[[f64; 3]; 3], after: &[[f64; 3]; 3], label: &str) {
    for row in 0..3 {
        for column in 0..3 {
            approx(before[row][column], after[row][column], label);
        }
    }
}

fn assert_same_placement(before: &BodyPlacement, after: &BodyPlacement, label: &str) {
    assert_same_matrix(&before.0, &after.0, label);
    approx_point(before.1, after.1, label);
    approx(before.2, after.2, label);
}

/// The shortest distance between two infinite lines (parallel or skew), from
/// their unit directions and anchor points.
fn line_distance(first: Edge, second: Edge) -> f64 {
    let offset = sub(second.0, first.0);
    let n = cross(first.1, second.1);
    let len = length(n);
    if len > 1e-12 {
        dot(offset, unit(n)).abs()
    } else {
        let along = dot(offset, first.1);
        length(sub(offset, scale(first.1, along)))
    }
}

fn assert_edge_distance(
    controller: &HostController,
    first: u128,
    second: u128,
    wanted: f64,
    label: &str,
) {
    let d = line_distance(body_edge(controller, first), body_edge(controller, second));
    approx(d, wanted, label);
}

#[test]
fn parallel_edges_distance_moves_only_the_second_along_the_separation() {
    let mut controller = controller_with(database());
    let first_before = body_placement(&controller, 200);
    let second_before = body_placement(&controller, 201);
    let depth_before = undo_depth(&controller);
    let (first_anchor, first_direction) = body_edge(&controller, 200);
    let (second_anchor_before, second_direction) = body_edge(&controller, 201);
    assert!(length(cross(first_direction, second_direction)) < 1e-12);
    approx_point(second_anchor_before, p(25.0, 8.0, 0.0), "initial anchor");

    select(&mut controller, &[(200, Some(EDGE)), (201, Some(EDGE))]);
    let outcome = distance(&mut controller, 5.0).expect("MATE DISTANCE 5");
    assert!(has_diagnostic(&outcome, "assembly.mate.applied"));
    assert_eq!(controller.session.assembly_mates.len(), 1);
    let row = &controller.session.assembly_mates[0];
    assert_eq!(row.kind, MateKind::Distance);
    assert_eq!(row.value, Some(5.0));
    assert!(!row.flipped);
    assert_eq!(
        row.sub_elements,
        vec![Some(EDGE.to_string()), Some(EDGE.to_string())]
    );

    let (second_anchor, _) = body_edge(&controller, 201);
    approx_point(second_anchor, p(25.0, 5.0, 0.0), "second anchor at y=5");
    assert_edge_distance(&controller, 200, 201, 5.0, "parallel edges at 5");
    let (first_anchor_after, first_direction_after) = body_edge(&controller, 200);
    approx_point(first_anchor_after, first_anchor, "first anchor");
    approx_point(first_direction_after, first_direction, "first direction");
    assert_same_placement(
        &first_before,
        &body_placement(&controller, 200),
        "the first component stays put",
    );
    let second_after = body_placement(&controller, 201);
    assert_same_matrix(
        &second_before.0,
        &second_after.0,
        "an edge distance mate only translates the second component",
    );
    approx_point(
        sub(second_after.1, second_before.1),
        p(0.0, -3.0, 0.0),
        "the placement moves by (0, -3, 0)",
    );
    approx_point(
        body_edge(&controller, 201).1,
        second_direction,
        "the second edge direction is unchanged",
    );
    assert_eq!(undo_depth(&controller), depth_before + 1, "one undo step");

    // Re-solving the settled pair writes nothing.
    let settled = distance(&mut controller, 5.0).expect("settled distance");
    assert!(
        settled.objects.is_empty(),
        "a settled edge distance is a no-op"
    );
    assert_eq!(controller.session.assembly_mates.len(), 1);
    assert_eq!(undo_depth(&controller), depth_before + 1);

    // MATEFLIP moves to the other side of the first edge: from y=+5 to y=-5.
    let outcome = mateflip(&mut controller).expect("MATEFLIP");
    assert!(has_diagnostic(&outcome, "mateflip.applied"));
    assert!(applied_message(&outcome).contains("flipped=true"));
    assert!(controller.session.assembly_mates[0].flipped);
    approx_point(
        body_edge(&controller, 201).0,
        p(25.0, -5.0, 0.0),
        "the flipped side is y=-5",
    );
    assert_edge_distance(&controller, 200, 201, 5.0, "flipped parallel edges at 5");

    // A settled solve keeps the flipped side.
    let settled = distance(&mut controller, 5.0).expect("settled flipped distance");
    assert!(
        settled.objects.is_empty(),
        "a settled flipped distance is a no-op"
    );
    approx(
        body_edge(&controller, 201).0.y,
        -5.0,
        "the steady solve keeps y=-5",
    );

    // The next flip returns to the original side.
    let back = mateflip(&mut controller).expect("MATEFLIP back");
    assert!(applied_message(&back).contains("flipped=false"));
    assert!(!controller.session.assembly_mates[0].flipped);
    approx(
        body_edge(&controller, 201).0.y,
        5.0,
        "the second flip returns to y=5",
    );

    // A further flip moves to the far side; undo restores the pre-flip
    // geometry while the session mate keeps its toggled flag.
    mateflip(&mut controller).expect("third MATEFLIP");
    approx(body_edge(&controller, 201).0.y, -5.0, "third flip");
    let depth_before_undo = undo_depth(&controller);
    execute(&mut controller, CommandId::Undo, CommandPayload::None).expect("UNDO");
    assert_eq!(undo_depth(&controller), depth_before_undo - 1);
    approx(
        body_edge(&controller, 201).0.y,
        5.0,
        "undo restores the pre-flip side",
    );
    assert!(
        controller.session.assembly_mates[0].flipped,
        "the session mate metadata is not part of the undo record"
    );
    assert_same_placement(
        &first_before,
        &body_placement(&controller, 200),
        "the first component is unchanged through the flips",
    );
}
