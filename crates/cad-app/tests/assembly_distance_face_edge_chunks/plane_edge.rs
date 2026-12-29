use cad_domain::{
    Body3d, BodyDisplay, BodyExact, BodyKind, BrepData, BrepFace, BrepPlacement, BrepShell,
    BrepSurface, CadError, Completeness, DatabaseId, EntityId, InstancePath, LayerId, Mesh,
    ObjectId, Point3, Precision, Revision, SelectionRef, SemanticGeometry, SpaceId, SubElementId,
};

type BodyPlacement = ([[f64; 3]; 3], Point3, f64);
type Edge = (Point3, Point3);
type DistanceRefsCase<'a> = ([(u128, Option<&'a str>); 2], &'a str);

/// The canonical persisted key of a mesh body's first triangle edge (0 -> 1).
const EDGE: &str = "mesh:edge-vertices:0:1";
/// The B-rep face key used by the planar face body.
const FACE: &str = "brep:face:0/0";

fn p(x: f64, y: f64, z: f64) -> Point3 {
    Point3 { x, y, z }
}

fn add(a: Point3, b: Point3) -> Point3 {
    p(a.x + b.x, a.y + b.y, a.z + b.z)
}

fn sub(a: Point3, b: Point3) -> Point3 {
    p(a.x - b.x, a.y - b.y, a.z - b.z)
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

/// One solid body whose display mesh is a single triangle; the `0:1` edge runs
/// from `start` to `end`, so its supporting line has midpoint `(start+end)/2`
/// and unit direction `unit(end-start)`. `side` is the third vertex offset
/// from `start`.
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

/// Fixture bodies:
/// - 100: plane `z = 0` with normal `+Z` (face 0)
/// - 101: mesh edge 0:1 along `+X` at `z = 8`, anchor `(5, 0, 8)` (positive side)
/// - 102: mesh edge 0:1 along `+X` at `z = -4`, anchor `(5, 0, -4)` (negative side)
/// - 103: mesh edge 0:1 along `+Z` at `z = 3`, anchor `(0, 0, 5.5)` (not parallel)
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
        plane_body(100, [0.0, 0.0, 0.0], [0.0, 0.0, 1.0]),
        edge_body(101, p(0.0, 0.0, 8.0), p(10.0, 0.0, 8.0), p(0.0, 0.0, 1.0)),
        edge_body(102, p(0.0, 0.0, -4.0), p(10.0, 0.0, -4.0), p(0.0, 0.0, 1.0)),
        edge_body(103, p(0.0, 0.0, 3.0), p(0.0, 0.0, 8.0), p(1.0, 0.0, 0.0)),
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

/// The world anchor and unit normal of a planar face.
fn plane_face(controller: &HostController, id: u128, face_id: u32) -> (Point3, Point3) {
    let drawing = controller.drawing().expect("drawing");
    let entity = drawing.entity(EntityId(id)).expect("body");
    let SemanticGeometry::Body3d(body) = &entity.geometry else {
        panic!("not a body");
    };
    let BodyExact::Exact(brep) = &body.exact else {
        panic!("not an exact body");
    };
    let face = brep
        .shells
        .iter()
        .flat_map(|shell| &shell.faces)
        .find(|face| face.id == face_id)
        .expect("planar face");
    let BrepSurface::Plane { origin, normal, .. } = &face.surface else {
        panic!("face {face_id} is not a plane");
    };
    let placement = brep.placement.unwrap_or_else(BrepPlacement::identity);
    let normal = if face.reversed {
        p(-normal.x, -normal.y, -normal.z)
    } else {
        *normal
    };
    let anchor = placement.apply(*origin);
    let normal = unit(placement.apply_direction(normal));
    (anchor, normal)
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

fn assert_translated_only(
    before: &BodyPlacement,
    after: &BodyPlacement,
    delta: Point3,
    label: &str,
) {
    assert_same_matrix(&before.0, &after.0, label);
    approx_point(sub(after.1, before.1), delta, label);
    approx(before.2, after.2, label);
}

/// The signed distance from the edge anchor to the plane along the normal.
fn signed_edge_plane_distance(edge_anchor: Point3, plane: (Point3, Point3)) -> f64 {
    dot(sub(edge_anchor, plane.0), plane.1)
}

fn assert_edge_plane_distance(controller: &HostController, edge: u128, wanted: f64, label: &str) {
    let plane = plane_face(controller, 100, 0);
    let anchor = body_edge(controller, edge).0;
    approx(signed_edge_plane_distance(anchor, plane), wanted, label);
}

#[test]
fn a_plane_edge_distance_moves_the_second_edge_and_flips_and_undoes() {
    let mut controller = controller_with(database());
    let plane_before = body_placement(&controller, 100);
    let edge_before = body_placement(&controller, 101);
    let depth = undo_depth(&controller);
    let (edge_anchor, edge_dir) = body_edge(&controller, 101);
    approx_point(edge_anchor, p(5.0, 0.0, 8.0), "anchor");
    approx_point(edge_dir, p(1.0, 0.0, 0.0), "dir");
    approx(
        signed_edge_plane_distance(edge_anchor, plane_face(&controller, 100, 0)),
        8.0,
        "d",
    );

    select(&mut controller, &[(100, Some(FACE)), (101, Some(EDGE))]);
    let outcome = distance(&mut controller, 5.0).expect("MATE DISTANCE 5");
    assert!(has_diagnostic(&outcome, "assembly.mate.applied"));
    let row = &controller.session.assembly_mates[0];
    assert_eq!(row.kind, MateKind::Distance);
    assert_eq!(row.value, Some(5.0));
    assert!(!row.flipped);
    assert_eq!(row.components, vec![EntityId(100), EntityId(101)]);
    assert_eq!(
        row.sub_elements,
        vec![Some(FACE.to_string()), Some(EDGE.to_string())]
    );

    let (edge_anchor_after, edge_dir_after) = body_edge(&controller, 101);
    approx_point(edge_anchor_after, p(5.0, 0.0, 5.0), "z=5");
    approx_point(edge_dir_after, edge_dir, "dir");
    approx(
        dot(edge_dir_after, plane_face(&controller, 100, 0).1).abs(),
        0.0,
        "parallel",
    );
    assert_edge_plane_distance(&controller, 101, 5.0, "d=5");
    assert_same_placement(&plane_before, &body_placement(&controller, 100), "plane");
    assert_translated_only(
        &edge_before,
        &body_placement(&controller, 101),
        p(0.0, 0.0, -3.0),
        "edge",
    );
    assert_eq!(undo_depth(&controller), depth + 1, "undo");

    let settled = distance(&mut controller, 5.0).expect("settled");
    assert!(settled.objects.is_empty(), "no-op");
    assert_eq!(undo_depth(&controller), depth + 1, "undo");

    let outcome = mateflip(&mut controller).expect("MATEFLIP");
    assert!(has_diagnostic(&outcome, "mateflip.applied"));
    assert!(controller.session.assembly_mates[0].flipped);
    approx_point(body_edge(&controller, 101).0, p(5.0, 0.0, -5.0), "z=-5");
    approx_point(body_edge(&controller, 101).1, edge_dir, "dir");
    assert_edge_plane_distance(&controller, 101, -5.0, "d=-5");
    assert_same_placement(&plane_before, &body_placement(&controller, 100), "plane");

    let settled = distance(&mut controller, 5.0).expect("settled");
    assert!(settled.objects.is_empty(), "no-op");
    approx(body_edge(&controller, 101).0.z, -5.0, "z=-5");

    let back = mateflip(&mut controller).expect("MATEFLIP back");
    assert!(has_diagnostic(&back, "mateflip.applied"));
    assert!(!controller.session.assembly_mates[0].flipped);
    approx(body_edge(&controller, 101).0.z, 5.0, "z=5");

    mateflip(&mut controller).expect("third MATEFLIP");
    approx(body_edge(&controller, 101).0.z, -5.0, "z=-5");
    let depth_before_undo = undo_depth(&controller);
    execute(&mut controller, CommandId::Undo, CommandPayload::None).expect("UNDO");
    assert_eq!(undo_depth(&controller), depth_before_undo - 1);
    approx(body_edge(&controller, 101).0.z, 5.0, "z=5");
    assert!(controller.session.assembly_mates[0].flipped, "flag");
    assert_same_placement(&plane_before, &body_placement(&controller, 100), "plane");
}

#[test]
fn an_edge_plane_distance_moves_the_second_plane_and_flips() {
    let mut controller = controller_with(database());
    let edge_before = body_placement(&controller, 101);
    let plane_before = body_placement(&controller, 100);
    let depth = undo_depth(&controller);

    select(&mut controller, &[(101, Some(EDGE)), (100, Some(FACE))]);
    let outcome = distance(&mut controller, 5.0).expect("MATE DISTANCE 5");
    assert!(has_diagnostic(&outcome, "assembly.mate.applied"));
    let row = &controller.session.assembly_mates[0];
    assert_eq!(row.kind, MateKind::Distance);
    assert_eq!(row.value, Some(5.0));
    assert_eq!(row.components, vec![EntityId(101), EntityId(100)]);
    assert_eq!(
        row.sub_elements,
        vec![Some(EDGE.to_string()), Some(FACE.to_string())]
    );

    approx_point(plane_face(&controller, 100, 0).0, p(0.0, 0.0, 3.0), "z=3");
    approx_point(
        plane_face(&controller, 100, 0).1,
        p(0.0, 0.0, 1.0),
        "normal",
    );
    assert_edge_plane_distance(&controller, 101, 5.0, "d=5");
    assert_same_placement(&edge_before, &body_placement(&controller, 101), "edge");
    approx_point(body_edge(&controller, 101).0, p(5.0, 0.0, 8.0), "edge z=8");
    assert_translated_only(
        &plane_before,
        &body_placement(&controller, 100),
        p(0.0, 0.0, 3.0),
        "plane",
    );
    assert_eq!(undo_depth(&controller), depth + 1, "undo");

    let settled = distance(&mut controller, 5.0).expect("settled");
    assert!(settled.objects.is_empty(), "no-op");

    let outcome = mateflip(&mut controller).expect("MATEFLIP");
    assert!(has_diagnostic(&outcome, "mateflip.applied"));
    assert!(controller.session.assembly_mates[0].flipped);
    approx_point(plane_face(&controller, 100, 0).0, p(0.0, 0.0, 13.0), "z=13");
    assert_edge_plane_distance(&controller, 101, -5.0, "d=-5");
    assert_same_placement(&edge_before, &body_placement(&controller, 101), "edge");
    let settled = distance(&mut controller, 5.0).expect("settled");
    assert!(settled.objects.is_empty(), "no-op");
    approx(plane_face(&controller, 100, 0).0.z, 13.0, "z=13");

    mateflip(&mut controller).expect("MATEFLIP back");
    assert!(!controller.session.assembly_mates[0].flipped);
    approx(plane_face(&controller, 100, 0).0.z, 3.0, "z=3");
    assert_edge_plane_distance(&controller, 101, 5.0, "d=5");
}
