//! Distance mates between a planar face and a spherical face centre: the
//! signed centre-to-plane distance is the value on the side the centre is
//! currently on, and only the second reference's component translates along
//! the plane normal (no rotation). The formula mirrors the plane/sphere
//! `MATE TANGENT` delta with the value in place of the radius.
//! `MATEFLIP` moves the pair to the opposite side once and keeps the row's
//! toggled flag; the steady-state solver keeps the stored side on reopen and
//! on later solves. A zero distance puts the centre on the plane and refuses
//! `MATEFLIP` without writing. Other centre pairs (axis, edge, another centre)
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

const FACE: &str = "brep:face:0/0";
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

/// One solid body whose face 0 is a sphere centred at `center` with `radius`
/// and face 1 is a plane through the centre.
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
    let vertices = vec![c, p(c.x + radius, c.y, c.z), p(c.x, c.y + radius, c.z)];
    body(id, faces, vertices)
}

/// One solid body whose face 0 is the plane through `origin` with unit
/// `normal`.
fn plane_body(id: u128, origin: [f64; 3], normal: [f64; 3]) -> DbEntity {
    let o = p(origin[0], origin[1], origin[2]);
    let n = unit(p(normal[0], normal[1], normal[2]));
    let helper = if n.x.abs() < 0.9 {
        p(1.0, 0.0, 0.0)
    } else {
        p(0.0, 1.0, 0.0)
    };
    let u = unit(cross(n, helper));
    let faces = vec![planar_face(0, o, n, u)];
    let vertices = vec![o, add(o, u), add(o, n)];
    body(id, faces, vertices)
}

/// One solid body whose face 0 is a cylinder along `axis` (an axis reference).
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

/// Fixture bodies:
/// - 100: plane `z = 0` with normal `+Z` (face 0)
/// - 101: sphere centred at `(2, 3, 8)` with radius 3 (face 0)
/// - 102: sphere centred at `(0, 0, -4)` with radius 2 (negative side)
/// - 103: cylinder axis along `+Y` through `(20, 8, 4)` (face 0)
/// - 104: sphere centred at `(6, 0, 2)` with radius 1.5 (second centre)
fn database() -> DrawingDatabase {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .expect("layer");
    builder
        .insert_entity(plane_body(100, [0.0, 0.0, 0.0], [0.0, 0.0, 1.0]))
        .expect("plane");
    builder
        .insert_entity(sphere_body(101, [2.0, 3.0, 8.0], 3.0))
        .expect("sphere A");
    builder
        .insert_entity(sphere_body(102, [0.0, 0.0, -4.0], 2.0))
        .expect("sphere B");
    builder
        .insert_entity(cylinder_body(103, [20.0, 8.0, 4.0], [0.0, 1.0, 0.0]))
        .expect("cylinder");
    builder
        .insert_entity(sphere_body(104, [6.0, 0.0, 2.0], 1.5))
        .expect("sphere C");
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

/// The world centre and placement-scaled radius of face 0's sphere.
fn sphere_face(controller: &HostController, id: u128) -> (Point3, f64) {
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
        .expect("sphere face");
    let BrepSurface::Sphere { center, radius, .. } = &face.surface else {
        panic!("face 0 is not a sphere");
    };
    let placement = brep.placement.unwrap_or_else(BrepPlacement::identity);
    (
        placement.apply(*center),
        radius.abs() * placement.scale.abs(),
    )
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
    (
        placement.apply(*origin),
        unit(placement.apply_direction(normal)),
    )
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

/// The signed distance from the sphere centre to the plane along the plane
/// normal.
fn signed_center_distance(center: Point3, plane_anchor: Point3, plane_normal: Point3) -> f64 {
    dot(sub(center, plane_anchor), plane_normal)
}

fn assert_center_distance(
    controller: &HostController,
    sphere: u128,
    plane: u128,
    wanted: f64,
    label: &str,
) {
    let (center, _) = sphere_face(controller, sphere);
    let (anchor, normal) = plane_face(controller, plane, 0);
    approx(
        signed_center_distance(center, anchor, normal),
        wanted,
        label,
    );
}

#[test]
fn a_plane_sphere_distance_moves_the_second_sphere_and_flips_and_undos() {
    let mut controller = controller_with(database());
    let plane_before = body_placement(&controller, 100);
    let sphere_before = body_placement(&controller, 101);
    let depth_before = undo_depth(&controller);
    let (anchor_before, normal_before) = plane_face(&controller, 100, 0);
    let (center_before, _) = sphere_face(&controller, 101);
    approx_point(center_before, p(2.0, 3.0, 8.0), "initial centre");
    approx_point(anchor_before, p(0.0, 0.0, 0.0), "initial plane anchor");
    approx_point(normal_before, p(0.0, 0.0, 1.0), "initial plane normal");
    approx(
        signed_center_distance(center_before, anchor_before, normal_before),
        8.0,
        "initial signed distance",
    );

    select(&mut controller, &[(100, Some(FACE)), (101, Some(FACE))]);
    let outcome = distance(&mut controller, 5.0).expect("MATE DISTANCE 5");
    assert!(has_diagnostic(&outcome, "assembly.mate.applied"));
    assert_eq!(controller.session.assembly_mates.len(), 1);
    let row = &controller.session.assembly_mates[0];
    assert_eq!(row.kind, MateKind::Distance);
    assert_eq!(row.value, Some(5.0));
    assert!(!row.flipped);
    assert_eq!(row.components, vec![EntityId(100), EntityId(101)]);
    assert_eq!(
        row.sub_elements,
        vec![Some(FACE.to_string()), Some(FACE.to_string())]
    );

    let (center_after, _) = sphere_face(&controller, 101);
    approx_point(
        center_after,
        p(2.0, 3.0, 5.0),
        "the sphere centre moves to z = 5",
    );
    assert_center_distance(&controller, 101, 100, 5.0, "centre-to-plane = 5");
    let (anchor_after, normal_after) = plane_face(&controller, 100, 0);
    approx_point(anchor_after, anchor_before, "the plane anchor stays put");
    approx_point(normal_after, normal_before, "the plane normal stays put");
    assert_same_placement(
        &plane_before,
        &body_placement(&controller, 100),
        "the first component stays put",
    );
    let sphere_after = body_placement(&controller, 101);
    assert_same_matrix(
        &sphere_before.0,
        &sphere_after.0,
        "a point distance only translates the sphere",
    );
    approx_point(
        sub(sphere_after.1, sphere_before.1),
        p(0.0, 0.0, -3.0),
        "the sphere placement moves by (0, 0, -3)",
    );
    approx(sphere_after.2, sphere_before.2, "the scale is unchanged");
    assert_eq!(undo_depth(&controller), depth_before + 1, "one undo step");

    // Re-solving the settled pair writes nothing.
    let settled = distance(&mut controller, 5.0).expect("settled distance");
    assert!(
        settled.objects.is_empty(),
        "a settled face/centre distance is a no-op"
    );
    assert_eq!(controller.session.assembly_mates.len(), 1);
    assert_eq!(undo_depth(&controller), depth_before + 1);

    // MATEFLIP moves the sphere to the other side of the plane: z = -5.
    let outcome = mateflip(&mut controller).expect("MATEFLIP");
    assert!(has_diagnostic(&outcome, "mateflip.applied"));
    assert!(applied_message(&outcome).contains("flipped=true"));
    assert!(controller.session.assembly_mates[0].flipped);
    approx_point(
        sphere_face(&controller, 101).0,
        p(2.0, 3.0, -5.0),
        "the flipped side is z = -5",
    );
    assert_center_distance(&controller, 101, 100, -5.0, "flipped at -5");

    // A settled solve keeps the flipped side.
    let settled = distance(&mut controller, 5.0).expect("settled flipped distance");
    assert!(
        settled.objects.is_empty(),
        "a settled flipped distance is a no-op"
    );
    approx(
        sphere_face(&controller, 101).0.z,
        -5.0,
        "the steady solve keeps z = -5",
    );

    // The next flip returns to the original side.
    let back = mateflip(&mut controller).expect("MATEFLIP back");
    assert!(applied_message(&back).contains("flipped=false"));
    assert!(!controller.session.assembly_mates[0].flipped);
    approx(
        sphere_face(&controller, 101).0.z,
        5.0,
        "the second flip returns to z = 5",
    );

    // A further flip moves to the far side; undo restores the pre-flip
    // geometry while the session mate keeps its toggled flag.
    mateflip(&mut controller).expect("third MATEFLIP");
    approx(sphere_face(&controller, 101).0.z, -5.0, "third flip");
    let depth_before_undo = undo_depth(&controller);
    execute(&mut controller, CommandId::Undo, CommandPayload::None).expect("UNDO");
    assert_eq!(undo_depth(&controller), depth_before_undo - 1);
    approx(
        sphere_face(&controller, 101).0.z,
        5.0,
        "undo restores the pre-flip side",
    );
    assert!(
        controller.session.assembly_mates[0].flipped,
        "the session mate metadata is not part of the undo record"
    );
    assert_same_placement(
        &plane_before,
        &body_placement(&controller, 100),
        "the plane is unchanged through the flips",
    );
}

#[test]
fn a_sphere_plane_distance_moves_the_second_plane_and_flips() {
    let mut controller = controller_with(database());
    let sphere_before = body_placement(&controller, 101);
    let plane_before = body_placement(&controller, 100);
    let depth_before = undo_depth(&controller);
    let (center_before, _) = sphere_face(&controller, 101);
    approx_point(center_before, p(2.0, 3.0, 8.0), "initial centre");

    select(&mut controller, &[(101, Some(FACE)), (100, Some(FACE))]);
    let outcome = distance(&mut controller, 5.0).expect("MATE DISTANCE 5");
    assert!(has_diagnostic(&outcome, "assembly.mate.applied"));
    let row = &controller.session.assembly_mates[0];
    assert_eq!(row.kind, MateKind::Distance);
    assert_eq!(row.value, Some(5.0));
    assert_eq!(row.components, vec![EntityId(101), EntityId(100)]);

    // The plane moves along its normal from z = 0 to z = 3 so the centre at
    // z = 8 is 5 away; the sphere stays put.
    let (anchor_after, normal_after) = plane_face(&controller, 100, 0);
    approx_point(anchor_after, p(0.0, 0.0, 3.0), "the plane anchor at z = 3");
    approx_point(normal_after, p(0.0, 0.0, 1.0), "the plane normal");
    assert_center_distance(&controller, 101, 100, 5.0, "centre-to-plane = 5");
    assert_same_placement(
        &sphere_before,
        &body_placement(&controller, 101),
        "the first (sphere) component stays put",
    );
    let plane_after = body_placement(&controller, 100);
    assert_same_matrix(
        &plane_before.0,
        &plane_after.0,
        "a point distance only translates the plane",
    );
    approx_point(
        sub(plane_after.1, plane_before.1),
        p(0.0, 0.0, 3.0),
        "the plane placement moves by (0, 0, 3)",
    );
    assert_eq!(undo_depth(&controller), depth_before + 1, "one undo step");

    let settled = distance(&mut controller, 5.0).expect("settled distance");
    assert!(settled.objects.is_empty(), "settled plane/centre distance");

    // Flip: the plane moves to z = 13 so the centre is at signed -5.
    let outcome = mateflip(&mut controller).expect("MATEFLIP");
    assert!(has_diagnostic(&outcome, "mateflip.applied"));
    assert!(controller.session.assembly_mates[0].flipped);
    let (flipped_anchor, _) = plane_face(&controller, 100, 0);
    approx_point(
        flipped_anchor,
        p(0.0, 0.0, 13.0),
        "the flipped plane anchor at z = 13",
    );
    assert_center_distance(&controller, 101, 100, -5.0, "flipped at -5");
    approx_point(
        sphere_face(&controller, 101).0,
        center_before,
        "the sphere is unchanged through the flips",
    );
    let settled = distance(&mut controller, 5.0).expect("settled flipped distance");
    assert!(settled.objects.is_empty());
    approx(
        plane_face(&controller, 100, 0).0.z,
        13.0,
        "the steady solve keeps z = 13",
    );

    // The next flip returns the plane to z = 3.
    mateflip(&mut controller).expect("MATEFLIP back");
    assert!(!controller.session.assembly_mates[0].flipped);
    approx(
        plane_face(&controller, 100, 0).0.z,
        3.0,
        "the second flip returns the plane to z = 3",
    );
    assert_center_distance(&controller, 101, 100, 5.0, "back at +5");
}

#[test]
fn a_plane_sphere_distance_on_the_negative_side_keeps_that_side_and_flips() {
    let mut controller = controller_with(database());
    let sphere_before = body_placement(&controller, 102);
    let plane_before = body_placement(&controller, 100);
    let (center, _) = sphere_face(&controller, 102);
    approx_point(center, p(0.0, 0.0, -4.0), "initial negative-side centre");
    let (anchor, normal) = plane_face(&controller, 100, 0);
    approx(
        signed_center_distance(center, anchor, normal),
        -4.0,
        "initial signed distance",
    );

    select(&mut controller, &[(100, Some(FACE)), (102, Some(FACE))]);
    distance(&mut controller, 5.0).expect("MATE DISTANCE 5");
    approx_point(
        sphere_face(&controller, 102).0,
        p(0.0, 0.0, -5.0),
        "the negative side is kept at z = -5",
    );
    assert_center_distance(&controller, 102, 100, -5.0, "negative side -5");
    assert_same_placement(
        &plane_before,
        &body_placement(&controller, 100),
        "the plane stays put",
    );
    let sphere_after = body_placement(&controller, 102);
    assert_same_matrix(
        &sphere_before.0,
        &sphere_after.0,
        "only the sphere translates",
    );
    approx_point(
        sub(sphere_after.1, sphere_before.1),
        p(0.0, 0.0, -1.0),
        "the sphere placement moves by (0, 0, -1)",
    );

    mateflip(&mut controller).expect("MATEFLIP");
    assert!(controller.session.assembly_mates[0].flipped);
    approx_point(
        sphere_face(&controller, 102).0,
        p(0.0, 0.0, 5.0),
        "the flipped side is z = +5",
    );
    assert_center_distance(&controller, 102, 100, 5.0, "flipped to +5");

    mateflip(&mut controller).expect("MATEFLIP back");
    assert!(!controller.session.assembly_mates[0].flipped);
    approx(
        sphere_face(&controller, 102).0.z,
        -5.0,
        "the second flip returns to the negative side",
    );
}

#[test]
fn a_zero_plane_sphere_distance_puts_the_centre_on_the_plane_and_refuses_mateflip() {
    for sphere in [101u128, 102] {
        let mut controller = controller_with(database());
        let plane_before = body_placement(&controller, 100);
        select(&mut controller, &[(100, Some(FACE)), (sphere, Some(FACE))]);
        let outcome = distance(&mut controller, 0.0).expect("MATE DISTANCE 0");
        assert!(has_diagnostic(&outcome, "assembly.mate.applied"));
        assert_eq!(controller.session.assembly_mates.len(), 1);
        assert_eq!(controller.session.assembly_mates[0].value, Some(0.0));
        approx_point(
            sphere_face(&controller, sphere).0,
            p(
                if sphere == 102 { 0.0 } else { 2.0 },
                if sphere == 102 { 0.0 } else { 3.0 },
                0.0,
            ),
            "the centre lands on the plane",
        );
        assert_center_distance(&controller, sphere, 100, 0.0, "zero distance");
        assert_same_placement(
            &plane_before,
            &body_placement(&controller, 100),
            "the plane stays put",
        );
        let depth_before = undo_depth(&controller);
        let sphere_after = body_placement(&controller, sphere);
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
            &sphere_after,
            &body_placement(&controller, sphere),
            "the sphere is unchanged by the refused flip",
        );
        let settled = distance(&mut controller, 0.0).expect("settled zero distance");
        assert!(
            settled.objects.is_empty(),
            "the centre already on the plane is a no-op"
        );
    }
}

#[test]
fn distance_refuses_axis_center_edge_center_and_center_center_without_writing() {
    let mut controller = controller_with(database());
    let bodies = [100u128, 101, 102, 103, 104];
    let placements = |controller: &HostController| -> Vec<BodyPlacement> {
        bodies
            .iter()
            .map(|id| body_placement(controller, *id))
            .collect()
    };
    let before = placements(&controller);
    let depth_before = undo_depth(&controller);
    #[allow(clippy::type_complexity)]
    let cases: [(&[(u128, Option<&str>)], &str); 8] = [
        (&[(100, Some(FACE)), (103, Some(FACE))], "plane then axis"),
        (&[(103, Some(FACE)), (100, Some(FACE))], "axis then plane"),
        (&[(101, Some(FACE)), (103, Some(FACE))], "sphere then axis"),
        (&[(103, Some(FACE)), (101, Some(FACE))], "axis then sphere"),
        (
            &[(101, Some(FACE)), (104, Some(FACE))],
            "sphere then sphere",
        ),
        (
            &[(104, Some(FACE)), (101, Some(FACE))],
            "sphere then sphere reversed",
        ),
        (&[(101, Some(FACE)), (100, Some(EDGE))], "sphere then edge"),
        (&[(100, Some(EDGE)), (101, Some(FACE))], "edge then sphere"),
    ];
    for (refs, label) in cases {
        select(&mut controller, refs);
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
fn distance_keeps_the_value_and_element_rejections() {
    let mut controller = controller_with(database());
    let before_a = body_placement(&controller, 100);
    let before_b = body_placement(&controller, 101);
    let depth_before = undo_depth(&controller);
    select(&mut controller, &[(100, Some(FACE)), (101, Some(FACE))]);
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
        &[(100, Some(FACE)), (101, Some(FACE)), (102, Some(FACE))],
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
        &body_placement(&controller, 100),
        "body 100 untouched",
    );
    assert_same_placement(
        &before_b,
        &body_placement(&controller, 101),
        "body 101 untouched",
    );
}

#[test]
fn a_flipped_plane_sphere_distance_survives_reopen_on_the_saved_side() {
    let mut controller = controller_with(database());
    select(&mut controller, &[(100, Some(FACE)), (101, Some(FACE))]);
    distance(&mut controller, 5.0).expect("MATE DISTANCE 5");
    mateflip(&mut controller).expect("MATEFLIP");
    assert!(controller.session.assembly_mates[0].flipped);
    let (saved_center, _) = sphere_face(&controller, 101);
    approx_point(
        saved_center,
        p(2.0, 3.0, -5.0),
        "flipped onto the negative side",
    );
    let (saved_anchor, saved_normal) = plane_face(&controller, 100, 0);
    approx_point(saved_anchor, p(0.0, 0.0, 0.0), "the saved plane anchor");
    approx_point(saved_normal, p(0.0, 0.0, 1.0), "the saved plane normal");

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
        serde_json::json!(["brep:face:0/0", "brep:face:0/0"])
    );
    assert_eq!(rows[0]["components"], serde_json::json!([100, 101]));

    let mut reopened = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    reopened
        .install_snapshot(
            &snapshot,
            PersistenceState::untitled(),
            Some("distance point".into()),
        )
        .expect("install");
    assert_eq!(reopened.session.assembly_mates.len(), 1);
    assert_eq!(reopened.session.assembly_mates[0].kind, MateKind::Distance);
    assert_eq!(reopened.session.assembly_mates[0].value, Some(5.0));
    assert!(reopened.session.assembly_mates[0].flipped);
    let (reopened_center, _) = sphere_face(&reopened, 101);
    approx_point(
        reopened_center,
        saved_center,
        "reopen solves on the saved flipped side",
    );
    let (reopened_anchor, reopened_normal) = plane_face(&reopened, 100, 0);
    approx_point(reopened_anchor, saved_anchor, "reopen keeps the anchor");
    approx_point(reopened_normal, saved_normal, "reopen keeps the normal");
    assert_center_distance(&reopened, 101, 100, -5.0, "reopened at -5");

    // The reopened row resolves to a face and a sphere centre again and
    // re-solves as a no-op on the saved side.
    select(&mut reopened, &[(100, Some(FACE)), (101, Some(FACE))]);
    let depth = undo_depth(&reopened);
    let again = distance(&mut reopened, 5.0).expect("settled reopened distance");
    assert!(
        again.objects.is_empty(),
        "the reopened pair is already settled"
    );
    assert_eq!(undo_depth(&reopened), depth);
    assert_eq!(reopened.session.assembly_mates.len(), 1);
    approx(
        sphere_face(&reopened, 101).0.z,
        -5.0,
        "the settled solve keeps the flipped side",
    );
}
