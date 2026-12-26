//! Distance mates between a cylindrical/conical B-rep face axis and a linear
//! mesh edge: the second component is translated along the common perpendicular
//! of the two unit supporting lines (for parallel lines, along their
//! perpendicular separation) so the shortest line-to-line distance is the value
//! on the side the second reference is on. References keep their directions
//! (no rotation), segment endpoints do not bound the distance, and either
//! selection order translates the second component's body. `MATEFLIP` moves the
//! second component to the other side once and keeps the row's toggled flag;
//! the steady-state solver keeps the stored side on reopen and later solves. A
//! zero distance refuses `MATEFLIP`; collinear/coincident pairs (no unique
//! separation direction) and planar faces with non-parallel axes or edges (no
//! line-to-plane distance) are refused under `assembly.mate.distance_reference`
//! without writing.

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
type DistanceRefsCase<'a> = ([(u128, Option<&'a str>); 2], f64, &'a str);

/// `brep:face:0/0` is face 0 of the cylinder/cone axes and of plane body 204.
const CYL: &str = "brep:face:0/0";
const FACE: &str = "brep:face:0/0";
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

/// Fixture bodies:
/// - 100: cylinder axis Z through the origin (skew edge 200 is 4 away along +Y)
/// - 103: cone axis Z through (8, 0, 0) (radius None)
/// - 200: mesh edge 0:1 along +X through (0, 4, 8), anchor (5, 4, 8)
/// - 201: mesh edge 0:1 along +Z through (5, 0, 0), anchor (5, 0, 5)
///   (parallel to axis 100, separation 5 along +X)
/// - 202: mesh edge 0:1 along +Z through the origin, anchor (0, 0, 5)
///   (collinear with axis 100)
/// - 204: planar face (normal +Z) at z = 5 for the non-parallel refusals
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
        edge_body(200, p(0.0, 4.0, 8.0), p(10.0, 4.0, 8.0), p(0.0, 0.0, 1.0)),
        edge_body(201, p(5.0, 0.0, 0.0), p(5.0, 0.0, 10.0), p(1.0, 0.0, 0.0)),
        edge_body(202, p(0.0, 0.0, 0.0), p(0.0, 0.0, 10.0), p(1.0, 0.0, 0.0)),
        plane_body(204, [0.0, 0.0, 5.0], [0.0, 0.0, 1.0]),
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
fn line_distance(first: Line, second: Line) -> f64 {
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

#[test]
fn skew_axis_edge_distance_moves_the_second_edge_and_flips() {
    let mut controller = controller_with(database());
    let first_before = body_placement(&controller, 100);
    let second_before = body_placement(&controller, 200);
    let depth_before = undo_depth(&controller);
    approx(
        line_distance(body_axis(&controller, 100), body_edge(&controller, 200)),
        4.0,
        "initial line distance",
    );

    select(&mut controller, &[(100, Some(CYL)), (200, Some(EDGE))]);
    let outcome = distance(&mut controller, 2.0).expect("MATE DISTANCE 2");
    assert!(has_diagnostic(&outcome, "assembly.mate.applied"));
    assert_eq!(controller.session.assembly_mates.len(), 1);
    let row = &controller.session.assembly_mates[0];
    assert_eq!(row.kind, MateKind::Distance);
    assert_eq!(row.value, Some(2.0));
    assert!(!row.flipped);
    assert_eq!(
        row.sub_elements,
        vec![Some(CYL.to_string()), Some(EDGE.to_string())]
    );
    approx_point(
        body_edge(&controller, 200).0,
        p(5.0, 2.0, 8.0),
        "second anchor at y=2",
    );
    approx(
        line_distance(body_axis(&controller, 100), body_edge(&controller, 200)),
        2.0,
        "supporting-line distance is 2",
    );
    assert_same_placement(
        &first_before,
        &body_placement(&controller, 100),
        "the axis component stays put",
    );
    let second_after = body_placement(&controller, 200);
    assert_same_matrix(
        &second_before.0,
        &second_after.0,
        "an axis/edge distance only translates the second component",
    );
    approx_point(
        sub(second_after.1, second_before.1),
        p(0.0, -2.0, 0.0),
        "the placement moves by (0, -2, 0)",
    );
    assert_eq!(undo_depth(&controller), depth_before + 1, "one undo step");

    let settled = distance(&mut controller, 2.0).expect("settled distance");
    assert!(settled.objects.is_empty(), "a settled distance is a no-op");
    assert_eq!(undo_depth(&controller), depth_before + 1);

    let outcome = mateflip(&mut controller).expect("MATEFLIP");
    assert!(has_diagnostic(&outcome, "mateflip.applied"));
    assert!(applied_message(&outcome).contains("flipped=true"));
    assert!(controller.session.assembly_mates[0].flipped);
    approx_point(
        body_edge(&controller, 200).0,
        p(5.0, -2.0, 8.0),
        "the flipped side is y=-2",
    );
    approx(
        line_distance(body_axis(&controller, 100), body_edge(&controller, 200)),
        2.0,
        "flipped distance is still 2",
    );
    let back = mateflip(&mut controller).expect("MATEFLIP back");
    assert!(applied_message(&back).contains("flipped=false"));
    assert!(!controller.session.assembly_mates[0].flipped);
    approx(body_edge(&controller, 200).0.y, 2.0, "back to y=2");

    mateflip(&mut controller).expect("third MATEFLIP");
    approx(body_edge(&controller, 200).0.y, -2.0, "third flip");
    let depth_before_undo = undo_depth(&controller);
    execute(&mut controller, CommandId::Undo, CommandPayload::None).expect("UNDO");
    assert_eq!(undo_depth(&controller), depth_before_undo - 1);
    approx(
        body_edge(&controller, 200).0.y,
        2.0,
        "undo restores the pre-flip side",
    );
    assert!(
        controller.session.assembly_mates[0].flipped,
        "the session mate metadata is not part of the undo record"
    );
}

#[test]
fn reverse_order_axis_edge_distance_moves_the_axis_component() {
    let mut controller = controller_with(database());
    let edge_before = body_placement(&controller, 200);
    let axis_before = body_placement(&controller, 100);
    let depth_before = undo_depth(&controller);

    select(&mut controller, &[(200, Some(EDGE)), (100, Some(CYL))]);
    let outcome = distance(&mut controller, 2.0).expect("MATE DISTANCE 2");
    assert!(has_diagnostic(&outcome, "assembly.mate.applied"));
    assert_eq!(
        controller.session.assembly_mates[0].components,
        vec![EntityId(200), EntityId(100)]
    );
    assert_eq!(
        controller.session.assembly_mates[0].sub_elements,
        vec![Some(EDGE.to_string()), Some(CYL.to_string())]
    );
    approx_point(
        body_axis(&controller, 100).0,
        p(0.0, 2.0, 0.0),
        "axis anchor at y=2",
    );
    approx(
        line_distance(body_edge(&controller, 200), body_axis(&controller, 100)),
        2.0,
        "supporting-line distance is 2",
    );
    assert_same_placement(
        &edge_before,
        &body_placement(&controller, 200),
        "the edge component stays put",
    );
    let axis_now = body_placement(&controller, 100);
    assert_same_matrix(
        &axis_before.0,
        &axis_now.0,
        "an axis/edge distance only translates the second component",
    );
    approx_point(
        sub(axis_now.1, axis_before.1),
        p(0.0, 2.0, 0.0),
        "the axis placement moves by (0, 2, 0)",
    );
    assert_eq!(undo_depth(&controller), depth_before + 1, "one undo step");

    let outcome = mateflip(&mut controller).expect("MATEFLIP");
    assert!(has_diagnostic(&outcome, "mateflip.applied"));
    assert!(controller.session.assembly_mates[0].flipped);
    approx_point(
        body_axis(&controller, 100).0,
        p(0.0, 6.0, 0.0),
        "the flipped axis is y=6",
    );
    approx(
        line_distance(body_edge(&controller, 200), body_axis(&controller, 100)),
        2.0,
        "flipped distance is still 2",
    );
    let _back = mateflip(&mut controller).expect("MATEFLIP back");
    assert!(!controller.session.assembly_mates[0].flipped);
    approx_point(
        body_axis(&controller, 100).0,
        p(0.0, 2.0, 0.0),
        "the second flip returns to y=2",
    );
}

#[test]
fn parallel_axis_edge_distance_moves_along_the_separation() {
    let mut controller = controller_with(database());
    let first_before = body_placement(&controller, 100);
    let second_before = body_placement(&controller, 201);
    let depth_before = undo_depth(&controller);
    approx(
        line_distance(body_axis(&controller, 100), body_edge(&controller, 201)),
        5.0,
        "initial parallel separation",
    );

    select(&mut controller, &[(100, Some(CYL)), (201, Some(EDGE))]);
    let outcome = distance(&mut controller, 3.0).expect("MATE DISTANCE 3");
    assert!(has_diagnostic(&outcome, "assembly.mate.applied"));
    approx_point(
        body_edge(&controller, 201).0,
        p(3.0, 0.0, 5.0),
        "second anchor at x=3",
    );
    approx(
        line_distance(body_axis(&controller, 100), body_edge(&controller, 201)),
        3.0,
        "parallel separation is 3",
    );
    assert_same_placement(
        &first_before,
        &body_placement(&controller, 100),
        "the first component stays put",
    );
    let second_after = body_placement(&controller, 201);
    assert_same_matrix(
        &second_before.0,
        &second_after.0,
        "a parallel axis/edge distance only translates",
    );
    approx_point(
        sub(second_after.1, second_before.1),
        p(-2.0, 0.0, 0.0),
        "the placement moves by (-2, 0, 0)",
    );
    assert_eq!(undo_depth(&controller), depth_before + 1, "one undo step");
    let settled = distance(&mut controller, 3.0).expect("settled distance");
    assert!(settled.objects.is_empty());

    let outcome = mateflip(&mut controller).expect("MATEFLIP");
    assert!(has_diagnostic(&outcome, "mateflip.applied"));
    assert!(controller.session.assembly_mates[0].flipped);
    approx_point(
        body_edge(&controller, 201).0,
        p(-3.0, 0.0, 5.0),
        "the flipped side is x=-3",
    );
    approx(
        line_distance(body_axis(&controller, 100), body_edge(&controller, 201)),
        3.0,
        "flipped parallel separation is 3",
    );
    let _back = mateflip(&mut controller).expect("MATEFLIP back");
    assert!(!controller.session.assembly_mates[0].flipped);
    approx_point(
        body_edge(&controller, 201).0,
        p(3.0, 0.0, 5.0),
        "the second flip returns to x=3",
    );
    approx_point(
        body_placement(&controller, 100).1,
        first_before.1,
        "the first component is unchanged",
    );
}

#[test]
fn zero_axis_edge_distance_intersects_and_refuses_mateflip() {
    let mut controller = controller_with(database());
    let first_before = body_placement(&controller, 100);
    let depth_before = undo_depth(&controller);
    select(&mut controller, &[(100, Some(CYL)), (200, Some(EDGE))]);
    let outcome = distance(&mut controller, 0.0).expect("MATE DISTANCE 0");
    assert!(has_diagnostic(&outcome, "assembly.mate.applied"));
    assert_eq!(controller.session.assembly_mates[0].value, Some(0.0));
    assert!(!controller.session.assembly_mates[0].flipped);
    approx_point(
        body_edge(&controller, 200).0,
        p(5.0, 0.0, 8.0),
        "the edge lands on the axis' y=0 plane through the common perpendicular",
    );
    approx(
        line_distance(body_axis(&controller, 100), body_edge(&controller, 200)),
        0.0,
        "the supporting lines intersect at distance 0",
    );
    assert_same_placement(
        &first_before,
        &body_placement(&controller, 100),
        "the axis component is unchanged",
    );
    assert_eq!(undo_depth(&controller), depth_before + 1, "one undo step");
    let settled = distance(&mut controller, 0.0).expect("settled zero distance");
    assert!(settled.objects.is_empty(), "a zero distance stays settled");

    let depth_before = undo_depth(&controller);
    let second_after = body_placement(&controller, 200);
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
        &body_placement(&controller, 200),
        "the second component is unchanged by the refused flip",
    );
}

#[test]
fn cone_axis_edge_distance_works_in_both_orders() {
    // The fixture's body 103 is a cone, so its axis resolves with radius None.
    let mut controller = controller_with(database());
    let edge_before = body_placement(&controller, 200);
    let cone_before = body_placement(&controller, 103);

    select(&mut controller, &[(200, Some(EDGE)), (103, Some(CYL))]);
    let outcome = distance(&mut controller, 3.0).expect("MATE DISTANCE 3");
    assert!(has_diagnostic(&outcome, "assembly.mate.applied"));
    approx_point(
        body_axis(&controller, 103).0,
        p(8.0, 1.0, 0.0),
        "the cone axis anchor is y=1",
    );
    approx(
        line_distance(body_edge(&controller, 200), body_axis(&controller, 103)),
        3.0,
        "cone-axis/edge distance is 3",
    );
    assert_same_placement(
        &edge_before,
        &body_placement(&controller, 200),
        "the edge component stays put",
    );
    let cone_now = body_placement(&controller, 103);
    assert_same_matrix(
        &cone_before.0,
        &cone_now.0,
        "a cone-axis/edge distance only translates",
    );
    approx_point(
        sub(cone_now.1, cone_before.1),
        p(0.0, 1.0, 0.0),
        "the cone placement moves by (0, 1, 0)",
    );
    mateflip(&mut controller).expect("MATEFLIP");
    assert!(controller.session.assembly_mates[0].flipped);
    approx_point(
        body_axis(&controller, 103).0,
        p(8.0, 7.0, 0.0),
        "the flipped cone axis anchor is y=7",
    );
    approx(
        line_distance(body_edge(&controller, 200), body_axis(&controller, 103)),
        3.0,
        "flipped cone-axis/edge distance is 3",
    );

    // Cone axis first, edge second: the edge component translates.
    let mut controller = controller_with(database());
    let edge_before = body_placement(&controller, 200);
    select(&mut controller, &[(103, Some(CYL)), (200, Some(EDGE))]);
    let outcome = distance(&mut controller, 3.0).expect("MATE DISTANCE 3");
    assert!(has_diagnostic(&outcome, "assembly.mate.applied"));
    approx_point(
        body_edge(&controller, 200).0,
        p(5.0, 3.0, 8.0),
        "the edge anchor is y=3",
    );
    let edge_now = body_placement(&controller, 200);
    assert_same_matrix(
        &edge_before.0,
        &edge_now.0,
        "a cone-axis/edge distance only translates",
    );
    approx_point(
        sub(edge_now.1, edge_before.1),
        p(0.0, -1.0, 0.0),
        "the edge placement moves by (0, -1, 0)",
    );
    approx(
        line_distance(body_axis(&controller, 103), body_edge(&controller, 200)),
        3.0,
        "cone-axis/edge distance is 3",
    );
}

#[test]
fn axis_edge_distance_survives_reopen_and_is_a_no_op() {
    let mut controller = controller_with(database());
    select(&mut controller, &[(100, Some(CYL)), (200, Some(EDGE))]);
    distance(&mut controller, 2.0).expect("MATE DISTANCE 2");
    mateflip(&mut controller).expect("MATEFLIP");
    assert!(controller.session.assembly_mates[0].flipped);
    let (saved_anchor, _) = body_edge(&controller, 200);
    approx_point(
        saved_anchor,
        p(5.0, -2.0, 8.0),
        "flipped onto the negative Y side",
    );

    let snapshot = controller.snapshot_document().expect("snapshot");
    let rows = snapshot
        .tables
        .get(cad_db::TableKind::Mates)
        .expect("mates table");
    assert_eq!(rows[0]["kind"], "distance");
    assert_eq!(rows[0]["value"], serde_json::json!(2.0));
    assert_eq!(rows[0]["flipped"], serde_json::json!(true));
    assert_eq!(
        rows[0]["sub_elements"],
        serde_json::json!(["brep:face:0/0", "mesh:edge-vertices:0:1"])
    );
    assert_eq!(rows[0]["components"], serde_json::json!([100, 200]));

    let mut reopened = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    reopened
        .install_snapshot(
            &snapshot,
            PersistenceState::untitled(),
            Some("distance axis edge".into()),
        )
        .expect("install");
    assert_eq!(reopened.session.assembly_mates.len(), 1);
    assert_eq!(reopened.session.assembly_mates[0].kind, MateKind::Distance);
    assert_eq!(reopened.session.assembly_mates[0].value, Some(2.0));
    assert!(reopened.session.assembly_mates[0].flipped);
    assert_eq!(
        reopened.session.assembly_mates[0].sub_elements,
        vec![Some(CYL.to_string()), Some(EDGE.to_string())]
    );
    let (reopened_anchor, _) = body_edge(&reopened, 200);
    approx_point(reopened_anchor, saved_anchor, "reopen keeps the anchor");
    approx(
        line_distance(body_axis(&reopened, 100), body_edge(&reopened, 200)),
        2.0,
        "reopened axis/edge distance is 2",
    );

    select(&mut reopened, &[(100, Some(CYL)), (200, Some(EDGE))]);
    let depth = undo_depth(&reopened);
    let again = distance(&mut reopened, 2.0).expect("settled reopened distance");
    assert!(
        again.objects.is_empty(),
        "the reopened pair is already settled"
    );
    assert_eq!(undo_depth(&reopened), depth);
    assert_eq!(reopened.session.assembly_mates.len(), 1);
    approx(
        body_edge(&reopened, 200).0.y,
        -2.0,
        "keeps the flipped side",
    );
}

#[test]
fn axis_edge_distance_refuses_degenerate_and_non_parallel_pairs_without_writing() {
    let mut controller = controller_with(database());
    let bodies = [100u128, 103, 200, 201, 202, 204];
    let placements = |controller: &HostController| -> Vec<BodyPlacement> {
        bodies
            .iter()
            .map(|id| body_placement(controller, *id))
            .collect()
    };
    let before = placements(&controller);
    let depth_before = undo_depth(&controller);
    let cases: [DistanceRefsCase<'_>; 8] = [
        (
            [(100, Some(CYL)), (202, Some(EDGE))],
            5.0,
            "collinear axis-edge",
        ),
        (
            [(202, Some(EDGE)), (100, Some(CYL))],
            5.0,
            "collinear edge-axis",
        ),
        (
            [(100, Some(CYL)), (202, Some(EDGE))],
            0.0,
            "collinear axis-edge at zero",
        ),
        (
            [(202, Some(EDGE)), (100, Some(CYL))],
            0.0,
            "collinear edge-axis at zero",
        ),
        (
            [(204, Some(FACE)), (201, Some(EDGE))],
            5.0,
            "plane + non-parallel edge",
        ),
        (
            [(201, Some(EDGE)), (204, Some(FACE))],
            5.0,
            "non-parallel edge + plane",
        ),
        (
            [(204, Some(FACE)), (100, Some(CYL))],
            5.0,
            "plane + non-parallel axis",
        ),
        (
            [(100, Some(CYL)), (204, Some(FACE))],
            5.0,
            "non-parallel axis + plane",
        ),
    ];
    for (refs, value, label) in cases {
        select(&mut controller, &refs);
        let error = distance(&mut controller, value).expect_err(label);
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
fn axis_edge_distance_keeps_the_value_and_element_rejections() {
    let mut controller = controller_with(database());
    let before_axis = body_placement(&controller, 100);
    let before_edge = body_placement(&controller, 200);
    let depth_before = undo_depth(&controller);
    select(&mut controller, &[(100, Some(CYL)), (200, Some(EDGE))]);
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
        &[(100, Some(CYL)), (200, Some(EDGE)), (201, Some(EDGE))],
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
        &before_axis,
        &body_placement(&controller, 100),
        "body 100 untouched",
    );
    assert_same_placement(
        &before_edge,
        &body_placement(&controller, 200),
        "body 200 untouched",
    );
}
