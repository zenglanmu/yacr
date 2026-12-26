//! Coincident mates between linear references: two cylindrical/conical B-rep
//! axes, or an axis and a linear mesh edge in either order. The second
//! supporting line becomes collinear with the first (direction aligned, or
//! reversed when the row is flipped) while the axial slide stays free, only the
//! second component moves, one transaction / one undo step covers the solve,
//! and already-collinear pairs write nothing. `MATEFLIP` reverses the second
//! direction once and the solver keeps it; the persisted row survives reopen.
//! Spherical-centre, planar/axis and mixed face/edge pairs stay refused under
//! `assembly.mate.concentric_reference` / `reference_mix`, and edge/edge keeps
//! the existing face/edge path.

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

/// `brep:face:0/0` is face 0 (the cylinder/cone axis or the sphere) of every
/// fixture body; `brep:face:0/1` is the planar face of the axis bodies.
const FACE0: &str = "brep:face:0/0";
const FACE1: &str = "brep:face:0/1";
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
/// - 100: cylinder axis Z through the origin
/// - 101: cylinder axis X through (10, 5, 7)
/// - 103: cone axis Z through (8, 0, 0) (`radius: None` on the resolved axis)
/// - 105: cylinder axis Z through (0, 0, 3) (collinear with axis 100)
/// - 200: mesh edge along X through (0, 4, 8), anchor (5, 4, 8)
/// - 201: mesh edge along Z through (5, 0, 0), anchor (5, 0, 5)
/// - 202: mesh edge along Z through the origin, anchor (0, 0, 5)
///   (collinear with axis 100)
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
        axis_body(105, [0.0, 0.0, 3.0], [0.0, 0.0, 1.0], false),
        edge_body(200, p(0.0, 4.0, 8.0), p(10.0, 4.0, 8.0), p(0.0, 0.0, 1.0)),
        edge_body(201, p(5.0, 0.0, 0.0), p(5.0, 0.0, 10.0), p(1.0, 0.0, 0.0)),
        edge_body(202, p(0.0, 0.0, 0.0), p(0.0, 0.0, 10.0), p(1.0, 0.0, 0.0)),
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

fn coincident(controller: &mut HostController) -> Result<CommandOutcome, CadError> {
    execute(
        controller,
        CommandId::Mate,
        CommandPayload::Mate(AssemblyMateSpec {
            kind: MateKind::Coincident,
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

/// The shortest distance between two infinite supporting lines.
fn line_distance(first: Line, second: Line) -> f64 {
    let offset = sub(second.0, first.0);
    let n = cross(first.1, second.1);
    if length(n) > 1e-12 {
        dot(offset, unit(n)).abs()
    } else {
        let along = dot(offset, first.1);
        length(sub(offset, scale(first.1, along)))
    }
}

fn assert_collinear(first: Line, second: Line, label: &str) {
    assert!(
        line_distance(first, second) < 1e-9,
        "{label}: supporting-line distance {}",
        line_distance(first, second)
    );
}

#[test]
fn axis_axis_coincident_aligns_two_axes_flips_and_is_idempotent() {
    let mut controller = controller_with(database());
    let first_before = body_placement(&controller, 100);
    let second_before = body_placement(&controller, 101);
    let depth_before = undo_depth(&controller);
    let first_line = body_axis(&controller, 100);
    let second_line = body_axis(&controller, 101);
    assert!(
        dot(first_line.1, second_line.1).abs() < 1e-9,
        "perpendicular"
    );
    approx(
        line_distance(first_line, second_line),
        5.0,
        "initial skew distance",
    );

    select(&mut controller, &[(100, Some(FACE0)), (101, Some(FACE0))]);
    let outcome = coincident(&mut controller).expect("coincident axis/axis");
    assert!(has_diagnostic(&outcome, "assembly.mate.applied"));
    assert_eq!(controller.session.assembly_mates.len(), 1);
    let row = &controller.session.assembly_mates[0];
    assert_eq!(row.kind, MateKind::Coincident);
    assert_eq!(row.value, None);
    assert!(!row.flipped);
    assert_eq!(
        row.sub_elements,
        vec![Some(FACE0.to_string()), Some(FACE0.to_string())]
    );
    assert_eq!(undo_depth(&controller), depth_before + 1, "one undo step");
    assert_same_placement(
        &first_before,
        &body_placement(&controller, 100),
        "the first axis body is fixed",
    );
    let (a_anchor, a_axis) = body_axis(&controller, 100);
    let (b_anchor, b_axis) = body_axis(&controller, 101);
    assert!(
        (dot(a_axis, b_axis) - 1.0).abs() < 1e-9,
        "aligned: {b_axis:?}"
    );
    assert_collinear(
        body_axis(&controller, 100),
        body_axis(&controller, 101),
        "solved",
    );
    approx_point(b_anchor, p(0.0, 0.0, 7.0), "anchor on the first axis");
    approx(
        dot(sub(b_anchor, a_anchor), a_axis),
        7.0,
        "axial slide kept",
    );
    assert_ne!(
        second_before,
        body_placement(&controller, 101),
        "the second component moved"
    );

    // Repeating the mate on the settled pair writes nothing and dedupes.
    let depth_settled = undo_depth(&controller);
    let again = coincident(&mut controller).expect("repeat coincident");
    assert!(again.objects.is_empty(), "settled pair writes nothing");
    assert_eq!(controller.session.assembly_mates.len(), 1);
    assert_eq!(undo_depth(&controller), depth_settled);

    // MATEFLIP reverses the second direction while keeping it on the line.
    let flip = mateflip(&mut controller).expect("MATEFLIP");
    assert!(flip.diagnostics.iter().any(|diagnostic| {
        diagnostic.code == "mateflip.applied" && diagnostic.message.contains("flipped=true")
    }));
    assert!(controller.session.assembly_mates[0].flipped);
    assert_eq!(undo_depth(&controller), depth_settled + 1, "one flip step");
    assert_same_placement(
        &first_before,
        &body_placement(&controller, 100),
        "the first axis body stays fixed on flip",
    );
    let (flipped_anchor, flipped_axis) = body_axis(&controller, 101);
    assert!((dot(flipped_axis, a_axis) + 1.0).abs() < 1e-9, "reversed");
    assert_collinear(
        body_axis(&controller, 100),
        body_axis(&controller, 101),
        "flipped",
    );
    approx_point(flipped_anchor, p(0.0, 0.0, 7.0), "flip keeps the anchor");

    // A steady solve with the flipped flag stays a no-op.
    let depth_flipped = undo_depth(&controller);
    let steady = coincident(&mut controller).expect("settled flipped pair");
    assert!(
        steady.objects.is_empty(),
        "steady flipped pair writes nothing"
    );
    assert_eq!(undo_depth(&controller), depth_flipped);

    mateflip(&mut controller).expect("MATEFLIP back");
    assert!(!controller.session.assembly_mates[0].flipped);
    let (back_anchor, back_axis) = body_axis(&controller, 101);
    assert!((dot(back_axis, a_axis) - 1.0).abs() < 1e-9, "flipped back");
    assert_collinear(
        body_axis(&controller, 100),
        body_axis(&controller, 101),
        "flipped back",
    );
    approx_point(back_anchor, p(0.0, 0.0, 7.0), "flip back keeps the anchor");
}

#[test]
fn axis_axis_coincident_is_one_transaction_and_one_undo_step() {
    let mut controller = controller_with(database());
    let before_a = body_placement(&controller, 100);
    let before_b = body_placement(&controller, 101);
    let depth_before = undo_depth(&controller);
    select(&mut controller, &[(100, Some(FACE0)), (101, Some(FACE0))]);
    coincident(&mut controller).expect("coincident axis/axis");
    assert_eq!(undo_depth(&controller), depth_before + 1);
    execute(&mut controller, CommandId::Undo, CommandPayload::None).expect("UNDO");
    assert_eq!(undo_depth(&controller), depth_before);
    assert_same_placement(&before_a, &body_placement(&controller, 100), "undo first");
    assert_same_placement(&before_b, &body_placement(&controller, 101), "undo second");
    assert_eq!(
        controller.session.assembly_mates.len(),
        1,
        "the session mate row is not part of the undo record"
    );
}

#[test]
fn axis_edge_coincident_moves_the_second_edge_and_flips() {
    let mut controller = controller_with(database());
    let first_before = body_placement(&controller, 100);
    let edge_before = body_placement(&controller, 200);
    let depth_before = undo_depth(&controller);
    approx(
        line_distance(body_axis(&controller, 100), body_edge(&controller, 200)),
        4.0,
        "initial skew distance",
    );
    select(&mut controller, &[(100, Some(FACE0)), (200, Some(EDGE))]);
    let outcome = coincident(&mut controller).expect("axis/edge coincident");
    assert!(has_diagnostic(&outcome, "assembly.mate.applied"));
    let row = &controller.session.assembly_mates[0];
    assert_eq!(row.kind, MateKind::Coincident);
    assert_eq!(
        row.sub_elements,
        vec![Some(FACE0.to_string()), Some(EDGE.to_string())]
    );
    assert_eq!(undo_depth(&controller), depth_before + 1, "one undo step");
    assert_same_placement(
        &first_before,
        &body_placement(&controller, 100),
        "the axis body is fixed",
    );
    let (a_anchor, a_axis) = body_axis(&controller, 100);
    let (edge_anchor, edge_dir) = body_edge(&controller, 200);
    assert!(
        (dot(a_axis, edge_dir) - 1.0).abs() < 1e-9,
        "edge aligned: {edge_dir:?}"
    );
    assert_collinear(
        body_axis(&controller, 100),
        body_edge(&controller, 200),
        "solved",
    );
    approx_point(edge_anchor, p(0.0, 0.0, 8.0), "edge anchor on the axis");
    approx(
        dot(sub(edge_anchor, a_anchor), a_axis),
        8.0,
        "axial slide kept",
    );
    assert_ne!(
        edge_before,
        body_placement(&controller, 200),
        "the edge moved"
    );

    let depth_settled = undo_depth(&controller);
    let again = coincident(&mut controller).expect("repeat axis/edge");
    assert!(again.objects.is_empty(), "settled pair writes nothing");
    assert_eq!(undo_depth(&controller), depth_settled);

    let flip = mateflip(&mut controller).expect("MATEFLIP");
    assert!(has_diagnostic(&flip, "mateflip.applied"));
    assert!(controller.session.assembly_mates[0].flipped);
    let (flipped_anchor, flipped_dir) = body_edge(&controller, 200);
    assert!(
        (dot(flipped_dir, a_axis) + 1.0).abs() < 1e-9,
        "edge reversed"
    );
    assert_collinear(
        body_axis(&controller, 100),
        body_edge(&controller, 200),
        "flipped",
    );
    approx_point(flipped_anchor, p(0.0, 0.0, 8.0), "flip keeps the anchor");

    let back = mateflip(&mut controller).expect("MATEFLIP back");
    assert!(has_diagnostic(&back, "mateflip.applied"));
    assert!(!controller.session.assembly_mates[0].flipped);
    let (_, back_dir) = body_edge(&controller, 200);
    assert!(
        (dot(back_dir, a_axis) - 1.0).abs() < 1e-9,
        "edge flipped back"
    );
    assert_collinear(
        body_axis(&controller, 100),
        body_edge(&controller, 200),
        "flipped back",
    );
}

#[test]
fn edge_axis_coincident_moves_the_second_axis_and_flips() {
    let mut controller = controller_with(database());
    let edge_before = body_placement(&controller, 200);
    let axis_before = body_placement(&controller, 100);
    let depth_before = undo_depth(&controller);
    select(&mut controller, &[(200, Some(EDGE)), (100, Some(FACE0))]);
    coincident(&mut controller).expect("edge/axis coincident");
    let row = &controller.session.assembly_mates[0];
    assert_eq!(
        row.sub_elements,
        vec![Some(EDGE.to_string()), Some(FACE0.to_string())]
    );
    assert_eq!(undo_depth(&controller), depth_before + 1, "one undo step");
    assert_same_placement(
        &edge_before,
        &body_placement(&controller, 200),
        "the edge body is fixed",
    );
    assert_ne!(
        axis_before,
        body_placement(&controller, 100),
        "the axis moved"
    );
    let (edge_anchor, edge_dir) = body_edge(&controller, 200);
    let (axis_anchor, axis_dir) = body_axis(&controller, 100);
    assert!(
        (dot(edge_dir, axis_dir) - 1.0).abs() < 1e-9,
        "axis aligned: {axis_dir:?}"
    );
    assert_collinear(
        body_edge(&controller, 200),
        body_axis(&controller, 100),
        "solved",
    );
    approx_point(
        axis_anchor,
        p(0.0, 4.0, 8.0),
        "axis anchor on the edge line",
    );
    approx(
        dot(sub(axis_anchor, edge_anchor), edge_dir),
        -5.0,
        "axial slide kept",
    );

    let depth_settled = undo_depth(&controller);
    let again = coincident(&mut controller).expect("repeat edge/axis");
    assert!(again.objects.is_empty(), "settled pair writes nothing");
    assert_eq!(undo_depth(&controller), depth_settled);

    let flip = mateflip(&mut controller).expect("MATEFLIP");
    assert!(has_diagnostic(&flip, "mateflip.applied"));
    let (flipped_anchor, flipped_dir) = body_axis(&controller, 100);
    assert!(
        (dot(flipped_dir, edge_dir) + 1.0).abs() < 1e-9,
        "axis reversed"
    );
    assert_collinear(
        body_edge(&controller, 200),
        body_axis(&controller, 100),
        "flipped",
    );
    approx_point(flipped_anchor, p(0.0, 4.0, 8.0), "flip keeps the anchor");
}

#[test]
fn axis_edge_coincident_accepts_a_cone_axis_in_either_order() {
    let mut controller = controller_with(database());
    let cone_before = body_placement(&controller, 103);
    approx(
        line_distance(body_axis(&controller, 103), body_edge(&controller, 201)),
        3.0,
        "initial parallel offset",
    );
    select(&mut controller, &[(103, Some(FACE0)), (201, Some(EDGE))]);
    coincident(&mut controller).expect("cone axis/edge coincident");
    assert_same_placement(
        &cone_before,
        &body_placement(&controller, 103),
        "the cone body is fixed",
    );
    let (cone_anchor, cone_dir) = body_axis(&controller, 103);
    let (edge_anchor, edge_dir) = body_edge(&controller, 201);
    assert!((dot(cone_dir, edge_dir) - 1.0).abs() < 1e-9, "edge aligned");
    assert_collinear(
        body_axis(&controller, 103),
        body_edge(&controller, 201),
        "solved",
    );
    approx_point(
        edge_anchor,
        p(8.0, 0.0, 5.0),
        "edge anchor on the cone axis",
    );
    approx(
        dot(sub(edge_anchor, cone_anchor), cone_dir),
        5.0,
        "axial slide kept",
    );

    // Reversed order: the cone axis (second) moves onto the edge line.
    let mut controller = controller_with(database());
    let edge_before = body_placement(&controller, 201);
    select(&mut controller, &[(201, Some(EDGE)), (103, Some(FACE0))]);
    coincident(&mut controller).expect("edge/cone axis coincident");
    assert_same_placement(
        &edge_before,
        &body_placement(&controller, 201),
        "the edge body is fixed",
    );
    let (cone_anchor, cone_dir) = body_axis(&controller, 103);
    let (edge_anchor, edge_dir) = body_edge(&controller, 201);
    assert!(
        (dot(cone_dir, edge_dir) - 1.0).abs() < 1e-9,
        "cone axis aligned"
    );
    assert_collinear(
        body_edge(&controller, 201),
        body_axis(&controller, 103),
        "solved",
    );
    approx_point(
        cone_anchor,
        p(5.0, 0.0, 0.0),
        "cone anchor on the edge line",
    );
    approx(
        dot(sub(cone_anchor, edge_anchor), edge_dir),
        -5.0,
        "axial slide kept",
    );

    mateflip(&mut controller).expect("MATEFLIP");
    let (_, flipped_dir) = body_axis(&controller, 103);
    assert!(
        (dot(flipped_dir, edge_dir) + 1.0).abs() < 1e-9,
        "cone axis reversed"
    );
    assert_collinear(
        body_edge(&controller, 201),
        body_axis(&controller, 103),
        "flipped",
    );
}

#[test]
fn already_collinear_linear_pairs_write_nothing() {
    // Two axes on the same line (Z through the origin; second anchor z=3).
    let mut controller = controller_with(database());
    let first_before = body_placement(&controller, 100);
    let second_before = body_placement(&controller, 105);
    let depth_before = undo_depth(&controller);
    select(&mut controller, &[(100, Some(FACE0)), (105, Some(FACE0))]);
    let outcome = coincident(&mut controller).expect("collinear axes");
    assert!(has_diagnostic(&outcome, "assembly.mate.applied"));
    assert!(
        outcome.objects.is_empty(),
        "a collinear pair writes nothing"
    );
    assert_eq!(undo_depth(&controller), depth_before);
    assert_eq!(controller.session.assembly_mates.len(), 1);
    assert_same_placement(
        &first_before,
        &body_placement(&controller, 100),
        "first untouched",
    );
    assert_same_placement(
        &second_before,
        &body_placement(&controller, 105),
        "second untouched",
    );

    // An axis and an edge already sharing its supporting line.
    let mut controller = controller_with(database());
    let axis_before = body_placement(&controller, 100);
    let edge_before = body_placement(&controller, 202);
    let depth_before = undo_depth(&controller);
    select(&mut controller, &[(100, Some(FACE0)), (202, Some(EDGE))]);
    let outcome = coincident(&mut controller).expect("collinear axis/edge");
    assert!(has_diagnostic(&outcome, "assembly.mate.applied"));
    assert!(
        outcome.objects.is_empty(),
        "a collinear pair writes nothing"
    );
    assert_eq!(undo_depth(&controller), depth_before);
    assert_eq!(controller.session.assembly_mates.len(), 1);
    assert_same_placement(
        &axis_before,
        &body_placement(&controller, 100),
        "axis untouched",
    );
    assert_same_placement(
        &edge_before,
        &body_placement(&controller, 202),
        "edge untouched",
    );
}

#[test]
fn coincident_axis_edge_row_and_flip_survive_reopen() {
    let mut controller = controller_with(database());
    select(&mut controller, &[(100, Some(FACE0)), (200, Some(EDGE))]);
    coincident(&mut controller).expect("axis/edge coincident");
    mateflip(&mut controller).expect("MATEFLIP");
    let (_, a_axis) = body_axis(&controller, 100);
    let snapshot = controller.snapshot_document().expect("snapshot");
    let rows = snapshot
        .tables
        .get(cad_db::TableKind::Mates)
        .expect("mates table");
    assert_eq!(rows[0]["kind"], "coincident");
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
            Some("coincident".into()),
        )
        .expect("install");
    assert_eq!(reopened.session.assembly_mates.len(), 1);
    assert_eq!(
        reopened.session.assembly_mates[0].kind,
        MateKind::Coincident
    );
    assert!(reopened.session.assembly_mates[0].flipped);
    let (reopened_anchor, reopened_dir) = body_edge(&reopened, 200);
    assert!(
        (dot(reopened_dir, a_axis) + 1.0).abs() < 1e-9,
        "reopened edge stays reversed"
    );
    assert_collinear(
        body_axis(&reopened, 100),
        body_edge(&reopened, 200),
        "reopened",
    );
    approx_point(reopened_anchor, p(0.0, 0.0, 8.0), "reopened anchor");
}

#[test]
fn coincident_refuses_spheres_planes_and_mixed_face_edge_pairs() {
    let mut controller = controller_with(database());
    let depth_before = undo_depth(&controller);
    let placements: Vec<_> = [100u128, 101, 104, 107, 200]
        .iter()
        .map(|id| (*id, body_placement(&controller, *id)))
        .collect();
    let cases: [([(u128, Option<&str>); 2], &str); 5] = [
        ([(104, Some(FACE0)), (100, Some(FACE0))], "sphere and axis"),
        ([(100, Some(FACE0)), (104, Some(FACE0))], "axis and sphere"),
        (
            [(104, Some(FACE0)), (107, Some(FACE0))],
            "sphere and sphere",
        ),
        ([(100, Some(FACE1)), (101, Some(FACE0))], "plane and axis"),
        ([(101, Some(FACE0)), (100, Some(FACE1))], "axis and plane"),
    ];
    for (refs, label) in cases {
        select(&mut controller, &refs);
        let error = coincident(&mut controller).expect_err(label);
        assert!(
            matches!(
                error,
                CadError::InvalidInput(ref message)
                    if message.contains("assembly.mate.concentric_reference")
                        && message.contains(
                            "by a coincident mate when both references are linear (axis/edge)"
                        )
            ),
            "{label}: {error}"
        );
        assert!(controller.session.assembly_mates.is_empty(), "{label}");
        assert_eq!(
            undo_depth(&controller),
            depth_before,
            "{label}: zero writes"
        );
        for (id, before) in &placements {
            assert_same_placement(
                before,
                &body_placement(&controller, *id),
                &format!("{label}: body {id} untouched"),
            );
        }
    }

    // A planar face with a linear mesh edge keeps the existing mix refusal.
    select(&mut controller, &[(100, Some(FACE1)), (200, Some(EDGE))]);
    let error = coincident(&mut controller).expect_err("face and edge");
    assert!(
        matches!(error, CadError::InvalidInput(ref message) if message.contains("assembly.mate.reference_mix")),
        "{error}"
    );
    assert!(controller.session.assembly_mates.is_empty());
    assert_eq!(undo_depth(&controller), depth_before, "zero writes");
}

#[test]
fn edge_edge_coincident_keeps_the_existing_face_edge_path() {
    let mut controller = controller_with(database());
    let first_before = body_placement(&controller, 200);
    let second_before = body_placement(&controller, 201);
    let depth_before = undo_depth(&controller);
    select(&mut controller, &[(200, Some(EDGE)), (201, Some(EDGE))]);
    let outcome = coincident(&mut controller).expect("edge/edge coincident");
    assert!(has_diagnostic(&outcome, "assembly.mate.applied"));
    let row = &controller.session.assembly_mates[0];
    assert_eq!(row.kind, MateKind::Coincident);
    assert_eq!(
        row.sub_elements,
        vec![Some(EDGE.to_string()), Some(EDGE.to_string())]
    );
    assert_eq!(undo_depth(&controller), depth_before + 1, "one undo step");
    assert_same_placement(
        &first_before,
        &body_placement(&controller, 200),
        "the first edge body is fixed",
    );
    assert_ne!(
        second_before,
        body_placement(&controller, 201),
        "the second edge moved"
    );
    let (first_anchor, first_dir) = body_edge(&controller, 200);
    let (second_anchor, second_dir) = body_edge(&controller, 201);
    assert!(
        (dot(first_dir, second_dir) - 1.0).abs() < 1e-9,
        "directions aligned"
    );
    assert_collinear(
        body_edge(&controller, 200),
        body_edge(&controller, 201),
        "solved",
    );
    approx_point(second_anchor, first_anchor, "edge anchors coincide");

    let flip = mateflip(&mut controller).expect("MATEFLIP");
    assert!(has_diagnostic(&flip, "mateflip.applied"));
    let (flipped_anchor, flipped_dir) = body_edge(&controller, 201);
    assert!(
        (dot(flipped_dir, first_dir) + 1.0).abs() < 1e-9,
        "flipped edge reverses"
    );
    assert_collinear(
        body_edge(&controller, 200),
        body_edge(&controller, 201),
        "flipped",
    );
    approx_point(flipped_anchor, first_anchor, "flip keeps the edge anchors");
}
