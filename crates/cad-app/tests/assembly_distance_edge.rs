//! Distance mates between two linear mesh edges: the second component is
//! translated along the common perpendicular of the two unit edge directions
//! (for parallel edges, along their perpendicular separation) so the shortest
//! supporting-line distance is the value on the side the second edge is on.
//! Edges keep their directions (no rotation) and the segment endpoints do not
//! bound the distance — the references are infinite supporting lines, so a
//! skew pair uses the common perpendicular and a parallel pair uses their
//! perpendicular separation. `MATEFLIP` moves the second component to the other
//! side once and keeps the row's toggled flag; the steady-state solver keeps
//! the stored side on reopen and on later solves. A zero distance has no other
//! side and refuses `MATEFLIP`; collinear/coincident edges have no unique
//! separation direction and are refused without writing. A linear mesh edge
//! and a spherical centre are a line/centre distance
//! (`assembly_distance_line_center.rs`); a planar face and a parallel linear
//! edge are a face/edge distance (`assembly_distance_face_edge.rs`); a planar
//! face and a non-parallel edge, edge/axis and the other mixed combinations
//! stay refused under `assembly.mate.distance_reference`.

use std::sync::Arc;

use cad_app::host::HostController;
use cad_app::{
    AssemblyMateSpec, Command, CommandId, CommandOutcome, CommandPayload, PersistenceState,
    SelectionSet,
};
use cad_db::{DbEntity, DbObject, DrawingDatabase, DrawingDatabaseBuilder, Layer};
use cad_domain::assembly::MateKind;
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
/// The B-rep face key used by the plane, cylinder-axis and sphere bodies.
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

/// One solid body whose face 0 is a cylinder along `axis` and face 1 is a plane.
fn cylinder_body(id: u128, origin: [f64; 3], axis: [f64; 3]) -> DbEntity {
    let o = p(origin[0], origin[1], origin[2]);
    let ax = unit(p(axis[0], axis[1], axis[2]));
    let helper = if ax.x.abs() < 0.9 {
        p(1.0, 0.0, 0.0)
    } else {
        p(0.0, 1.0, 0.0)
    };
    let u = unit(cross(ax, helper));
    let faces = vec![
        BrepFace {
            id: 0,
            surface: BrepSurface::Cylinder {
                origin: o,
                axis: ax,
                ref_dir: u,
                radius: 3.0,
            },
            reversed: false,
            loops: Vec::new(),
            tolerance: None,
            domain: None,
        },
        planar_face(1, o, u, unit(cross(ax, u))),
    ];
    let vertices = vec![o, add(o, scale(ax, 10.0)), add(o, scale(u, 5.0))];
    body(id, faces, vertices)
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
/// - 211: cylindrical axis (along +Z) for the edge/axis refusal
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
        cylinder_body(211, [20.0, 0.0, 4.0], [0.0, 0.0, 1.0]),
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

#[test]
fn skew_edges_distance_moves_along_the_common_perpendicular_only() {
    let mut controller = controller_with(database());
    let first_before = body_placement(&controller, 200);
    let second_before = body_placement(&controller, 203);
    let depth_before = undo_depth(&controller);
    let (first_anchor, first_direction) = body_edge(&controller, 200);
    let (second_anchor_before, second_direction) = body_edge(&controller, 203);
    let n = unit(cross(first_direction, second_direction));
    approx_point(n, p(0.0, -1.0, 0.0), "the common perpendicular is -Y");
    approx(
        dot(sub(second_anchor_before, first_anchor), n),
        -4.0,
        "initial signed offset",
    );
    assert!(
        length(cross(first_direction, second_direction)) > 1e-6,
        "edges are skew"
    );

    select(&mut controller, &[(200, Some(EDGE)), (203, Some(EDGE))]);
    let outcome = distance(&mut controller, 2.0).expect("MATE DISTANCE 2");
    assert!(has_diagnostic(&outcome, "assembly.mate.applied"));
    assert_eq!(controller.session.assembly_mates.len(), 1);
    assert_eq!(controller.session.assembly_mates[0].value, Some(2.0));

    let (second_anchor, second_direction_after) = body_edge(&controller, 203);
    approx(
        dot(sub(second_anchor, first_anchor), n),
        -2.0,
        "the signed distance along -Y is -2",
    );
    approx_point(
        second_anchor,
        p(0.0, 2.0, 5.0),
        "only the Y coordinate of the second anchor changes",
    );
    approx_point(
        second_direction_after,
        second_direction,
        "the second edge keeps its direction",
    );
    // Shortest distance via |(a2-a1)·(d1×d2)| / |d1×d2|.
    let cross_len = length(cross(first_direction, second_direction_after));
    let shortest = dot(
        sub(second_anchor, first_anchor),
        cross(first_direction, second_direction_after),
    )
    .abs()
        / cross_len;
    assert!(cross_len > 1e-6, "the edges stay skew");
    approx(shortest, 2.0, "the shortest supporting-line distance is 2");
    assert_same_placement(
        &first_before,
        &body_placement(&controller, 200),
        "the first component stays put",
    );
    let second_after = body_placement(&controller, 203);
    assert_same_matrix(
        &second_before.0,
        &second_after.0,
        "a skew edge distance only translates",
    );
    approx_point(
        sub(second_after.1, second_before.1),
        p(0.0, -2.0, 0.0),
        "the placement moves by (0, -2, 0)",
    );
    assert_eq!(undo_depth(&controller), depth_before + 1, "one undo step");

    // MATEFLIP moves the second edge to y=-2 (signed +2 along the same -Y).
    let outcome = mateflip(&mut controller).expect("MATEFLIP");
    assert!(has_diagnostic(&outcome, "mateflip.applied"));
    assert!(controller.session.assembly_mates[0].flipped);
    let (flipped_anchor, flipped_direction) = body_edge(&controller, 203);
    approx(
        dot(sub(flipped_anchor, first_anchor), n),
        2.0,
        "the flipped side is +2 along -Y",
    );
    let flipped_shortest = dot(
        sub(flipped_anchor, first_anchor),
        cross(first_direction, flipped_direction),
    )
    .abs()
        / length(cross(first_direction, flipped_direction));
    approx(
        flipped_shortest,
        2.0,
        "the flipped shortest distance is still 2",
    );

    // A settled solve keeps the flipped side.
    let settled = distance(&mut controller, 2.0).expect("settled flipped distance");
    assert!(settled.objects.is_empty());
    approx(
        body_edge(&controller, 203).0.y,
        -2.0,
        "the steady solve keeps y=-2",
    );
    assert!(controller.session.assembly_mates[0].flipped);

    // Flipping back returns to y=2 and undo restores the pre-flip geometry.
    let back = mateflip(&mut controller).expect("MATEFLIP back");
    assert!(has_diagnostic(&back, "mateflip.applied"));
    assert!(!controller.session.assembly_mates[0].flipped);
    approx(
        body_edge(&controller, 203).0.y,
        2.0,
        "second flip back to y=2",
    );
    mateflip(&mut controller).expect("third MATEFLIP");
    execute(&mut controller, CommandId::Undo, CommandPayload::None).expect("UNDO");
    approx(
        body_edge(&controller, 203).0.y,
        2.0,
        "undo restores the pre-flip side",
    );
    assert!(controller.session.assembly_mates[0].flipped);
    assert_same_placement(
        &first_before,
        &body_placement(&controller, 200),
        "the first component stays put",
    );
}

#[test]
fn zero_edge_distance_coincides_or_intersects_and_refuses_mateflip() {
    // Parallel edges at separation 8 -> 0: the supporting lines coincide.
    let mut controller = controller_with(database());
    let first_before = body_placement(&controller, 200);
    select(&mut controller, &[(200, Some(EDGE)), (201, Some(EDGE))]);
    distance(&mut controller, 0.0).expect("MATE DISTANCE 0");
    let (first_anchor, _) = body_edge(&controller, 200);
    let (second_anchor, _) = body_edge(&controller, 201);
    approx(
        second_anchor.y,
        first_anchor.y,
        "the parallel supporting lines coincide at y=0",
    );
    assert_edge_distance(&controller, 200, 201, 0.0, "coincident lines");
    assert_same_placement(
        &first_before,
        &body_placement(&controller, 200),
        "the first component is unchanged",
    );
    let depth_before = undo_depth(&controller);
    let second_after = body_placement(&controller, 201);
    let error = mateflip(&mut controller).expect_err("zero distance has no other side");
    assert!(
        matches!(
            error,
            CadError::InvalidInput(ref message)
                if message.contains(
                    "mateflip.unsupported_reference: the last distance mate has no flipped solution"
                )
        ),
        "{error}"
    );
    assert!(!controller.session.assembly_mates[0].flipped);
    assert_eq!(undo_depth(&controller), depth_before, "zero writes");
    assert_same_placement(
        &second_after,
        &body_placement(&controller, 201),
        "the second component is unchanged by the refused flip",
    );

    // Skew edges at distance 4 -> 0: the supporting lines intersect.
    let mut controller = controller_with(database());
    select(&mut controller, &[(200, Some(EDGE)), (203, Some(EDGE))]);
    distance(&mut controller, 0.0).expect("MATE DISTANCE 0");
    let (first_anchor, first_direction) = body_edge(&controller, 200);
    let (second_anchor, second_direction) = body_edge(&controller, 203);
    assert_edge_distance(&controller, 200, 203, 0.0, "intersecting lines");
    let n = unit(cross(first_direction, second_direction));
    approx(
        dot(sub(second_anchor, first_anchor), n),
        0.0,
        "the second anchor lies on the first line at the common perpendicular",
    );
}

#[test]
fn distance_refuses_edge_axis_and_degenerate_edges_without_writing() {
    let mut controller = controller_with(database());
    let bodies = [200u128, 201, 203, 204, 205, 211];
    let placements = |controller: &HostController| -> Vec<BodyPlacement> {
        bodies
            .iter()
            .map(|id| body_placement(controller, *id))
            .collect()
    };
    let before = placements(&controller);
    let depth_before = undo_depth(&controller);
    let cases: [DistanceRefsCase<'_>; 6] = [
        ([(200, Some(EDGE)), (211, Some(FACE))], "edge-axis"),
        ([(211, Some(FACE)), (200, Some(EDGE))], "axis-edge"),
        ([(200, Some(EDGE)), (204, Some(EDGE))], "collinear edges"),
        ([(204, Some(EDGE)), (200, Some(EDGE))], "collinear reversed"),
        ([(200, Some(EDGE)), (205, Some(EDGE))], "coincident edges"),
        (
            [(205, Some(EDGE)), (200, Some(EDGE))],
            "coincident reversed",
        ),
    ];
    for (refs, label) in cases {
        select(&mut controller, &refs);
        let error = distance(&mut controller, 5.0).expect_err(label);
        assert!(
            matches!(
                error,
                CadError::InvalidInput(ref message)
                    if message.contains("assembly.mate.distance_reference")
            ),
            "{label}: {error}"
        );
        assert!(
            controller.session.assembly_mates.is_empty(),
            "{label}: no mate row is recorded"
        );
        assert_eq!(
            undo_depth(&controller),
            depth_before,
            "{label}: a refused distance writes no undo record"
        );
        let after = placements(&controller);
        for (index, id) in bodies.iter().enumerate() {
            assert_same_placement(
                &before[index],
                &after[index],
                &format!("{label}: body {id} is untouched"),
            );
        }
    }
}

#[test]
fn edge_distance_keeps_the_value_and_element_rejections() {
    let mut controller = controller_with(database());
    let before_a = body_placement(&controller, 200);
    let before_b = body_placement(&controller, 201);
    let depth_before = undo_depth(&controller);
    select(&mut controller, &[(200, Some(EDGE)), (201, Some(EDGE))]);
    for (value, label) in [
        (None, "missing value"),
        (Some(-5.0), "negative value"),
        (Some(f64::NAN), "NaN value"),
        (Some(f64::INFINITY), "infinite value"),
    ] {
        let error = mate(&mut controller, MateKind::Distance, value).expect_err(label);
        assert!(
            matches!(
                error,
                CadError::InvalidInput(ref message)
                    if message.contains("assembly.mate.invalid_value")
            ),
            "{label}: {error}"
        );
        assert!(controller.session.assembly_mates.is_empty(), "{label}");
        assert_eq!(undo_depth(&controller), depth_before, "{label}");
    }
    select(
        &mut controller,
        &[(200, Some(EDGE)), (201, Some(EDGE)), (203, Some(EDGE))],
    );
    let error = distance(&mut controller, 5.0).expect_err("three elements");
    assert!(
        matches!(
            error,
            CadError::InvalidInput(ref message)
                if message.contains("assembly.mate.needs_two_components")
        ),
        "{error}"
    );
    assert!(controller.session.assembly_mates.is_empty());
    assert_eq!(undo_depth(&controller), depth_before);
    assert_same_placement(
        &before_a,
        &body_placement(&controller, 200),
        "body 200 untouched",
    );
    assert_same_placement(
        &before_b,
        &body_placement(&controller, 201),
        "body 201 untouched",
    );
}

#[test]
fn a_flipped_edge_distance_mate_survives_reopen_on_the_saved_side() {
    let mut controller = controller_with(database());
    select(&mut controller, &[(200, Some(EDGE)), (201, Some(EDGE))]);
    distance(&mut controller, 5.0).expect("MATE DISTANCE 5");
    mateflip(&mut controller).expect("MATEFLIP");
    assert!(controller.session.assembly_mates[0].flipped);
    let (first_anchor, _) = body_edge(&controller, 200);
    let (saved_anchor, saved_direction) = body_edge(&controller, 201);
    approx_point(
        saved_anchor,
        p(25.0, -5.0, 0.0),
        "flipped onto the negative Y side",
    );
    approx_point(
        saved_direction,
        p(1.0, 0.0, 0.0),
        "the saved edge direction",
    );

    let snapshot = controller.snapshot_document().expect("snapshot");
    let rows = snapshot
        .tables
        .get(cad_db::TableKind::Mates)
        .expect("mates table");
    assert_eq!(rows[0]["kind"], "distance");
    assert_eq!(rows[0]["value"], serde_json::json!(5.0));
    assert_eq!(rows[0]["flipped"], serde_json::json!(true));
    assert_eq!(
        rows[0]["sub_elements"],
        serde_json::json!(["mesh:edge-vertices:0:1", "mesh:edge-vertices:0:1"])
    );
    assert_eq!(rows[0]["components"], serde_json::json!([200, 201]));

    let mut reopened = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    reopened
        .install_snapshot(
            &snapshot,
            PersistenceState::untitled(),
            Some("distance edge".into()),
        )
        .expect("install");
    assert_eq!(reopened.session.assembly_mates.len(), 1);
    assert_eq!(reopened.session.assembly_mates[0].kind, MateKind::Distance);
    assert_eq!(reopened.session.assembly_mates[0].value, Some(5.0));
    assert!(reopened.session.assembly_mates[0].flipped);
    let (reopened_first, _) = body_edge(&reopened, 200);
    let (reopened_anchor, reopened_direction) = body_edge(&reopened, 201);
    approx_point(
        reopened_anchor,
        p(25.0, -5.0, 0.0),
        "reopen solves on the saved flipped side",
    );
    approx_point(reopened_anchor, saved_anchor, "reopen keeps the anchor");
    approx_point(
        reopened_first,
        first_anchor,
        "reopen keeps the first anchor",
    );
    approx_point(
        reopened_direction,
        saved_direction,
        "reopen keeps the edge direction",
    );
    assert_edge_distance(&reopened, 200, 201, 5.0, "reopened edges at 5");

    // The reopened row resolves to two edges again and re-solves as a no-op on
    // the saved side.
    select(&mut reopened, &[(200, Some(EDGE)), (201, Some(EDGE))]);
    let depth = undo_depth(&reopened);
    let again = distance(&mut reopened, 5.0).expect("settled reopened distance");
    assert!(
        again.objects.is_empty(),
        "the reopened pair is already settled"
    );
    assert_eq!(undo_depth(&reopened), depth);
    assert_eq!(reopened.session.assembly_mates.len(), 1);
    approx(
        body_edge(&reopened, 201).0.y,
        -5.0,
        "the settled solve keeps the flipped side",
    );
}
