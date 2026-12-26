//! Distance mates between a planar B-rep face and a parallel cylindrical or
//! conical face axis: the axis anchor's signed distance to the plane along the
//! plane normal is the value on the side the axis is currently on, and only
//! the second reference's component translates along the plane normal (no
//! rotation). An axis not parallel to the plane has no single axis-to-plane
//! distance and is refused under `assembly.mate.distance_reference`.
//! `MATEFLIP` moves the pair to the opposite side once and keeps the row's
//! toggled flag; the steady-state solver keeps the stored side on reopen and
//! on later solves. A zero distance puts the axis on the plane and refuses
//! `MATEFLIP` without writing. Planar-face/sphere-centre and sphere-centre/
//! sphere-centre distances are covered in `assembly_distance_point.rs` and
//! `assembly_distance_center.rs`.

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
type DistanceRefsCase<'a> = ([(u128, Option<&'a str>); 2], &'a str);

/// Face 0 is the planar face, cylinder axis, cone axis or sphere centre used
/// by the tests.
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
    body(id, faces, vec![o, add(o, u), add(o, n)])
}

fn radial_frame(origin: [f64; 3], axis: [f64; 3]) -> (Point3, Point3, Point3) {
    let o = p(origin[0], origin[1], origin[2]);
    let ax = unit(p(axis[0], axis[1], axis[2]));
    let helper = if ax.x.abs() < 0.9 {
        p(1.0, 0.0, 0.0)
    } else {
        p(0.0, 1.0, 0.0)
    };
    (o, ax, unit(cross(ax, helper)))
}

fn cylinder_body(id: u128, origin: [f64; 3], axis: [f64; 3]) -> DbEntity {
    let (o, ax, u) = radial_frame(origin, axis);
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

fn cone_body(id: u128, origin: [f64; 3], axis: [f64; 3]) -> DbEntity {
    let (o, ax, u) = radial_frame(origin, axis);
    let faces = vec![
        BrepFace {
            id: 0,
            surface: BrepSurface::Cone {
                origin: o,
                axis: ax,
                ref_dir: u,
                radius: 3.0,
                sin_half_angle: 0.6,
                cos_half_angle: 0.8,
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

/// Fixture bodies:
/// - 100: plane `z = 0` with normal `+Z` (face 0)
/// - 101: cylinder axis `+X` through `(0, 0, 8)` (positive side)
/// - 102: cylinder axis `+X` through `(0, 0, -4)` (negative side)
/// - 103: cone axis `+Y` through `(0, 0, 6)` (radius None)
/// - 104: cylinder axis `+Z` through `(0, 0, 3)` (not parallel)
/// - 105: sphere centred at `(4, 0, 8)` with radius 2
/// - 106: sphere centred at `(-2, 3, 1)` with radius 1.5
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
        cylinder_body(101, [0.0, 0.0, 8.0], [1.0, 0.0, 0.0]),
        cylinder_body(102, [0.0, 0.0, -4.0], [1.0, 0.0, 0.0]),
        cone_body(103, [0.0, 0.0, 6.0], [0.0, 1.0, 0.0]),
        cylinder_body(104, [0.0, 0.0, 3.0], [0.0, 0.0, 1.0]),
        sphere_body(105, [4.0, 0.0, 8.0], 2.0),
        sphere_body(106, [-2.0, 3.0, 1.0], 1.5),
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

/// The world anchor and unit direction of face 0's cylinder or cone axis.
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

/// The signed distance from the axis anchor to the plane along the normal.
fn signed_axis_plane_distance(axis_anchor: Point3, plane: (Point3, Point3)) -> f64 {
    dot(sub(axis_anchor, plane.0), plane.1)
}

fn assert_axis_plane_distance(controller: &HostController, axis: u128, wanted: f64, label: &str) {
    let plane = plane_face(controller, 100, 0);
    let anchor = body_axis(controller, axis).0;
    approx(signed_axis_plane_distance(anchor, plane), wanted, label);
}

#[test]
fn a_plane_axis_distance_moves_the_second_axis_and_flips_and_undos() {
    let mut controller = controller_with(database());
    let plane_before = body_placement(&controller, 100);
    let axis_before = body_placement(&controller, 101);
    let depth = undo_depth(&controller);
    let (axis_anchor, axis_dir) = body_axis(&controller, 101);
    approx_point(axis_anchor, p(0.0, 0.0, 8.0), "anchor");
    approx_point(axis_dir, p(1.0, 0.0, 0.0), "dir");
    approx(
        signed_axis_plane_distance(axis_anchor, plane_face(&controller, 100, 0)),
        8.0,
        "d",
    );

    select(&mut controller, &[(100, Some(FACE)), (101, Some(FACE))]);
    let outcome = distance(&mut controller, 5.0).expect("MATE DISTANCE 5");
    assert!(has_diagnostic(&outcome, "assembly.mate.applied"));
    let row = &controller.session.assembly_mates[0];
    assert_eq!(row.kind, MateKind::Distance);
    assert_eq!(row.value, Some(5.0));
    assert!(!row.flipped);
    assert_eq!(row.components, vec![EntityId(100), EntityId(101)]);
    assert_eq!(
        row.sub_elements,
        vec![Some(FACE.to_string()), Some(FACE.to_string())]
    );

    let (axis_anchor, axis_dir_after) = body_axis(&controller, 101);
    approx_point(axis_anchor, p(0.0, 0.0, 5.0), "z=5");
    approx_point(axis_dir_after, axis_dir, "dir");
    approx(
        dot(axis_dir_after, plane_face(&controller, 100, 0).1).abs(),
        0.0,
        "parallel",
    );
    assert_axis_plane_distance(&controller, 101, 5.0, "d=5");
    assert_same_placement(&plane_before, &body_placement(&controller, 100), "plane");
    assert_translated_only(
        &axis_before,
        &body_placement(&controller, 101),
        p(0.0, 0.0, -3.0),
        "axis",
    );
    assert_eq!(undo_depth(&controller), depth + 1, "undo");

    let settled = distance(&mut controller, 5.0).expect("settled");
    assert!(settled.objects.is_empty(), "no-op");
    assert_eq!(undo_depth(&controller), depth + 1, "undo");

    let outcome = mateflip(&mut controller).expect("MATEFLIP");
    assert!(has_diagnostic(&outcome, "mateflip.applied"));
    assert!(controller.session.assembly_mates[0].flipped);
    approx_point(body_axis(&controller, 101).0, p(0.0, 0.0, -5.0), "z=-5");
    approx_point(body_axis(&controller, 101).1, axis_dir, "dir");
    assert_axis_plane_distance(&controller, 101, -5.0, "d=-5");

    let settled = distance(&mut controller, 5.0).expect("settled");
    assert!(settled.objects.is_empty(), "no-op");
    approx(body_axis(&controller, 101).0.z, -5.0, "z=-5");

    let back = mateflip(&mut controller).expect("MATEFLIP back");
    assert!(has_diagnostic(&back, "mateflip.applied"));
    assert!(!controller.session.assembly_mates[0].flipped);
    approx(body_axis(&controller, 101).0.z, 5.0, "z=5");

    mateflip(&mut controller).expect("third MATEFLIP");
    approx(body_axis(&controller, 101).0.z, -5.0, "z=-5");
    let depth_before_undo = undo_depth(&controller);
    execute(&mut controller, CommandId::Undo, CommandPayload::None).expect("UNDO");
    assert_eq!(undo_depth(&controller), depth_before_undo - 1);
    approx(body_axis(&controller, 101).0.z, 5.0, "z=5");
    assert!(controller.session.assembly_mates[0].flipped, "flag");
    assert_same_placement(&plane_before, &body_placement(&controller, 100), "plane");
}

#[test]
fn an_axis_plane_distance_moves_the_second_plane_and_flips() {
    let mut controller = controller_with(database());
    let axis_before = body_placement(&controller, 101);
    let plane_before = body_placement(&controller, 100);
    let depth = undo_depth(&controller);

    select(&mut controller, &[(101, Some(FACE)), (100, Some(FACE))]);
    let outcome = distance(&mut controller, 5.0).expect("MATE DISTANCE 5");
    assert!(has_diagnostic(&outcome, "assembly.mate.applied"));
    let row = &controller.session.assembly_mates[0];
    assert_eq!(row.kind, MateKind::Distance);
    assert_eq!(row.value, Some(5.0));
    assert_eq!(row.components, vec![EntityId(101), EntityId(100)]);

    approx_point(plane_face(&controller, 100, 0).0, p(0.0, 0.0, 3.0), "z=3");
    approx_point(
        plane_face(&controller, 100, 0).1,
        p(0.0, 0.0, 1.0),
        "normal",
    );
    assert_axis_plane_distance(&controller, 101, 5.0, "d=5");
    assert_same_placement(&axis_before, &body_placement(&controller, 101), "axis");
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
    assert_axis_plane_distance(&controller, 101, -5.0, "d=-5");
    assert_same_placement(&axis_before, &body_placement(&controller, 101), "axis");
    let settled = distance(&mut controller, 5.0).expect("settled");
    assert!(settled.objects.is_empty(), "no-op");
    approx(plane_face(&controller, 100, 0).0.z, 13.0, "z=13");

    mateflip(&mut controller).expect("MATEFLIP back");
    assert!(!controller.session.assembly_mates[0].flipped);
    approx(plane_face(&controller, 100, 0).0.z, 3.0, "z=3");
    assert_axis_plane_distance(&controller, 101, 5.0, "d=5");
}

#[test]
fn a_plane_axis_distance_on_the_negative_side_keeps_that_side_and_flips() {
    let mut controller = controller_with(database());
    let plane_before = body_placement(&controller, 100);
    let axis_before = body_placement(&controller, 102);
    assert_axis_plane_distance(&controller, 102, -4.0, "d=-4");

    select(&mut controller, &[(100, Some(FACE)), (102, Some(FACE))]);
    distance(&mut controller, 5.0).expect("MATE DISTANCE 5");
    approx_point(body_axis(&controller, 102).0, p(0.0, 0.0, -5.0), "z=-5");
    assert_axis_plane_distance(&controller, 102, -5.0, "d=-5");
    assert_same_placement(&plane_before, &body_placement(&controller, 100), "plane");
    assert_translated_only(
        &axis_before,
        &body_placement(&controller, 102),
        p(0.0, 0.0, -1.0),
        "axis",
    );

    mateflip(&mut controller).expect("MATEFLIP");
    assert!(controller.session.assembly_mates[0].flipped);
    approx_point(body_axis(&controller, 102).0, p(0.0, 0.0, 5.0), "z=5");
    assert_axis_plane_distance(&controller, 102, 5.0, "d=5");

    mateflip(&mut controller).expect("MATEFLIP back");
    assert!(!controller.session.assembly_mates[0].flipped);
    approx(body_axis(&controller, 102).0.z, -5.0, "z=-5");
}

#[test]
fn a_cone_axis_distance_works_in_both_orders_and_flips() {
    #[allow(clippy::type_complexity)]
    let cases: [(&[(u128, Option<&str>)], u128, u128, [f64; 3]); 2] = [
        (
            &[(100, Some(FACE)), (103, Some(FACE))],
            100,
            103,
            [0.0, 0.0, -1.0],
        ),
        (
            &[(103, Some(FACE)), (100, Some(FACE))],
            103,
            100,
            [0.0, 0.0, 1.0],
        ),
    ];
    for (refs, fixed_id, moved_id, moved_offset) in cases {
        let mut controller = controller_with(database());
        let fixed_before = body_placement(&controller, fixed_id);
        let moved_before = body_placement(&controller, moved_id);
        let (_, cone_dir) = body_axis(&controller, 103);
        let depth = undo_depth(&controller);
        select(&mut controller, refs);
        let outcome = distance(&mut controller, 5.0).expect("MATE DISTANCE 5");
        assert!(has_diagnostic(&outcome, "assembly.mate.applied"));
        let row = &controller.session.assembly_mates[0];
        assert_eq!(row.kind, MateKind::Distance);
        assert_eq!(row.value, Some(5.0));
        assert_eq!(
            row.components,
            vec![EntityId(refs[0].0), EntityId(refs[1].0)]
        );

        assert_axis_plane_distance(&controller, 103, 5.0, "d=5");
        approx_point(body_axis(&controller, 103).1, cone_dir, "dir");
        approx(
            dot(
                body_axis(&controller, 103).1,
                plane_face(&controller, 100, 0).1,
            )
            .abs(),
            0.0,
            "parallel",
        );
        assert_same_placement(
            &fixed_before,
            &body_placement(&controller, fixed_id),
            "fixed",
        );
        assert_translated_only(
            &moved_before,
            &body_placement(&controller, moved_id),
            p(moved_offset[0], moved_offset[1], moved_offset[2]),
            "moved",
        );
        assert_eq!(undo_depth(&controller), depth + 1, "undo");

        mateflip(&mut controller).expect("MATEFLIP");
        assert!(controller.session.assembly_mates[0].flipped);
        assert_axis_plane_distance(&controller, 103, -5.0, "d=-5");
        approx_point(body_axis(&controller, 103).1, cone_dir, "dir");
        assert_same_placement(
            &fixed_before,
            &body_placement(&controller, fixed_id),
            "fixed",
        );

        mateflip(&mut controller).expect("MATEFLIP back");
        assert_axis_plane_distance(&controller, 103, 5.0, "d=5");
    }
}

#[test]
fn a_zero_plane_axis_distance_puts_the_axis_on_the_plane_and_refuses_mateflip() {
    for (refs, plane_z, axis_z) in [
        ([(100u128, Some(FACE)), (101, Some(FACE))], 0.0, 0.0),
        ([(101, Some(FACE)), (100, Some(FACE))], 8.0, 8.0),
    ] {
        let mut controller = controller_with(database());
        select(&mut controller, &refs);
        let outcome = distance(&mut controller, 0.0).expect("MATE DISTANCE 0");
        assert!(has_diagnostic(&outcome, "assembly.mate.applied"));
        assert_eq!(controller.session.assembly_mates[0].value, Some(0.0));
        approx(plane_face(&controller, 100, 0).0.z, plane_z, "plane");
        approx(body_axis(&controller, 101).0.z, axis_z, "axis");
        assert_axis_plane_distance(&controller, 101, 0.0, "d=0");
        let depth = undo_depth(&controller);
        let plane_before = body_placement(&controller, 100);
        let axis_before = body_placement(&controller, 101);
        let error = mateflip(&mut controller).expect_err("no other side");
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
        assert_eq!(undo_depth(&controller), depth, "zero writes");
        assert_same_placement(&plane_before, &body_placement(&controller, 100), "plane");
        assert_same_placement(&axis_before, &body_placement(&controller, 101), "axis");
        let settled = distance(&mut controller, 0.0).expect("settled");
        assert!(settled.objects.is_empty(), "no-op");
    }
}

#[test]
fn distance_refuses_a_non_parallel_axis_and_axis_center_without_writing() {
    let mut controller = controller_with(database());
    let bodies = [100u128, 101, 104, 105];
    let placements = |controller: &HostController| -> Vec<BodyPlacement> {
        bodies
            .iter()
            .map(|id| body_placement(controller, *id))
            .collect()
    };
    let before = placements(&controller);
    let depth = undo_depth(&controller);
    let cases: [DistanceRefsCase<'_>; 4] = [
        ([(100, Some(FACE)), (104, Some(FACE))], "plane+axis"),
        ([(104, Some(FACE)), (100, Some(FACE))], "axis+plane"),
        ([(101, Some(FACE)), (105, Some(FACE))], "axis+centre"),
        ([(105, Some(FACE)), (101, Some(FACE))], "centre+axis"),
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
        assert!(controller.session.assembly_mates.is_empty(), "{label}");
        assert_eq!(undo_depth(&controller), depth, "{label}");
        let after = placements(&controller);
        for (index, id) in bodies.iter().enumerate() {
            assert_same_placement(
                &before[index],
                &after[index],
                &format!("{label}: body {id}"),
            );
        }
    }

    // A planar face with a spherical centre still moves that sphere: the
    // centre at z = 8 becomes z = 5 (a pure translation of (0, 0, -3)).
    let mut controller = controller_with(database());
    let plane_before = body_placement(&controller, 100);
    let sphere_before = body_placement(&controller, 105);
    select(&mut controller, &[(100, Some(FACE)), (105, Some(FACE))]);
    let outcome = distance(&mut controller, 5.0).expect("plane/sphere");
    assert!(has_diagnostic(&outcome, "assembly.mate.applied"));
    assert_eq!(
        controller.session.assembly_mates[0].kind,
        MateKind::Distance
    );
    assert_same_placement(&plane_before, &body_placement(&controller, 100), "plane");
    assert_translated_only(
        &sphere_before,
        &body_placement(&controller, 105),
        p(0.0, 0.0, -3.0),
        "sphere",
    );

    // Two spherical centres still translate the second centre along the
    // current centre line (105 at (4, 0, 8), 106 at (-2, 3, 1)).
    let mut controller = controller_with(database());
    let first_before = body_placement(&controller, 105);
    let second_before = body_placement(&controller, 106);
    select(&mut controller, &[(105, Some(FACE)), (106, Some(FACE))]);
    let outcome = distance(&mut controller, 5.0).expect("centre/centre");
    assert!(has_diagnostic(&outcome, "assembly.mate.applied"));
    assert_eq!(
        controller.session.assembly_mates[0].kind,
        MateKind::Distance
    );
    assert_same_placement(&first_before, &body_placement(&controller, 105), "first");
    let separation = p(-6.0, 3.0, -7.0);
    let shift = 5.0 - length(separation);
    let delta = scale(unit(separation), shift);
    let second_after = body_placement(&controller, 106);
    assert_translated_only(&second_before, &second_after, delta, "second");
    let moved_center = add(p(-2.0, 3.0, 1.0), delta);
    approx(length(sub(moved_center, p(4.0, 0.0, 8.0))), 5.0, "centres");
}

#[test]
fn a_face_axis_distance_keeps_the_value_and_element_rejections() {
    let mut controller = controller_with(database());
    let plane_before = body_placement(&controller, 100);
    let axis_before = body_placement(&controller, 101);
    let depth = undo_depth(&controller);
    select(&mut controller, &[(100, Some(FACE)), (101, Some(FACE))]);
    for (value, label) in [
        (None, "missing"),
        (Some(-5.0), "negative"),
        (Some(f64::NAN), "NaN"),
        (Some(f64::INFINITY), "infinite"),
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
        assert_eq!(undo_depth(&controller), depth, "{label}");
    }
    select(
        &mut controller,
        &[(100, Some(FACE)), (101, Some(FACE)), (103, Some(FACE))],
    );
    let error = distance(&mut controller, 5.0).expect_err("three");
    assert!(
        matches!(
            error,
            CadError::InvalidInput(ref message)
                if message.contains("assembly.mate.needs_two_components")
        ),
        "{error}"
    );
    assert!(controller.session.assembly_mates.is_empty());
    assert_eq!(undo_depth(&controller), depth);
    assert_same_placement(&plane_before, &body_placement(&controller, 100), "plane");
    assert_same_placement(&axis_before, &body_placement(&controller, 101), "axis");
}

#[test]
fn a_flipped_plane_axis_distance_survives_reopen_on_the_saved_side() {
    let mut controller = controller_with(database());
    select(&mut controller, &[(100, Some(FACE)), (101, Some(FACE))]);
    distance(&mut controller, 5.0).expect("MATE DISTANCE 5");
    mateflip(&mut controller).expect("MATEFLIP");
    assert!(controller.session.assembly_mates[0].flipped);
    let (saved_axis_anchor, saved_axis_dir) = body_axis(&controller, 101);
    approx_point(saved_axis_anchor, p(0.0, 0.0, -5.0), "z=-5");
    approx_point(saved_axis_dir, p(1.0, 0.0, 0.0), "dir");
    let (saved_plane_anchor, saved_plane_normal) = plane_face(&controller, 100, 0);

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
            Some("distance face axis".into()),
        )
        .expect("install");
    assert_eq!(reopened.session.assembly_mates.len(), 1);
    assert_eq!(reopened.session.assembly_mates[0].kind, MateKind::Distance);
    assert_eq!(reopened.session.assembly_mates[0].value, Some(5.0));
    assert!(reopened.session.assembly_mates[0].flipped);
    let (reopened_anchor, reopened_dir) = body_axis(&reopened, 101);
    approx_point(reopened_anchor, saved_axis_anchor, "anchor");
    approx_point(reopened_dir, saved_axis_dir, "dir");
    let (reopened_plane_anchor, reopened_plane_normal) = plane_face(&reopened, 100, 0);
    approx_point(reopened_plane_anchor, saved_plane_anchor, "plane");
    approx_point(reopened_plane_normal, saved_plane_normal, "normal");
    assert_axis_plane_distance(&reopened, 101, -5.0, "d=-5");

    select(&mut reopened, &[(100, Some(FACE)), (101, Some(FACE))]);
    let depth = undo_depth(&reopened);
    let again = distance(&mut reopened, 5.0).expect("settled");
    assert!(again.objects.is_empty(), "no-op");
    assert_eq!(undo_depth(&reopened), depth);
    assert_eq!(reopened.session.assembly_mates.len(), 1);
    approx(body_axis(&reopened, 101).0.z, -5.0, "z=-5");
}
