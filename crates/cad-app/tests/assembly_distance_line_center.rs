//! Distance mates between a linear reference (a cylindrical/conical B-rep face
//! axis or a linear mesh edge) and a spherical B-rep face centre: the
//! perpendicular point-to-supporting-line distance is the value, only the
//! second reference's component translates, and `MATEFLIP` targets the other
//! side of the line once. A centre on the line uses the deterministic
//! perpendicular (`cross(d, X)`, or `cross(d, Y)` when `d` is nearly parallel
//! to X); a `+Z` axis yields `+Y` and a `+X` edge yields `+Z`. A zero value
//! puts the centre on the line and refuses `MATEFLIP` without writing.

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
type Axis = (Point3, Point3);
type Edge = (Point3, Point3);

const FACE: &str = "brep:face:0/0";
const CYL: &str = "brep:face:0/0";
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

fn at(actual: Point3, x: f64, y: f64, z: f64, label: &str) {
    approx(actual.x, x, label);
    approx(actual.y, y, label);
    approx(actual.z, z, label);
}

/// Distance from `point` to the line through `anchor` along unit `axis`.
fn line_distance(point: Point3, anchor: Point3, axis: Point3) -> f64 {
    let delta = sub(point, anchor);
    let along = dot(delta, axis);
    length(sub(delta, scale(axis, along)))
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

/// One solid body whose face 0 is a cylinder along `axis` (radius 3).
fn cylinder_body(id: u128, origin: [f64; 3], axis: [f64; 3]) -> DbEntity {
    let o = p(origin[0], origin[1], origin[2]);
    let ax = unit(p(axis[0], axis[1], axis[2]));
    let helper = if ax.x.abs() < 0.9 {
        p(1.0, 0.0, 0.0)
    } else {
        p(0.0, 1.0, 0.0)
    };
    let u = unit(cross(ax, helper));
    let vertices = vec![o, add(o, scale(ax, 10.0)), add(o, scale(u, 5.0))];
    body(
        id,
        vec![BrepFace {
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
        }],
        vertices,
    )
}

/// One solid body whose face 0 is a sphere centred at `center` with `radius`.
fn sphere_body(id: u128, center: [f64; 3], radius: f64) -> DbEntity {
    let c = p(center[0], center[1], center[2]);
    let vertices = vec![c, p(c.x + radius, c.y, c.z), p(c.x, c.y + radius, c.z)];
    body(
        id,
        vec![BrepFace {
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
        }],
        vertices,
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

/// One solid body whose display mesh triangle edge `0:1` runs from `start` to
/// `end`; the supporting line has midpoint `(start + end) / 2` and unit
/// direction `unit(end - start)`.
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

/// 100: cylinder axis `+Z` through the origin; 101: sphere `(6, 0, 2)` (dist 6
/// from the axis along `+X`, dist 2 from edge 200 along `+Z`); 102: sphere
/// `(0, 0, 5)` on the axis; 103: plane `z = 0` normal `+Z`; 104: sphere
/// `(6, 0, 0)` on edge 200's line; 200: mesh edge `0:1` from `(0, 0, 0)` to
/// `(10, 0, 0)`.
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
        cylinder_body(100, [0.0, 0.0, 0.0], [0.0, 0.0, 1.0]),
        sphere_body(101, [6.0, 0.0, 2.0], 2.0),
        sphere_body(102, [0.0, 0.0, 5.0], 2.0),
        plane_body(103, [0.0, 0.0, 0.0], [0.0, 0.0, 1.0]),
        sphere_body(104, [6.0, 0.0, 0.0], 1.0),
        edge_body(200, p(0.0, 0.0, 0.0), p(10.0, 0.0, 0.0), p(0.0, 0.0, 1.0)),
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

/// A zero-distance flip is refused without writing anything.
fn flip_refused(controller: &mut HostController, label: &str) {
    let depth = undo_depth(controller);
    let error = mateflip(controller).expect_err(label);
    assert!(
        matches!(
            error,
            CadError::InvalidInput(ref message)
                if message.contains(
                    "mateflip.unsupported_reference: the last distance mate has no flipped solution"
                )
        ),
        "{label}: {error}"
    );
    assert_eq!(undo_depth(controller), depth, "{}", label);
}

/// The world anchor and unit direction of face 0's cylinder axis.
fn body_axis(controller: &HostController, id: u128) -> Axis {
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
        .find(|face| face.id == 0)
        .expect("face 0");
    let BrepSurface::Cylinder { origin, axis, .. } = &face.surface else {
        panic!("face 0 is not a cylinder");
    };
    let placement = brep.placement.unwrap_or_else(BrepPlacement::identity);
    (
        placement.apply(*origin),
        unit(placement.apply_direction(*axis)),
    )
}

/// The world centre of face 0's sphere.
fn sphere_center(controller: &HostController, id: u128) -> Point3 {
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
        .find(|face| face.id == 0)
        .expect("face 0");
    let BrepSurface::Sphere { center, .. } = &face.surface else {
        panic!("face 0 is not a sphere");
    };
    let placement = brep.placement.unwrap_or_else(BrepPlacement::identity);
    placement.apply(*center)
}

/// The world midpoint and unit direction of mesh edge `0:1`.
fn body_edge(controller: &HostController, id: u128) -> Edge {
    let drawing = controller.drawing().expect("drawing");
    let entity = drawing.entity(EntityId(id)).expect("body");
    let SemanticGeometry::Body3d(body) = &entity.geometry else {
        panic!("not a body");
    };
    let mesh = &body.display.mesh;
    let (start, end) = (mesh.vertices[0], mesh.vertices[1]);
    let anchor = p(
        (start.x + end.x) * 0.5,
        (start.y + end.y) * 0.5,
        (start.z + end.z) * 0.5,
    );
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

fn same_matrix(before: &[[f64; 3]; 3], after: &[[f64; 3]; 3], label: &str) {
    for row in 0..3 {
        for column in 0..3 {
            approx(before[row][column], after[row][column], label);
        }
    }
}

/// The two placements are identical (an untouched component).
fn same(before: &BodyPlacement, after: &BodyPlacement, label: &str) {
    same_matrix(&before.0, &after.0, label);
    at(after.1, before.1.x, before.1.y, before.1.z, label);
    approx(after.2, before.2, label);
}

/// The rotation and scale are unchanged (a pure translation).
fn rotation(before: &BodyPlacement, after: &BodyPlacement, label: &str) {
    same_matrix(&before.0, &after.0, label);
    approx(after.2, before.2, label);
}

#[test]
fn center_then_axis_distance_moves_the_axis_line() {
    let mut controller = controller_with(database());
    let axis_before = body_placement(&controller, 100);
    let sphere_before = body_placement(&controller, 101);
    let depth_before = undo_depth(&controller);
    let (anchor, dir) = body_axis(&controller, 100);
    let center = sphere_center(&controller, 101);
    at(center, 6.0, 0.0, 2.0, "start");
    approx(line_distance(center, anchor, dir), 6.0, "start dist");
    select(&mut controller, &[(101, Some(FACE)), (100, Some(CYL))]);
    let outcome = distance(&mut controller, 4.0).expect("MATE DISTANCE 4");
    assert!(has_diagnostic(&outcome, "assembly.mate.applied"));
    assert_eq!(controller.session.assembly_mates.len(), 1);
    let row = &controller.session.assembly_mates[0];
    assert_eq!(row.kind, MateKind::Distance);
    assert_eq!(row.value, Some(4.0));
    assert!(!row.flipped);
    assert_eq!(
        row.sub_elements,
        vec![Some(FACE.to_string()), Some(CYL.to_string())]
    );
    // The second reference is the axis: the axis component moves +2X.
    let (anchor_after, dir_after) = body_axis(&controller, 100);
    at(anchor_after, 2.0, 0.0, 0.0, "axis x=2");
    at(dir_after, 0.0, 0.0, 1.0, "axis dir");
    at(sphere_center(&controller, 101), 6.0, 0.0, 2.0, "sphere");
    let now = body_placement(&controller, 101);
    same(&sphere_before, &now, "sphere");
    let now = body_placement(&controller, 100);
    rotation(&axis_before, &now, "axis");
    approx(
        line_distance(center, anchor_after, dir_after),
        4.0,
        "dist 4",
    );
    approx(
        dot(sub(center, anchor_after), p(1.0, 0.0, 0.0)),
        4.0,
        "side +X",
    );
    assert_eq!(undo_depth(&controller), depth_before + 1);
    let settled = distance(&mut controller, 4.0).expect("settled");
    assert!(settled.objects.is_empty());
    assert_eq!(controller.session.assembly_mates.len(), 1);
    assert_eq!(undo_depth(&controller), depth_before + 1);
    // MATEFLIP targets -4 along +X: the axis moves to x = 10.
    let outcome = mateflip(&mut controller).expect("MATEFLIP");
    assert!(has_diagnostic(&outcome, "mateflip.applied"));
    assert!(applied_message(&outcome).contains("flipped=true"));
    assert!(controller.session.assembly_mates[0].flipped);
    let (flipped, dir) = body_axis(&controller, 100);
    at(flipped, 10.0, 0.0, 0.0, "flipped x=10");
    approx(line_distance(center, flipped, dir), 4.0, "flipped dist");
    approx(
        dot(sub(center, flipped), p(1.0, 0.0, 0.0)),
        -4.0,
        "flipped side",
    );
    let settled = distance(&mut controller, 4.0).expect("settled");
    assert!(settled.objects.is_empty());
    approx(body_axis(&controller, 100).0.x, 10.0, "stays x=10");
    let back = mateflip(&mut controller).expect("MATEFLIP back");
    assert!(applied_message(&back).contains("flipped=false"));
    assert!(!controller.session.assembly_mates[0].flipped);
    approx(body_axis(&controller, 100).0.x, 2.0, "back x=2");
    mateflip(&mut controller).expect("third flip");
    approx(body_axis(&controller, 100).0.x, 10.0, "third flip");
    let depth = undo_depth(&controller);
    execute(&mut controller, CommandId::Undo, CommandPayload::None).expect("UNDO");
    assert_eq!(undo_depth(&controller), depth - 1);
    approx(body_axis(&controller, 100).0.x, 2.0, "undo");
    assert!(controller.session.assembly_mates[0].flipped);
    let now = body_placement(&controller, 101);
    same(&sphere_before, &now, "sphere");
}

#[test]
fn axis_then_center_distance_moves_the_sphere_center() {
    let mut controller = controller_with(database());
    let axis_before = body_placement(&controller, 100);
    let sphere_before = body_placement(&controller, 101);
    let (anchor, dir) = body_axis(&controller, 100);
    select(&mut controller, &[(100, Some(CYL)), (101, Some(FACE))]);
    let outcome = distance(&mut controller, 4.0).expect("MATE DISTANCE 4");
    assert!(has_diagnostic(&outcome, "assembly.mate.applied"));
    assert_eq!(
        controller.session.assembly_mates[0].sub_elements,
        vec![Some(CYL.to_string()), Some(FACE.to_string())]
    );
    // The second reference is the sphere centre: it moves -2X to (4, 0, 2).
    at(sphere_center(&controller, 101), 4.0, 0.0, 2.0, "sphere");
    let after = body_axis(&controller, 100);
    at(after.0, anchor.x, anchor.y, anchor.z, "axis anchor");
    at(after.1, dir.x, dir.y, dir.z, "axis dir");
    let now = body_placement(&controller, 100);
    same(&axis_before, &now, "axis");
    let now = body_placement(&controller, 101);
    rotation(&sphere_before, &now, "sphere");
    let center = sphere_center(&controller, 101);
    approx(line_distance(center, anchor, dir), 4.0, "dist 4");
    let settled = distance(&mut controller, 4.0).expect("settled");
    assert!(settled.objects.is_empty());
    // MATEFLIP targets -4 along +X: the sphere centre moves to x = -4.
    let outcome = mateflip(&mut controller).expect("MATEFLIP");
    assert!(has_diagnostic(&outcome, "mateflip.applied"));
    assert!(controller.session.assembly_mates[0].flipped);
    let center = sphere_center(&controller, 101);
    at(center, -4.0, 0.0, 2.0, "flipped");
    approx(line_distance(center, anchor, dir), 4.0, "flipped dist");
    approx(
        dot(sub(center, anchor), p(1.0, 0.0, 0.0)),
        -4.0,
        "flipped side",
    );
    let settled = distance(&mut controller, 4.0).expect("settled");
    assert!(settled.objects.is_empty());
    approx(sphere_center(&controller, 101).x, -4.0, "stays x=-4");
    let _back = mateflip(&mut controller).expect("MATEFLIP back");
    assert!(!controller.session.assembly_mates[0].flipped);
    at(sphere_center(&controller, 101), 4.0, 0.0, 2.0, "back");
    let now = body_placement(&controller, 100);
    same(&axis_before, &now, "axis");
}

#[test]
fn edge_center_distance_moves_either_component() {
    // Edge first, centre second: the sphere centre moves +1Z to z = 3.
    let mut controller = controller_with(database());
    let edge_before = body_placement(&controller, 200);
    let sphere_before = body_placement(&controller, 101);
    select(&mut controller, &[(200, Some(EDGE)), (101, Some(FACE))]);
    distance(&mut controller, 3.0).expect("MATE DISTANCE 3");
    let (anchor, dir) = body_edge(&controller, 200);
    at(anchor, 5.0, 0.0, 0.0, "edge anchor");
    let center = sphere_center(&controller, 101);
    at(center, 6.0, 0.0, 3.0, "sphere");
    approx(line_distance(center, anchor, dir), 3.0, "dist 3");
    approx(dot(sub(center, anchor), p(0.0, 0.0, 1.0)), 3.0, "side +Z");
    let now = body_placement(&controller, 200);
    same(&edge_before, &now, "edge");
    let now = body_placement(&controller, 101);
    rotation(&sphere_before, &now, "sphere");
    // Centre first, edge second: the edge body moves -1Z to z = -1.
    let mut controller = controller_with(database());
    let edge_before = body_placement(&controller, 200);
    let sphere_before = body_placement(&controller, 101);
    select(&mut controller, &[(101, Some(FACE)), (200, Some(EDGE))]);
    distance(&mut controller, 3.0).expect("MATE DISTANCE 3");
    let (anchor, dir) = body_edge(&controller, 200);
    at(anchor, 5.0, 0.0, -1.0, "edge anchor");
    let center = sphere_center(&controller, 101);
    at(center, 6.0, 0.0, 2.0, "sphere");
    approx(line_distance(center, anchor, dir), 3.0, "dist 3");
    approx(dot(sub(center, anchor), p(0.0, 0.0, 1.0)), 3.0, "side +Z");
    let now = body_placement(&controller, 101);
    same(&sphere_before, &now, "sphere");
    let now = body_placement(&controller, 200);
    rotation(&edge_before, &now, "edge");
}

#[test]
fn zero_distance_puts_the_center_on_the_line_and_refuses_mateflip() {
    // Centre first, axis second: the axis moves +6X through the centre.
    let mut controller = controller_with(database());
    let sphere_before = body_placement(&controller, 101);
    select(&mut controller, &[(101, Some(FACE)), (100, Some(CYL))]);
    distance(&mut controller, 0.0).expect("MATE DISTANCE 0");
    let (anchor, dir) = body_axis(&controller, 100);
    at(anchor, 6.0, 0.0, 0.0, "axis x=6");
    let center = sphere_center(&controller, 101);
    approx(line_distance(center, anchor, dir), 0.0, "on axis");
    at(center, 6.0, 0.0, 2.0, "sphere");
    let now = body_placement(&controller, 101);
    same(&sphere_before, &now, "sphere");
    flip_refused(&mut controller, "zero axis");
    assert!(!controller.session.assembly_mates[0].flipped);
    approx(body_axis(&controller, 100).0.x, 6.0, "refused flip");
    let settled = distance(&mut controller, 0.0).expect("settled");
    assert!(settled.objects.is_empty());
    // Centre first, edge second: the edge moves +2Z through the centre.
    let mut controller = controller_with(database());
    select(&mut controller, &[(101, Some(FACE)), (200, Some(EDGE))]);
    distance(&mut controller, 0.0).expect("MATE DISTANCE 0");
    let (anchor, dir) = body_edge(&controller, 200);
    at(anchor, 5.0, 0.0, 2.0, "edge z=2");
    let center = sphere_center(&controller, 101);
    approx(line_distance(center, anchor, dir), 0.0, "on edge");
    at(center, 6.0, 0.0, 2.0, "sphere");
    flip_refused(&mut controller, "zero edge");
}

#[test]
fn a_center_on_the_line_uses_the_deterministic_perpendicular() {
    // Sphere 102 at (0, 0, 5) lies on cylinder 100's +Z axis: +Y radial.
    let mut controller = controller_with(database());
    let axis_before = body_placement(&controller, 100);
    select(&mut controller, &[(100, Some(CYL)), (102, Some(FACE))]);
    distance(&mut controller, 3.0).expect("MATE DISTANCE 3");
    let center = sphere_center(&controller, 102);
    at(center, 0.0, 3.0, 5.0, "sphere +Y");
    let (anchor, dir) = body_axis(&controller, 100);
    at(anchor, 0.0, 0.0, 0.0, "anchor");
    approx(line_distance(center, anchor, dir), 3.0, "dist 3");
    approx(dot(sub(center, anchor), p(0.0, 1.0, 0.0)), 3.0, "side +Y");
    let now = body_placement(&controller, 100);
    same(&axis_before, &now, "axis");
    // Centre first, axis second: the axis moves -3Y.
    let mut controller = controller_with(database());
    select(&mut controller, &[(102, Some(FACE)), (100, Some(CYL))]);
    distance(&mut controller, 3.0).expect("MATE DISTANCE 3");
    let (anchor, dir) = body_axis(&controller, 100);
    at(anchor, 0.0, -3.0, 0.0, "axis y=-3");
    let center = sphere_center(&controller, 102);
    at(center, 0.0, 0.0, 5.0, "sphere");
    approx(line_distance(center, anchor, dir), 3.0, "dist 3");
    approx(dot(sub(center, anchor), p(0.0, 1.0, 0.0)), 3.0, "side +Y");
    // Sphere 104 at (6, 0, 0) lies on edge 200's +X line: +Z radial.
    let mut controller = controller_with(database());
    select(&mut controller, &[(200, Some(EDGE)), (104, Some(FACE))]);
    distance(&mut controller, 3.0).expect("MATE DISTANCE 3");
    let (anchor, dir) = body_edge(&controller, 200);
    let center = sphere_center(&controller, 104);
    at(center, 6.0, 0.0, 3.0, "sphere +Z");
    approx(line_distance(center, anchor, dir), 3.0, "dist 3");
    approx(dot(sub(center, anchor), p(0.0, 0.0, 1.0)), 3.0, "side +Z");
}

#[test]
fn a_line_center_distance_survives_reopen_on_the_saved_side() {
    let mut controller = controller_with(database());
    select(&mut controller, &[(100, Some(CYL)), (101, Some(FACE))]);
    distance(&mut controller, 4.0).expect("MATE DISTANCE 4");
    mateflip(&mut controller).expect("MATEFLIP");
    assert!(controller.session.assembly_mates[0].flipped);
    let center = sphere_center(&controller, 101);
    at(center, -4.0, 0.0, 2.0, "flipped");
    let (saved_anchor, saved_dir) = body_axis(&controller, 100);
    at(saved_anchor, 0.0, 0.0, 0.0, "axis anchor");
    at(saved_dir, 0.0, 0.0, 1.0, "axis dir");
    let snapshot = controller.snapshot_document().expect("snapshot");
    let rows = snapshot
        .tables
        .get(cad_db::TableKind::Mates)
        .expect("mates table");
    assert_eq!(rows[0]["kind"], "distance");
    assert_eq!(rows[0]["value"], serde_json::json!(4.0));
    assert_eq!(rows[0]["flipped"], serde_json::json!(true));
    assert_eq!(
        rows[0]["sub_elements"],
        serde_json::json!(["brep:face:0/0", "brep:face:0/0"])
    );
    assert_eq!(rows[0]["components"], serde_json::json!([100, 101]));
    let mut reopened = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    reopened
        .install_snapshot(
            &snapshot,
            PersistenceState::untitled(),
            Some("distance line centre".into()),
        )
        .expect("install");
    assert_eq!(reopened.session.assembly_mates.len(), 1);
    assert_eq!(reopened.session.assembly_mates[0].kind, MateKind::Distance);
    assert_eq!(reopened.session.assembly_mates[0].value, Some(4.0));
    assert!(reopened.session.assembly_mates[0].flipped);
    at(sphere_center(&reopened, 101), -4.0, 0.0, 2.0, "reopen");
    let (anchor, dir) = body_axis(&reopened, 100);
    at(
        anchor,
        saved_anchor.x,
        saved_anchor.y,
        saved_anchor.z,
        "anchor",
    );
    at(dir, saved_dir.x, saved_dir.y, saved_dir.z, "dir");
    let center = sphere_center(&reopened, 101);
    approx(line_distance(center, anchor, dir), 4.0, "reopen dist");
    select(&mut reopened, &[(100, Some(CYL)), (101, Some(FACE))]);
    let depth = undo_depth(&reopened);
    let again = distance(&mut reopened, 4.0).expect("settled reopened");
    assert!(again.objects.is_empty());
    assert_eq!(undo_depth(&reopened), depth);
    assert_eq!(reopened.session.assembly_mates.len(), 1);
    approx(sphere_center(&reopened, 101).x, -4.0, "stays -4");
}

#[test]
fn line_center_keeps_the_other_distance_combinations_and_rejections() {
    // Two spherical centres are still a valid distance pair.
    let mut controller = controller_with(database());
    select(&mut controller, &[(101, Some(FACE)), (102, Some(FACE))]);
    let outcome = distance(&mut controller, 5.0).expect("centre/centre");
    assert!(has_diagnostic(&outcome, "assembly.mate.applied"));
    assert_eq!(
        controller.session.assembly_mates[0].kind,
        MateKind::Distance
    );
    assert_eq!(controller.session.assembly_mates[0].value, Some(5.0));
    // A planar face and a spherical centre are still a valid pair.
    let mut controller = controller_with(database());
    select(&mut controller, &[(103, Some(FACE)), (101, Some(FACE))]);
    let outcome = distance(&mut controller, 4.0).expect("plane/centre");
    assert!(has_diagnostic(&outcome, "assembly.mate.applied"));
    at(sphere_center(&controller, 101), 6.0, 0.0, 4.0, "sphere z=4");
    // A planar face and a non-parallel axis are still refused without writing.
    let mut controller = controller_with(database());
    let axis_before = body_placement(&controller, 100);
    let plane_before = body_placement(&controller, 103);
    let depth_before = undo_depth(&controller);
    select(&mut controller, &[(100, Some(CYL)), (103, Some(FACE))]);
    let error = distance(&mut controller, 5.0).expect_err("non-parallel axis");
    assert!(
        matches!(
            error,
            CadError::InvalidInput(ref message)
                if message.contains("assembly.mate.distance_reference")
                    && message.contains(
                        "a cylindrical/conical axis or a linear edge reference and a spherical centre reference"
                    )
        ),
        "{error}"
    );
    assert!(controller.session.assembly_mates.is_empty());
    assert_eq!(undo_depth(&controller), depth_before);
    let now = body_placement(&controller, 100);
    same(&axis_before, &now, "axis");
    let now = body_placement(&controller, 103);
    same(&plane_before, &now, "plane");
    // The existing value and element rejections still hold.
    let mut controller = controller_with(database());
    let before_axis = body_placement(&controller, 100);
    let before_sphere = body_placement(&controller, 101);
    let depth_before = undo_depth(&controller);
    select(&mut controller, &[(100, Some(CYL)), (101, Some(FACE))]);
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
        &[(100, Some(CYL)), (101, Some(FACE)), (102, Some(FACE))],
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
    let now = body_placement(&controller, 100);
    same(&before_axis, &now, "axis");
    let now = body_placement(&controller, 101);
    same(&before_sphere, &now, "sphere");
}
