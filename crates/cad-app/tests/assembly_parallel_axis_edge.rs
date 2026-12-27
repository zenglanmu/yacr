//! Parallel mates between an axis and a linear mesh edge in either order (plus
//! the existing face/edge/axis pairs): the second reference's component rotates
//! about the second anchor so its direction matches the first (or its negation
//! after `MATEFLIP`); only rotation, so the anchor and the offset stay put, the
//! first component never moves, one transaction / one undo step covers the
//! solve, steady states write nothing, and the flipped row survives reopen.
//! Planar-face/axis/edge and sphere-centre combinations stay refused under
//! `assembly.mate.parallel_reference` without writing.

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
type Line = (Point3, Point3);

/// `brep:face:0/0` is face 0 (the cylinder/cone axis, the sphere centre, the
/// plane, or the edge body's planar face); `brep:face:0/1` is the planar face
/// of an axis body.
const FACE0: &str = "brep:face:0/0";
/// Canonical persisted key of a mesh body's first triangle edge (0 -> 1).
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

/// One solid body whose face 0 is a cylinder or cone along `axis` and face 1
/// is a plane. A conical face resolves to its axis with `radius: None`.
fn axis_body(id: u128, origin: [f64; 3], axis: [f64; 3], cone: bool) -> DbEntity {
    let o = p(origin[0], origin[1], origin[2]);
    let ax = unit(p(axis[0], axis[1], axis[2]));
    let helper = if ax.x.abs() < 0.9 {
        p(1.0, 0.0, 0.0)
    } else {
        p(0.0, 1.0, 0.0)
    };
    let u = unit(cross(ax, helper));
    let surface = if cone {
        BrepSurface::Cone {
            origin: o,
            axis: ax,
            ref_dir: u,
            radius: 3.0,
            sin_half_angle: 0.6,
            cos_half_angle: 0.8,
        }
    } else {
        BrepSurface::Cylinder {
            origin: o,
            axis: ax,
            ref_dir: u,
            radius: 3.0,
        }
    };
    let faces = vec![
        BrepFace {
            id: 0,
            surface,
            reversed: false,
            loops: Vec::new(),
            tolerance: None,
            domain: None,
        },
        planar_face(1, o, u, unit(cross(ax, u))),
    ];
    body(
        id,
        faces,
        vec![o, add(o, scale(ax, 10.0)), add(o, scale(u, 5.0))],
    )
}

/// One solid body (one planar face) whose display mesh is a single triangle;
/// the `0:1` edge runs from `start` to `end`, so its supporting line has
/// midpoint `(start+end)/2` and unit direction `unit(end-start)`.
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

/// One solid body whose face 0 is a sphere and face 1 is a plane.
fn sphere_body(id: u128, center: [f64; 3], radius: f64) -> DbEntity {
    let o = p(center[0], center[1], center[2]);
    let faces = vec![
        BrepFace {
            id: 0,
            surface: BrepSurface::Sphere {
                center: o,
                radius,
                u_dir: p(1.0, 0.0, 0.0),
                pole: p(0.0, 0.0, 1.0),
            },
            reversed: false,
            loops: Vec::new(),
            tolerance: None,
            domain: None,
        },
        planar_face(1, o, p(0.0, 0.0, 1.0), p(1.0, 0.0, 0.0)),
    ];
    body(
        id,
        faces,
        vec![o, add(o, p(1.0, 0.0, 0.0)), add(o, p(0.0, 0.0, 1.0))],
    )
}

/// Fixture bodies:
/// - 100: cylinder axis Z through the origin (face 1 plane normal +Y)
/// - 101: cylinder axis X through (10, 5, 7) (face 1 plane normal +Z)
/// - 103: cone axis Z through (8, 0, 0) (`radius: None` on the resolved axis)
/// - 200: mesh edge along +X through (0, 4, 8), anchor (5, 4, 8)
/// - 201: mesh edge along +Z through (5, 0, 0), anchor (5, 0, 5)
/// - 202: mesh edge along +Z through the origin, anchor (0, 0, 5)
///   (already parallel with axis 100)
/// - 204: planar face normal +Z at z = 5
/// - 104: sphere centre (3, 0, 0), radius 2; 107: sphere centre (10, 5, 7)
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
        axis_body(100, [0.0, 0.0, 0.0], [0.0, 0.0, 1.0], false),
        axis_body(101, [10.0, 5.0, 7.0], [1.0, 0.0, 0.0], false),
        axis_body(103, [8.0, 0.0, 0.0], [0.0, 0.0, 1.0], true),
        edge_body(200, p(0.0, 4.0, 8.0), p(10.0, 4.0, 8.0), p(0.0, 0.0, 1.0)),
        edge_body(201, p(5.0, 0.0, 0.0), p(5.0, 0.0, 10.0), p(1.0, 0.0, 0.0)),
        edge_body(202, p(0.0, 0.0, 0.0), p(0.0, 0.0, 10.0), p(1.0, 0.0, 0.0)),
        plane_body(204, [0.0, 0.0, 5.0], [0.0, 0.0, 1.0]),
        sphere_body(104, [3.0, 0.0, 0.0], 2.0),
        sphere_body(107, [10.0, 5.0, 7.0], 2.0),
    ];
    for entity in bodies {
        builder.insert_entity(entity).expect("body");
    }
    builder.finish().expect("database")
}

fn controller_with(drawing: DrawingDatabase) -> HostController {
    let mut controller = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    let document = controller.document_id;
    controller
        .application
        .workspace
        .documents
        .get_mut(&document)
        .expect("document")
        .drawing = Arc::new(drawing);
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

fn parallel(controller: &mut HostController) -> Result<CommandOutcome, CadError> {
    execute(
        controller,
        CommandId::Mate,
        CommandPayload::Mate(AssemblyMateSpec {
            kind: MateKind::Parallel,
            value: None,
        }),
    )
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

/// The world anchor and unit direction of face 0's cylinder or cone axis.
fn body_axis(controller: &HostController, id: u128) -> Line {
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
    let (anchor, direction) = match &face.surface {
        BrepSurface::Cylinder { origin, axis, .. } | BrepSurface::Cone { origin, axis, .. } => {
            (*origin, *axis)
        }
        _ => panic!("face 0 is not a cylinder or a cone"),
    };
    let placement = brep.placement.unwrap_or_else(BrepPlacement::identity);
    (
        placement.apply(anchor),
        unit(placement.apply_direction(direction)),
    )
}

/// The world anchor (edge midpoint) and unit direction of the body's `0:1`
/// mesh edge, read from the current display mesh vertices.
fn body_edge(controller: &HostController, id: u128) -> Line {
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

/// The world unit normal of the body's planar face `face_id`.
fn plane_normal(controller: &HostController, id: u128, face_id: u32) -> Point3 {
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
        .expect("face");
    let BrepSurface::Plane { normal, .. } = &face.surface else {
        panic!("not a plane");
    };
    let placement = brep.placement.unwrap_or_else(BrepPlacement::identity);
    unit(placement.apply_direction(*normal))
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

fn assert_same_placement(before: &BodyPlacement, after: &BodyPlacement, label: &str) {
    for row in 0..3 {
        for column in 0..3 {
            approx(before.0[row][column], after.0[row][column], label);
        }
    }
    approx_point(before.1, after.1, label);
    approx(before.2, after.2, label);
}

#[test]
fn axis_first_edge_second_parallel_moves_the_edge_and_flips() {
    let mut controller = controller_with(database());
    let axis_before = body_placement(&controller, 100);
    let (axis_anchor_before, axis_dir_before) = body_axis(&controller, 100);
    let (edge_anchor_before, edge_dir_before) = body_edge(&controller, 200);
    approx_point(edge_anchor_before, p(5.0, 4.0, 8.0), "initial edge anchor");
    approx(edge_dir_before.x, 1.0, "initial edge direction");
    let z = p(0.0, 0.0, 1.0);
    let depth = undo_depth(&controller);

    select(&mut controller, &[(100, Some(FACE0)), (200, Some(EDGE))]);
    let outcome = parallel(&mut controller).expect("parallel axis-edge mate");
    assert!(has_diagnostic(&outcome, "assembly.mate.applied"));
    assert_eq!(controller.session.assembly_mates.len(), 1);
    let row = &controller.session.assembly_mates[0];
    assert_eq!(row.kind, MateKind::Parallel);
    assert_eq!(row.value, None);
    assert!(!row.flipped);
    assert_eq!(
        row.sub_elements,
        vec![Some(FACE0.into()), Some(EDGE.into())]
    );
    assert_same_placement(
        &axis_before,
        &body_placement(&controller, 100),
        "the axis body is unchanged",
    );
    assert!(length(sub(body_axis(&controller, 100).0, axis_anchor_before)) < 1e-9);
    assert!(length(sub(body_axis(&controller, 100).1, axis_dir_before)) < 1e-9);
    let (edge_anchor, edge_dir) = body_edge(&controller, 200);
    assert!(
        (dot(edge_dir, z) - 1.0).abs() < 1e-9,
        "the edge direction becomes parallel to +Z: {edge_dir:?}"
    );
    assert!(length(cross(edge_dir, z)) < 1e-9);
    assert!(
        length(sub(edge_anchor, edge_anchor_before)) < 1e-9,
        "the mate only rotates about the edge anchor"
    );
    assert_eq!(
        undo_depth(&controller),
        depth + 1,
        "one transaction / one undo"
    );

    let settled = parallel(&mut controller).expect("settled parallel axis-edge mate");
    assert!(settled.objects.is_empty(), "a settled pair writes nothing");
    assert_eq!(undo_depth(&controller), depth + 1);
    assert_eq!(controller.session.assembly_mates.len(), 1);

    let flipped = mateflip(&mut controller).expect("MATEFLIP");
    assert!(has_diagnostic(&flipped, "mateflip.applied"));
    assert!(controller.session.assembly_mates[0].flipped);
    let (flipped_anchor, flipped_dir) = body_edge(&controller, 200);
    assert!(
        (dot(flipped_dir, z) + 1.0).abs() < 1e-9,
        "the flipped edge is anti-parallel to the axis: {flipped_dir:?}"
    );
    assert!(length(sub(flipped_anchor, edge_anchor_before)) < 1e-9);
    assert_eq!(undo_depth(&controller), depth + 2);

    let settled_flipped = parallel(&mut controller).expect("settled flipped parallel mate");
    assert!(settled_flipped.objects.is_empty());
    assert_eq!(undo_depth(&controller), depth + 2);

    let back = mateflip(&mut controller).expect("MATEFLIP back");
    assert!(has_diagnostic(&back, "mateflip.applied"));
    assert!(!controller.session.assembly_mates[0].flipped);
    let (back_anchor, back_dir) = body_edge(&controller, 200);
    assert!((dot(back_dir, z) - 1.0).abs() < 1e-9);
    assert!(length(sub(back_anchor, edge_anchor_before)) < 1e-9);
    assert_eq!(undo_depth(&controller), depth + 3);

    mateflip(&mut controller).expect("MATEFLIP again");
    assert!(controller.session.assembly_mates[0].flipped);
    assert!((dot(body_edge(&controller, 200).1, z) + 1.0).abs() < 1e-9);
    execute(&mut controller, CommandId::Undo, CommandPayload::None).expect("undo");
    let (undo_anchor, undo_dir) = body_edge(&controller, 200);
    assert!(
        (dot(undo_dir, z) - 1.0).abs() < 1e-9,
        "undo restores the pre-flip geometry: {undo_dir:?}"
    );
    assert!(length(sub(undo_anchor, edge_anchor_before)) < 1e-9);
    assert!(
        controller.session.assembly_mates[0].flipped,
        "undo keeps the flipped flag"
    );
    assert_same_placement(
        &axis_before,
        &body_placement(&controller, 100),
        "the axis body stays unchanged through the flips",
    );
}

#[test]
fn edge_first_axis_second_parallel_moves_the_axis_and_flips() {
    let mut controller = controller_with(database());
    let edge_before = body_placement(&controller, 200);
    let (edge_anchor_before, edge_dir_before) = body_edge(&controller, 200);
    let (axis_anchor_before, axis_dir_before) = body_axis(&controller, 100);
    assert!(
        dot(edge_dir_before, axis_dir_before).abs() < 1.0 - 1e-6,
        "initial edge and axis are not parallel"
    );
    let x = p(1.0, 0.0, 0.0);
    let depth = undo_depth(&controller);

    select(&mut controller, &[(200, Some(EDGE)), (100, Some(FACE0))]);
    let outcome = parallel(&mut controller).expect("parallel edge-axis mate");
    assert!(has_diagnostic(&outcome, "assembly.mate.applied"));
    assert_eq!(controller.session.assembly_mates.len(), 1);
    let row = &controller.session.assembly_mates[0];
    assert_eq!(row.kind, MateKind::Parallel);
    assert_eq!(row.value, None);
    assert!(!row.flipped);
    assert_eq!(
        row.sub_elements,
        vec![Some(EDGE.into()), Some(FACE0.into())]
    );
    assert_same_placement(
        &edge_before,
        &body_placement(&controller, 200),
        "the edge body is unchanged",
    );
    let (edge_anchor, edge_dir) = body_edge(&controller, 200);
    assert!(length(sub(edge_anchor, edge_anchor_before)) < 1e-9);
    assert!(length(sub(edge_dir, edge_dir_before)) < 1e-9);
    let (axis_anchor, axis_dir) = body_axis(&controller, 100);
    assert!(
        (dot(axis_dir, x) - 1.0).abs() < 1e-9,
        "the axis direction becomes parallel to +X: {axis_dir:?}"
    );
    assert!(length(cross(axis_dir, x)) < 1e-9);
    assert!(
        length(sub(axis_anchor, axis_anchor_before)) < 1e-9,
        "the mate only rotates about the axis anchor"
    );
    assert_eq!(
        undo_depth(&controller),
        depth + 1,
        "one transaction / one undo"
    );

    let settled = parallel(&mut controller).expect("settled parallel edge-axis mate");
    assert!(settled.objects.is_empty(), "a settled pair writes nothing");
    assert_eq!(undo_depth(&controller), depth + 1);

    let flipped = mateflip(&mut controller).expect("MATEFLIP");
    assert!(has_diagnostic(&flipped, "mateflip.applied"));
    assert!(controller.session.assembly_mates[0].flipped);
    let (flipped_anchor, flipped_dir) = body_axis(&controller, 100);
    assert!(
        (dot(flipped_dir, x) + 1.0).abs() < 1e-9,
        "the flipped axis is anti-parallel to the edge: {flipped_dir:?}"
    );
    assert!(length(sub(flipped_anchor, axis_anchor_before)) < 1e-9);
    assert_eq!(undo_depth(&controller), depth + 2);

    execute(&mut controller, CommandId::Undo, CommandPayload::None).expect("undo");
    let (undo_anchor, undo_dir) = body_axis(&controller, 100);
    assert!(
        (dot(undo_dir, x) - 1.0).abs() < 1e-9,
        "undo restores +X: {undo_dir:?}"
    );
    assert!(length(sub(undo_anchor, axis_anchor_before)) < 1e-9);
    assert!(
        controller.session.assembly_mates[0].flipped,
        "undo keeps the flipped flag"
    );
    assert_same_placement(
        &edge_before,
        &body_placement(&controller, 200),
        "the edge body stays unchanged through the flips",
    );
}

#[test]
fn cone_axis_and_edge_parallel_succeeds_in_both_orders() {
    let x = p(1.0, 0.0, 0.0);
    let z = p(0.0, 0.0, 1.0);

    // Cone first, edge second.
    let mut controller = controller_with(database());
    let cone_before = body_placement(&controller, 103);
    let (cone_anchor_before, cone_dir_before) = body_axis(&controller, 103);
    let (edge_anchor_before, _) = body_edge(&controller, 200);
    select(&mut controller, &[(103, Some(FACE0)), (200, Some(EDGE))]);
    parallel(&mut controller).expect("cone-edge parallel");
    assert_eq!(
        controller.session.assembly_mates[0].kind,
        MateKind::Parallel
    );
    assert_same_placement(
        &cone_before,
        &body_placement(&controller, 103),
        "the cone body is unchanged",
    );
    let (cone_anchor, cone_dir) = body_axis(&controller, 103);
    assert!(length(sub(cone_anchor, cone_anchor_before)) < 1e-9);
    assert!(length(sub(cone_dir, cone_dir_before)) < 1e-9);
    let (edge_anchor, edge_dir) = body_edge(&controller, 200);
    assert!(
        (dot(edge_dir, z) - 1.0).abs() < 1e-9,
        "the edge becomes parallel to the cone axis: {edge_dir:?}"
    );
    assert!(length(sub(edge_anchor, edge_anchor_before)) < 1e-9);

    // Edge first, cone second.
    let mut controller = controller_with(database());
    let (edge_anchor_before, edge_dir_before) = body_edge(&controller, 200);
    let (cone_anchor_before, _) = body_axis(&controller, 103);
    select(&mut controller, &[(200, Some(EDGE)), (103, Some(FACE0))]);
    parallel(&mut controller).expect("edge-cone parallel");
    assert_eq!(
        controller.session.assembly_mates[0].kind,
        MateKind::Parallel
    );
    let (cone_anchor, cone_dir) = body_axis(&controller, 103);
    assert!(
        (dot(cone_dir, x) - 1.0).abs() < 1e-9,
        "the cone axis becomes parallel to the edge: {cone_dir:?}"
    );
    assert!(length(sub(cone_anchor, cone_anchor_before)) < 1e-9);
    let (edge_anchor, edge_dir) = body_edge(&controller, 200);
    assert!(length(sub(edge_anchor, edge_anchor_before)) < 1e-9);
    assert!(length(sub(edge_dir, edge_dir_before)) < 1e-9);

    mateflip(&mut controller).expect("MATEFLIP");
    let (flipped_anchor, flipped_dir) = body_axis(&controller, 103);
    assert!(
        (dot(flipped_dir, x) + 1.0).abs() < 1e-9,
        "the flipped cone axis is anti-parallel to the edge: {flipped_dir:?}"
    );
    assert!(length(sub(flipped_anchor, cone_anchor_before)) < 1e-9);
}

#[test]
fn already_parallel_axis_edge_pair_writes_nothing() {
    let mut controller = controller_with(database());
    let axis_before = body_placement(&controller, 100);
    let edge_before = body_placement(&controller, 202);
    let depth = undo_depth(&controller);
    select(&mut controller, &[(100, Some(FACE0)), (202, Some(EDGE))]);
    let outcome = parallel(&mut controller).expect("parallel axis/edge");
    assert!(has_diagnostic(&outcome, "assembly.mate.applied"));
    assert!(
        outcome.objects.is_empty(),
        "an already parallel pair writes nothing"
    );
    assert_eq!(undo_depth(&controller), depth);
    assert_eq!(controller.session.assembly_mates.len(), 1);
    assert_same_placement(
        &axis_before,
        &body_placement(&controller, 100),
        "the axis is untouched",
    );
    assert_same_placement(
        &edge_before,
        &body_placement(&controller, 202),
        "the edge is untouched",
    );
}

#[test]
fn parallel_axis_edge_row_and_flip_survive_reopen() {
    let mut controller = controller_with(database());
    select(&mut controller, &[(100, Some(FACE0)), (200, Some(EDGE))]);
    parallel(&mut controller).expect("parallel axis/edge");
    mateflip(&mut controller).expect("MATEFLIP");
    let z = p(0.0, 0.0, 1.0);
    let (_, dir_before) = body_edge(&controller, 200);
    assert!((dot(dir_before, z) + 1.0).abs() < 1e-9);
    let snapshot = controller.snapshot_document().expect("snapshot");
    let rows = snapshot
        .tables
        .get(cad_db::TableKind::Mates)
        .expect("mates table");
    assert_eq!(rows[0]["kind"], "parallel");
    assert_eq!(
        rows[0]["sub_elements"],
        serde_json::json!(["brep:face:0/0", "mesh:edge-vertices:0:1"])
    );
    assert!(rows[0].get("value").is_none());
    assert_eq!(rows[0]["flipped"], serde_json::json!(true));

    let mut reopened = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    reopened
        .install_snapshot(
            &snapshot,
            PersistenceState::untitled(),
            Some("parallel-axis-edge".into()),
        )
        .expect("install");
    assert_eq!(reopened.session.assembly_mates.len(), 1);
    assert_eq!(reopened.session.assembly_mates[0].kind, MateKind::Parallel);
    assert!(reopened.session.assembly_mates[0].flipped);
    let (anchor, dir) = body_edge(&reopened, 200);
    assert!(
        (dot(dir, z) + 1.0).abs() < 1e-9,
        "reopen keeps the anti-parallel edge: {dir:?}"
    );
    approx_point(anchor, p(5.0, 4.0, 8.0), "reopened edge anchor");
    let (_, axis_dir) = body_axis(&reopened, 100);
    assert!(
        (dot(axis_dir, z) - 1.0).abs() < 1e-9,
        "reopened axis stays +Z"
    );

    select(&mut reopened, &[(100, Some(FACE0)), (200, Some(EDGE))]);
    let depth = undo_depth(&reopened);
    let settled = parallel(&mut reopened).expect("re-solve flipped parallel mate");
    assert!(
        settled.objects.is_empty(),
        "reopen steady state writes nothing"
    );
    assert_eq!(undo_depth(&reopened), depth);
    assert_eq!(reopened.session.assembly_mates.len(), 1);
}

#[test]
fn parallel_refuses_planes_centres_and_face_mixed_pairs_without_writing() {
    let mut controller = controller_with(database());
    let bodies = [100u128, 101, 103, 104, 107, 200, 201, 202, 204];
    let placements_before: Vec<_> = bodies
        .iter()
        .map(|id| (*id, body_placement(&controller, *id)))
        .collect();
    let depth = undo_depth(&controller);
    let cases = [
        ([(204, Some(FACE0)), (100, Some(FACE0))], "plane and axis"),
        ([(100, Some(FACE0)), (204, Some(FACE0))], "axis and plane"),
        ([(204, Some(FACE0)), (200, Some(EDGE))], "plane and edge"),
        ([(200, Some(EDGE)), (204, Some(FACE0))], "edge and plane"),
        (
            [(104, Some(FACE0)), (107, Some(FACE0))],
            "sphere and sphere",
        ),
        ([(104, Some(FACE0)), (100, Some(FACE0))], "sphere and axis"),
        ([(100, Some(FACE0)), (104, Some(FACE0))], "axis and sphere"),
        ([(200, Some(EDGE)), (104, Some(FACE0))], "edge and sphere"),
        ([(104, Some(FACE0)), (200, Some(EDGE))], "sphere and edge"),
        (
            [(100, Some("brep:face:0/1")), (200, Some(EDGE))],
            "plane face and edge",
        ),
        (
            [(100, Some(FACE0)), (101, Some("brep:face:0/1"))],
            "axis and plane face",
        ),
    ];
    for (refs, label) in cases {
        select(&mut controller, &refs);
        let error = parallel(&mut controller).expect_err(label);
        assert!(
            matches!(
                error,
                CadError::InvalidInput(ref message)
                    if message.contains("assembly.mate.parallel_reference")
                        && message.contains("two planar face references")
            ),
            "{label}: {error}"
        );
        assert!(controller.session.assembly_mates.is_empty(), "{label}");
        assert_eq!(undo_depth(&controller), depth, "{label}: zero writes");
        for (id, before) in &placements_before {
            assert_same_placement(
                before,
                &body_placement(&controller, *id),
                &format!("{label}: body {id} untouched"),
            );
        }
    }
}

#[test]
fn parallel_face_edge_axis_regressions_still_align() {
    // Face/face: the second planar face normal aligns to the first.
    let mut controller = controller_with(database());
    let first_normal = plane_normal(&controller, 100, 1);
    let second_before = plane_normal(&controller, 101, 1);
    assert!(
        dot(first_normal, second_before).abs() < 1.0 - 1e-6,
        "initial face normals are not parallel"
    );
    let first_before = body_placement(&controller, 100);
    select(
        &mut controller,
        &[(100, Some("brep:face:0/1")), (101, Some("brep:face:0/1"))],
    );
    parallel(&mut controller).expect("parallel face mate");
    let second_after = plane_normal(&controller, 101, 1);
    assert!(
        (dot(second_after, first_normal) - 1.0).abs() < 1e-9,
        "the face normals align: {second_after:?}"
    );
    assert_same_placement(
        &first_before,
        &body_placement(&controller, 100),
        "the first face body is untouched",
    );
    assert_eq!(
        controller.session.assembly_mates[0].kind,
        MateKind::Parallel
    );

    // Edge/edge: the second edge direction aligns to the first.
    let mut controller = controller_with(database());
    let (first_edge_anchor, first_edge_dir) = body_edge(&controller, 200);
    let (second_edge_anchor_before, second_edge_dir_before) = body_edge(&controller, 201);
    assert!(
        dot(first_edge_dir, second_edge_dir_before).abs() < 1.0 - 1e-6,
        "initial edge directions are not parallel"
    );
    let first_edge_body_before = body_placement(&controller, 200);
    select(&mut controller, &[(200, Some(EDGE)), (201, Some(EDGE))]);
    parallel(&mut controller).expect("parallel edge mate");
    let (second_edge_anchor, second_edge_dir) = body_edge(&controller, 201);
    assert!(
        (dot(second_edge_dir, first_edge_dir) - 1.0).abs() < 1e-9,
        "the edge directions align: {second_edge_dir:?}"
    );
    assert!(length(sub(second_edge_anchor, second_edge_anchor_before)) < 1e-9);
    assert_same_placement(
        &first_edge_body_before,
        &body_placement(&controller, 200),
        "the first edge body is untouched",
    );
    assert!(length(sub(body_edge(&controller, 200).0, first_edge_anchor)) < 1e-9);
    assert_eq!(
        controller.session.assembly_mates[0].kind,
        MateKind::Parallel
    );

    // Axis/axis: the second axis direction aligns to the first.
    let mut controller = controller_with(database());
    let (first_axis_anchor, first_axis_dir) = body_axis(&controller, 100);
    let (second_axis_anchor_before, second_axis_dir_before) = body_axis(&controller, 101);
    assert!(
        dot(first_axis_dir, second_axis_dir_before).abs() < 1.0 - 1e-6,
        "initial axis directions are not parallel"
    );
    let first_axis_body_before = body_placement(&controller, 100);
    select(&mut controller, &[(100, Some(FACE0)), (101, Some(FACE0))]);
    parallel(&mut controller).expect("parallel axis mate");
    let (second_axis_anchor, second_axis_dir) = body_axis(&controller, 101);
    assert!(
        (dot(second_axis_dir, first_axis_dir) - 1.0).abs() < 1e-9,
        "the axis directions align: {second_axis_dir:?}"
    );
    assert!(length(sub(second_axis_anchor, second_axis_anchor_before)) < 1e-9);
    assert_same_placement(
        &first_axis_body_before,
        &body_placement(&controller, 100),
        "the first axis body is untouched",
    );
    assert!(length(sub(body_axis(&controller, 100).0, first_axis_anchor)) < 1e-9);
    assert_eq!(
        controller.session.assembly_mates[0].kind,
        MateKind::Parallel
    );
}
