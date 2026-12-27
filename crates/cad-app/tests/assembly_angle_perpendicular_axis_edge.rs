//! Perpendicular/angle mates between a cylindrical/conical face axis and a
//! linear mesh edge in either order: the second component rotates about the
//! second anchor to the closest 90-degree direction (or its opposite when
//! flipped) or to the requested angle on its current side (mirrored once when
//! flipped). Only rotation, so the anchor, the offset and the first component
//! stay put; steady states write nothing, 0/180-degree angle flips are refused,
//! rows survive reopen, and planar/sphere/three-reference pairs stay refused.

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

/// `brep:face:0/0` is face 0 (the axis, sphere centre, plane or edge body's
/// planar face); `brep:face:0/1` is the planar face of an axis body.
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
/// the `0:1` edge runs from `start` to `end`.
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

/// One solid body whose face 0 is a sphere.
fn sphere_body(id: u128, center: [f64; 3], radius: f64) -> DbEntity {
    let o = p(center[0], center[1], center[2]);
    let faces = vec![BrepFace {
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
    }];
    body(
        id,
        faces,
        vec![o, add(o, p(1.0, 0.0, 0.0)), add(o, p(0.0, 0.0, 1.0))],
    )
}

/// Fixture bodies:
/// - 100: cylinder axis Z through the origin (face 1 plane normal +Y)
/// - 103: cone axis Z through (8, 0, 0) (`radius: None` on the resolved axis)
/// - 104: sphere centre (3, 0, 0), radius 2
/// - 200: mesh edge along +X through (0, 4, 8), anchor (5, 4, 8)
/// - 202: mesh edge along +Z through the origin, anchor (0, 0, 5)
/// - 203: mesh edge at 30 degrees from +Z through (0, 6, 0)
/// - 204: planar face normal +Z at z = 5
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
        axis_body(103, [8.0, 0.0, 0.0], [0.0, 0.0, 1.0], true),
        sphere_body(104, [3.0, 0.0, 0.0], 2.0),
        edge_body(200, p(0.0, 4.0, 8.0), p(10.0, 4.0, 8.0), p(0.0, 0.0, 1.0)),
        edge_body(202, p(0.0, 0.0, 0.0), p(0.0, 0.0, 10.0), p(1.0, 0.0, 0.0)),
        edge_body(
            203,
            p(0.0, 6.0, 0.0),
            p(5.0, 6.0, 8.660254037844387),
            p(0.0, 1.0, 0.0),
        ),
        plane_body(204, [0.0, 0.0, 5.0], [0.0, 0.0, 1.0]),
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

fn mate_with_value(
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

fn perpendicular(controller: &mut HostController) -> Result<CommandOutcome, CadError> {
    mate_with_value(controller, MateKind::Perpendicular, None)
}

fn angle_mate_with_value(
    controller: &mut HostController,
    value: Option<f64>,
) -> Result<CommandOutcome, CadError> {
    mate_with_value(controller, MateKind::Angle, value)
}

fn angle_mate(controller: &mut HostController, degrees: f64) -> Result<CommandOutcome, CadError> {
    angle_mate_with_value(controller, Some(degrees))
}

fn mateflip(controller: &mut HostController) -> Result<CommandOutcome, CadError> {
    execute(controller, CommandId::MateFlip, CommandPayload::None)
}

fn mateflip_index(controller: &mut HostController, index: u32) -> Result<CommandOutcome, CadError> {
    execute(
        controller,
        CommandId::MateFlip,
        CommandPayload::MateFlip(index),
    )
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

/// The unsigned angle between two unit directions.
fn unsigned_angle(a: Point3, b: Point3) -> f64 {
    dot(a, b).clamp(-1.0, 1.0).acos()
}
#[test]
fn axis_first_edge_second_perpendicular_rotates_the_edge_and_flips() {
    let mut controller = controller_with(database());
    let axis_before = body_placement(&controller, 100);
    let (axis_anchor_before, axis_dir_before) = body_axis(&controller, 100);
    let (edge_anchor_before, edge_dir_before) = body_edge(&controller, 202);
    approx(
        dot(axis_dir_before, edge_dir_before),
        1.0,
        "initially collinear",
    );
    // Collinear directions use cross(+Z, +X) = +Y as the deterministic fallback.
    let expected = p(0.0, 1.0, 0.0);
    let depth = undo_depth(&controller);
    select(&mut controller, &[(100, Some(FACE0)), (202, Some(EDGE))]);
    let outcome = perpendicular(&mut controller).expect("perpendicular axis-edge mate");
    assert!(has_diagnostic(&outcome, "assembly.mate.applied"));
    let row = &controller.session.assembly_mates[0];
    assert_eq!(row.kind, MateKind::Perpendicular);
    assert_eq!(row.value, None);
    assert!(!row.flipped);
    assert_eq!(
        row.sub_elements,
        vec![Some(FACE0.into()), Some(EDGE.into())]
    );
    assert_same_placement(
        &axis_before,
        &body_placement(&controller, 100),
        "axis body unchanged",
    );
    let (axis_anchor, axis_dir) = body_axis(&controller, 100);
    assert!(length(sub(axis_anchor, axis_anchor_before)) < 1e-9);
    assert!(length(sub(axis_dir, axis_dir_before)) < 1e-9);
    let (edge_anchor, edge_dir) = body_edge(&controller, 202);
    assert!(dot(edge_dir, axis_dir).abs() < 1e-6, "{edge_dir:?}");
    assert!(length(sub(edge_dir, expected)) < 1e-6, "{edge_dir:?}");
    assert!(length(sub(edge_anchor, edge_anchor_before)) < 1e-9);
    assert_eq!(undo_depth(&controller), depth + 1, "one transaction");
    let settled = perpendicular(&mut controller).expect("settled perpendicular");
    assert!(settled.objects.is_empty(), "settled pair writes nothing");
    assert_eq!(undo_depth(&controller), depth + 1);
    let (anchor0, dir0) = body_edge(&controller, 202);
    let outcome = mateflip(&mut controller).expect("MATEFLIP");
    assert!(has_diagnostic(&outcome, "mateflip.applied"));
    assert!(controller.session.assembly_mates[0].flipped);
    let (flipped_anchor, flipped_dir) = body_edge(&controller, 202);
    approx(dot(flipped_dir, dir0), -1.0, "flipped edge reverses");
    assert!(dot(flipped_dir, axis_dir).abs() < 1e-6);
    assert!(length(sub(flipped_anchor, anchor0)) < 1e-9);
    assert_eq!(undo_depth(&controller), depth + 2);
    mateflip_index(&mut controller, 1).expect("MATEFLIP 1");
    assert!(!controller.session.assembly_mates[0].flipped);
    let (back_anchor, back_dir) = body_edge(&controller, 202);
    approx(dot(back_dir, dir0), 1.0, "flip back restores direction");
    assert!(length(sub(back_anchor, anchor0)) < 1e-9);
    assert_eq!(undo_depth(&controller), depth + 3);
    mateflip(&mut controller).expect("MATEFLIP again");
    approx(
        dot(body_edge(&controller, 202).1, dir0),
        -1.0,
        "reversed again",
    );
    execute(&mut controller, CommandId::Undo, CommandPayload::None).expect("undo");
    let (undo_anchor, undo_dir) = body_edge(&controller, 202);
    approx(dot(undo_dir, dir0), 1.0, "undo restores pre-flip geometry");
    assert!(length(sub(undo_anchor, anchor0)) < 1e-9);
    assert!(
        controller.session.assembly_mates[0].flipped,
        "undo keeps flag"
    );
}
#[test]
fn edge_first_axis_second_perpendicular_rotates_the_axis_and_flips() {
    let mut controller = controller_with(database());
    let edge_before = body_placement(&controller, 202);
    let (edge_anchor_before, edge_dir_before) = body_edge(&controller, 202);
    let axis_before = body_placement(&controller, 100);
    let (axis_anchor_before, axis_dir_before) = body_axis(&controller, 100);
    approx(
        dot(edge_dir_before, axis_dir_before),
        1.0,
        "initially collinear",
    );
    let expected = p(0.0, 1.0, 0.0);
    let depth = undo_depth(&controller);
    select(&mut controller, &[(202, Some(EDGE)), (100, Some(FACE0))]);
    perpendicular(&mut controller).expect("perpendicular edge-axis mate");
    let row = &controller.session.assembly_mates[0];
    assert_eq!(row.kind, MateKind::Perpendicular);
    assert_eq!(
        row.sub_elements,
        vec![Some(EDGE.into()), Some(FACE0.into())]
    );
    assert_same_placement(
        &edge_before,
        &body_placement(&controller, 202),
        "edge body unchanged",
    );
    let (edge_anchor, edge_dir) = body_edge(&controller, 202);
    assert!(length(sub(edge_anchor, edge_anchor_before)) < 1e-9);
    assert!(length(sub(edge_dir, edge_dir_before)) < 1e-9);
    let (axis_anchor, axis_dir) = body_axis(&controller, 100);
    assert!(length(sub(axis_dir, expected)) < 1e-6, "{axis_dir:?}");
    assert!(dot(axis_dir, edge_dir).abs() < 1e-6);
    assert!(length(sub(axis_anchor, axis_anchor_before)) < 1e-9);
    assert!(length(sub(body_placement(&controller, 100).1, axis_before.1)) < 1e-9);
    assert_eq!(undo_depth(&controller), depth + 1);
    let settled = perpendicular(&mut controller).expect("settled");
    assert!(settled.objects.is_empty());
    let (anchor0, dir0) = body_axis(&controller, 100);
    mateflip(&mut controller).expect("MATEFLIP");
    assert!(controller.session.assembly_mates[0].flipped);
    let (flipped_anchor, flipped_dir) = body_axis(&controller, 100);
    approx(dot(flipped_dir, dir0), -1.0, "flipped axis reverses");
    assert!(dot(flipped_dir, edge_dir).abs() < 1e-6);
    assert!(length(sub(flipped_anchor, anchor0)) < 1e-9);
    mateflip_index(&mut controller, 1).expect("MATEFLIP 1");
    assert!(!controller.session.assembly_mates[0].flipped);
    approx(
        dot(body_axis(&controller, 100).1, dir0),
        1.0,
        "flip back restores direction",
    );
    mateflip(&mut controller).expect("MATEFLIP again");
    assert!(controller.session.assembly_mates[0].flipped);
    execute(&mut controller, CommandId::Undo, CommandPayload::None).expect("undo");
    let (undo_anchor, undo_dir) = body_axis(&controller, 100);
    approx(dot(undo_dir, dir0), 1.0, "undo restores pre-flip geometry");
    assert!(length(sub(undo_anchor, anchor0)) < 1e-9);
    assert!(
        controller.session.assembly_mates[0].flipped,
        "undo keeps flag"
    );
}
#[test]
fn cone_axis_and_edge_are_perpendicular() {
    let z = p(0.0, 0.0, 1.0);
    let expected = p(0.0, 1.0, 0.0);
    let mut controller = controller_with(database());
    let cone_before = body_placement(&controller, 103);
    let (cone_anchor_before, cone_dir_before) = body_axis(&controller, 103);
    let (edge_anchor_before, _) = body_edge(&controller, 202);
    select(&mut controller, &[(103, Some(FACE0)), (202, Some(EDGE))]);
    perpendicular(&mut controller).expect("cone-edge perpendicular");
    assert_eq!(
        controller.session.assembly_mates[0].kind,
        MateKind::Perpendicular
    );
    assert_same_placement(
        &cone_before,
        &body_placement(&controller, 103),
        "cone body unchanged",
    );
    let (cone_anchor, cone_dir) = body_axis(&controller, 103);
    assert!(length(sub(cone_anchor, cone_anchor_before)) < 1e-9);
    assert!(length(sub(cone_dir, cone_dir_before)) < 1e-9);
    let (edge_anchor, edge_dir) = body_edge(&controller, 202);
    assert!(dot(edge_dir, z).abs() < 1e-6);
    assert!(length(sub(edge_dir, expected)) < 1e-6);
    assert!(length(sub(edge_anchor, edge_anchor_before)) < 1e-9);
}
#[test]
fn axis_first_edge_second_angle_rotates_the_edge_and_mirrors_when_flipped() {
    let mut controller = controller_with(database());
    let axis_before = body_placement(&controller, 100);
    let (axis_anchor_before, axis_dir_before) = body_axis(&controller, 100);
    let (edge_anchor_before, edge_dir_before) = body_edge(&controller, 200);
    approx(
        dot(axis_dir_before, edge_dir_before),
        0.0,
        "initially perpendicular",
    );
    let requested = 30.0_f64.to_radians();
    // The target lies in the plane spanned by axis +Z and edge +X.
    let expected = add(
        scale(axis_dir_before, requested.cos()),
        scale(edge_dir_before, requested.sin()),
    );
    let depth = undo_depth(&controller);
    select(&mut controller, &[(100, Some(FACE0)), (200, Some(EDGE))]);
    let outcome = angle_mate(&mut controller, 30.0).expect("angle axis-edge mate");
    assert!(has_diagnostic(&outcome, "assembly.mate.applied"));
    let row = &controller.session.assembly_mates[0];
    assert_eq!(row.kind, MateKind::Angle);
    assert_eq!(row.value, Some(30.0));
    assert!(!row.flipped);
    assert_eq!(
        row.sub_elements,
        vec![Some(FACE0.into()), Some(EDGE.into())]
    );
    assert_same_placement(
        &axis_before,
        &body_placement(&controller, 100),
        "axis body unchanged",
    );
    let (axis_anchor, axis_dir) = body_axis(&controller, 100);
    assert!(length(sub(axis_anchor, axis_anchor_before)) < 1e-9);
    assert!(length(sub(axis_dir, axis_dir_before)) < 1e-9);
    let (edge_anchor, edge_dir) = body_edge(&controller, 200);
    assert!(length(sub(edge_anchor, edge_anchor_before)) < 1e-9);
    assert!((unsigned_angle(edge_dir, axis_dir) - requested).abs() < 1e-6);
    approx(
        dot(edge_dir, axis_dir),
        requested.cos(),
        "current side kept",
    );
    assert!(length(sub(edge_dir, expected)) < 1e-6, "{edge_dir:?}");
    assert_eq!(undo_depth(&controller), depth + 1);
    let settled = angle_mate(&mut controller, 30.0).expect("settled");
    assert!(settled.objects.is_empty(), "settled pair writes nothing");
    assert_eq!(undo_depth(&controller), depth + 1);
    let (anchor0, dir0) = body_edge(&controller, 200);
    let outcome = mateflip(&mut controller).expect("MATEFLIP");
    assert!(has_diagnostic(&outcome, "mateflip.applied"));
    assert!(controller.session.assembly_mates[0].flipped);
    let (anchor1, dir1) = body_edge(&controller, 200);
    assert!((unsigned_angle(dir1, axis_dir) - requested).abs() < 1e-6);
    approx(dot(dir1, axis_dir), requested.cos(), "flipped keeps angle");
    assert!(length(sub(add(dir1, dir0), scale(axis_dir, 2.0 * requested.cos()))) < 1e-6);
    assert!(dir0.x * dir1.x < 0.0, "other side: {dir1:?}");
    assert!(cross(axis_dir, dir0).y * cross(axis_dir, dir1).y < 0.0);
    assert!(length(sub(anchor1, anchor0)) < 1e-9);
    assert_eq!(undo_depth(&controller), depth + 2);
    mateflip_index(&mut controller, 1).expect("MATEFLIP 1");
    assert!(!controller.session.assembly_mates[0].flipped);
    assert!(length(sub(body_edge(&controller, 200).1, dir0)) < 1e-9);
    mateflip(&mut controller).expect("MATEFLIP again");
    assert!(controller.session.assembly_mates[0].flipped);
    assert!(length(sub(body_edge(&controller, 200).1, dir1)) < 1e-9);
    execute(&mut controller, CommandId::Undo, CommandPayload::None).expect("undo");
    let (undo_anchor, undo_dir) = body_edge(&controller, 200);
    assert!(length(sub(undo_dir, dir0)) < 1e-9, "undo restores pre-flip");
    assert!(length(sub(undo_anchor, anchor0)) < 1e-9);
    assert!(
        controller.session.assembly_mates[0].flipped,
        "undo keeps flag"
    );
}
#[test]
fn edge_first_axis_second_angle_forty_five_degrees_moves_the_axis() {
    let mut controller = controller_with(database());
    let edge_before = body_placement(&controller, 202);
    let (edge_anchor_before, edge_dir_before) = body_edge(&controller, 202);
    let (axis_anchor_before, axis_dir_before) = body_axis(&controller, 100);
    approx(axis_dir_before.z, 1.0, "initial axis direction");
    let requested = 45.0_f64.to_radians();
    // Collinear directions use cross(+Z, +X) = +Y as the in-plane direction.
    let expected = add(
        scale(edge_dir_before, requested.cos()),
        scale(p(0.0, 1.0, 0.0), requested.sin()),
    );
    let depth = undo_depth(&controller);
    select(&mut controller, &[(202, Some(EDGE)), (100, Some(FACE0))]);
    let outcome = angle_mate(&mut controller, 45.0).expect("angle edge-axis mate");
    assert!(has_diagnostic(&outcome, "assembly.mate.applied"));
    let row = &controller.session.assembly_mates[0];
    assert_eq!(row.kind, MateKind::Angle);
    assert_eq!(row.value, Some(45.0));
    assert_eq!(
        row.sub_elements,
        vec![Some(EDGE.into()), Some(FACE0.into())]
    );
    assert_same_placement(
        &edge_before,
        &body_placement(&controller, 202),
        "edge body unchanged",
    );
    let (edge_anchor, edge_dir) = body_edge(&controller, 202);
    assert!(length(sub(edge_anchor, edge_anchor_before)) < 1e-9);
    assert!(length(sub(edge_dir, edge_dir_before)) < 1e-9);
    let (axis_anchor, axis_dir) = body_axis(&controller, 100);
    assert!(length(sub(axis_anchor, axis_anchor_before)) < 1e-9);
    assert!((unsigned_angle(axis_dir, edge_dir) - requested).abs() < 1e-6);
    assert!(length(sub(axis_dir, expected)) < 1e-6, "{axis_dir:?}");
    assert_eq!(undo_depth(&controller), depth + 1);
    let settled = angle_mate(&mut controller, 45.0).expect("settled");
    assert!(settled.objects.is_empty());
}
#[test]
fn already_perpendicular_and_angle_axis_edge_pairs_write_nothing() {
    let mut controller = controller_with(database());
    let depth = undo_depth(&controller);
    select(&mut controller, &[(100, Some(FACE0)), (200, Some(EDGE))]);
    let outcome = perpendicular(&mut controller).expect("perpendicular axis/edge");
    assert!(has_diagnostic(&outcome, "assembly.mate.applied"));
    assert!(
        outcome.objects.is_empty(),
        "an already perpendicular pair writes nothing"
    );
    assert_eq!(undo_depth(&controller), depth);
    assert_eq!(
        controller.session.assembly_mates[0].kind,
        MateKind::Perpendicular
    );
    let mut controller = controller_with(database());
    let depth = undo_depth(&controller);
    select(&mut controller, &[(100, Some(FACE0)), (203, Some(EDGE))]);
    let outcome = angle_mate(&mut controller, 30.0).expect("angle axis/edge at 30");
    assert!(has_diagnostic(&outcome, "assembly.mate.applied"));
    assert!(
        outcome.objects.is_empty(),
        "an angle pair already at its target writes nothing"
    );
    assert_eq!(undo_depth(&controller), depth);
    assert_eq!(controller.session.assembly_mates[0].kind, MateKind::Angle);
    assert_eq!(controller.session.assembly_mates[0].value, Some(30.0));
    let (_, edge_dir) = body_edge(&controller, 203);
    assert!(
        (unsigned_angle(edge_dir, p(0.0, 0.0, 1.0)) - 30.0_f64.to_radians()).abs() < 1e-6,
        "the edge stays at 30 degrees: {edge_dir:?}"
    );
}
#[test]
fn perpendicular_and_angle_axis_edge_rows_survive_reopen() {
    let z = p(0.0, 0.0, 1.0);
    // Perpendicular row.
    let mut controller = controller_with(database());
    select(&mut controller, &[(100, Some(FACE0)), (202, Some(EDGE))]);
    perpendicular(&mut controller).expect("perpendicular axis/edge");
    let (_, dir0) = body_edge(&controller, 202);
    assert!(dot(dir0, z).abs() < 1e-6);
    mateflip(&mut controller).expect("MATEFLIP");
    let (anchor_before, dir_before) = body_edge(&controller, 202);
    approx(dot(dir_before, dir0), -1.0, "stored side is flipped");
    let snapshot = controller.snapshot_document().expect("snapshot");
    let rows = snapshot
        .tables
        .get(cad_db::TableKind::Mates)
        .expect("mates table");
    assert_eq!(rows[0]["kind"], "perpendicular");
    assert_eq!(rows[0]["flipped"], serde_json::json!(true));
    assert_eq!(
        rows[0]["sub_elements"],
        serde_json::json!(["brep:face:0/0", "mesh:edge-vertices:0:1"])
    );
    assert!(rows[0].get("value").is_none());
    let mut reopened = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    reopened
        .install_snapshot(
            &snapshot,
            PersistenceState::untitled(),
            Some("perpendicular-axis-edge".into()),
        )
        .expect("install");
    assert_eq!(
        reopened.session.assembly_mates[0].kind,
        MateKind::Perpendicular
    );
    assert!(reopened.session.assembly_mates[0].flipped);
    let (anchor_reopened, dir_reopened) = body_edge(&reopened, 202);
    assert!(length(sub(dir_reopened, dir_before)) < 1e-9);
    assert!(dot(dir_reopened, z).abs() < 1e-6);
    assert!(length(sub(anchor_reopened, anchor_before)) < 1e-9);
    assert!((dot(body_axis(&reopened, 100).1, z) - 1.0).abs() < 1e-9);
    select(&mut reopened, &[(100, Some(FACE0)), (202, Some(EDGE))]);
    let depth = undo_depth(&reopened);
    let settled = perpendicular(&mut reopened).expect("re-solve flipped perpendicular");
    assert!(
        settled.objects.is_empty(),
        "reopen steady state writes nothing"
    );
    assert_eq!(undo_depth(&reopened), depth);
    assert_eq!(reopened.session.assembly_mates.len(), 1);
    // Angle row.
    let mut controller = controller_with(database());
    select(&mut controller, &[(100, Some(FACE0)), (200, Some(EDGE))]);
    angle_mate(&mut controller, 30.0).expect("angle axis/edge");
    let requested = 30.0_f64.to_radians();
    let (_, unflipped) = body_edge(&controller, 200);
    mateflip(&mut controller).expect("MATEFLIP");
    let (anchor_before, dir_before) = body_edge(&controller, 200);
    assert!(
        length(sub(
            add(dir_before, unflipped),
            scale(z, 2.0 * requested.cos())
        )) < 1e-6,
        "the stored side is mirrored: {dir_before:?}"
    );
    let snapshot = controller.snapshot_document().expect("snapshot");
    let rows = snapshot
        .tables
        .get(cad_db::TableKind::Mates)
        .expect("mates table");
    assert_eq!(rows[0]["kind"], "angle");
    assert_eq!(rows[0]["value"], serde_json::json!(30.0));
    assert_eq!(rows[0]["flipped"], serde_json::json!(true));
    assert_eq!(
        rows[0]["sub_elements"],
        serde_json::json!(["brep:face:0/0", "mesh:edge-vertices:0:1"])
    );
    let mut reopened = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    reopened
        .install_snapshot(
            &snapshot,
            PersistenceState::untitled(),
            Some("angle-axis-edge".into()),
        )
        .expect("install");
    assert_eq!(reopened.session.assembly_mates[0].kind, MateKind::Angle);
    assert_eq!(reopened.session.assembly_mates[0].value, Some(30.0));
    assert!(reopened.session.assembly_mates[0].flipped);
    let (anchor_reopened, dir_reopened) = body_edge(&reopened, 200);
    assert!(length(sub(dir_reopened, dir_before)) < 1e-9);
    assert!((unsigned_angle(dir_reopened, z) - requested).abs() < 1e-6);
    assert!(length(sub(anchor_reopened, anchor_before)) < 1e-9);
    select(&mut reopened, &[(100, Some(FACE0)), (200, Some(EDGE))]);
    let depth = undo_depth(&reopened);
    let settled = angle_mate(&mut reopened, 30.0).expect("settled angle axis/edge");
    assert!(
        settled.objects.is_empty(),
        "reopen steady state writes nothing"
    );
    assert_eq!(undo_depth(&reopened), depth);
    assert_eq!(reopened.session.assembly_mates.len(), 1);
    assert!(reopened.session.assembly_mates[0].flipped);
}
#[test]
fn axis_edge_angle_and_perpendicular_refuse_invalid_and_mixed_pairs_without_writing() {
    let mut controller = controller_with(database());
    let bodies = [100u128, 103, 104, 200, 202, 203, 204];
    let placements_before: Vec<_> = bodies
        .iter()
        .map(|id| (*id, body_placement(&controller, *id)))
        .collect();
    let depth = undo_depth(&controller);
    select(&mut controller, &[(100, Some(FACE0)), (200, Some(EDGE))]);
    for value in [None, Some(-1.0), Some(180.5), Some(f64::NAN)] {
        let error = angle_mate_with_value(&mut controller, value).expect_err("invalid value");
        assert!(
            matches!(
                error,
                CadError::InvalidInput(ref message)
                    if message.contains("assembly.mate.invalid_value")
            ),
            "{value:?}: {error}"
        );
        assert!(controller.session.assembly_mates.is_empty(), "{value:?}");
        assert_eq!(undo_depth(&controller), depth, "{value:?}");
    }
    let concentric_cases: [[(u128, Option<&str>); 2]; 6] = [
        [(204, Some(FACE0)), (100, Some(FACE0))],
        [(100, Some(FACE0)), (204, Some(FACE0))],
        [(104, Some(FACE0)), (100, Some(FACE0))],
        [(100, Some(FACE0)), (104, Some(FACE0))],
        [(104, Some(FACE0)), (200, Some(EDGE))],
        [(200, Some(EDGE)), (104, Some(FACE0))],
    ];
    let mixed_cases: [[(u128, Option<&str>); 2]; 2] = [
        [(100, Some("brep:face:0/1")), (200, Some(EDGE))],
        [(200, Some(EDGE)), (100, Some("brep:face:0/1"))],
    ];
    for (kind, value) in [
        (MateKind::Angle, Some(30.0)),
        (MateKind::Perpendicular, None),
    ] {
        for refs in concentric_cases {
            select(&mut controller, &refs);
            let error = mate_with_value(&mut controller, kind, value).expect_err("mixed pair");
            assert!(
                matches!(
                    error,
                    CadError::InvalidInput(ref message)
                        if message.contains("assembly.mate.concentric_reference")
                ),
                "{kind:?} {refs:?}: {error}"
            );
            assert!(controller.session.assembly_mates.is_empty());
            assert_eq!(undo_depth(&controller), depth);
        }
        for refs in mixed_cases {
            select(&mut controller, &refs);
            let error = mate_with_value(&mut controller, kind, value).expect_err("face+edge");
            assert!(
                matches!(
                    error,
                    CadError::InvalidInput(ref message)
                        if message.contains("assembly.mate.reference_mix")
                ),
                "{kind:?} {refs:?}: {error}"
            );
            assert!(controller.session.assembly_mates.is_empty());
            assert_eq!(undo_depth(&controller), depth);
        }
    }
    select(
        &mut controller,
        &[(100, Some(FACE0)), (202, Some(EDGE)), (200, Some(EDGE))],
    );
    for (kind, value) in [
        (MateKind::Angle, Some(30.0)),
        (MateKind::Perpendicular, None),
    ] {
        let error = mate_with_value(&mut controller, kind, value).expect_err("three elements");
        assert!(
            matches!(
                error,
                CadError::InvalidInput(ref message)
                    if message.contains("assembly.mate.needs_two_components")
            ),
            "{kind:?}: {error}"
        );
        assert!(controller.session.assembly_mates.is_empty());
        assert_eq!(undo_depth(&controller), depth);
    }
    for (id, before) in &placements_before {
        assert_same_placement(
            before,
            &body_placement(&controller, *id),
            &format!("body {id} untouched"),
        );
    }
}
#[test]
fn mateflip_refuses_degenerate_axis_edge_angle_flips_without_writing() {
    for degrees in [0.0_f64, 180.0] {
        let mut controller = controller_with(database());
        select(&mut controller, &[(100, Some(FACE0)), (200, Some(EDGE))]);
        angle_mate(&mut controller, degrees)
            .unwrap_or_else(|error| panic!("MATE ANGLE {degrees}: {error}"));
        let (anchor_before, before) = body_edge(&controller, 200);
        let depth_before = undo_depth(&controller);
        let error = mateflip(&mut controller).expect_err("no other side");
        assert!(
            matches!(
                error,
                CadError::InvalidInput(ref message)
                    if message.contains(
                        "mateflip.unsupported_reference: the last angle mate has no flipped solution"
                    )
            ),
            "{degrees}: {error}"
        );
        assert!(!controller.session.assembly_mates[0].flipped);
        assert_eq!(controller.session.assembly_mates.len(), 1);
        assert_eq!(undo_depth(&controller), depth_before, "zero writes");
        let (anchor_after, after) = body_edge(&controller, 200);
        assert!(length(sub(after, before)) < 1e-9);
        assert!(length(sub(anchor_after, anchor_before)) < 1e-9);
    }
}
