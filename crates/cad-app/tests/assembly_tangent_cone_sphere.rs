//! Tangent mates between a conical B-rep face and a spherical B-rep face:
//! `f = rho_c cos(theta) - u_c sin(theta)` (positive outside) equals
//! `side * r_s` (`+1` outside, `-1` inside; the current `f` sign picks the
//! family and `MATEFLIP` switches once). `MATE TANGENT` translates the second
//! component by the gradient `g = cos(theta) e - sin(theta) d`; the tangency
//! point `T = C - side r_s g` must stay on the positive nappe. Cone/cone and
//! cone/edge stay refused.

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

/// The deterministic perpendicular used when the sphere centre lies on the cone
/// axis: `cross(axis, X)` unless the axis is nearly parallel to X, then
/// `cross(axis, Y)` (`+Y` for a `+Z` axis).
fn perpendicular_to(reference: Point3) -> Point3 {
    let helper = if reference.x.abs() < 0.9 {
        p(1.0, 0.0, 0.0)
    } else {
        p(0.0, 1.0, 0.0)
    };
    unit(cross(reference, helper))
}

/// The cone face's world apex, unit axis direction and half-angle sine/cosine.
fn cone_face(controller: &HostController, id: u128) -> (Point3, Point3, f64, f64) {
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
        .expect("cone face");
    let BrepSurface::Cone {
        origin,
        axis,
        radius,
        sin_half_angle,
        cos_half_angle,
        ..
    } = &face.surface
    else {
        panic!("face 0 is not a cone");
    };
    let placement = brep.placement.unwrap_or_else(BrepPlacement::identity);
    let offset = *radius * *cos_half_angle / *sin_half_angle;
    let local_apex = sub(*origin, scale(*axis, offset));
    let apex = placement.apply(local_apex);
    (
        apex,
        unit(placement.apply_direction(*axis)),
        *sin_half_angle,
        *cos_half_angle,
    )
}

/// The sphere face's world centre and radius.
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

/// The current sphere/conical-surface geometry, recomputed from the world
/// placements: the signed lateral distance `f`, the centre's axial and radial
/// coordinates relative to the apex, and the unit radial direction `e` and
/// tangent gradient `g = cos(theta) e - sin(theta) d`.
struct ConeSphereGeometry {
    f: f64,
    u: f64,
    rho: f64,
    g: Point3,
}

fn cone_sphere_geometry(
    sphere_center: Point3,
    apex: Point3,
    axis: Point3,
    sin: f64,
    cos: f64,
) -> ConeSphereGeometry {
    let separation = sub(sphere_center, apex);
    let u = dot(separation, axis);
    let radial = sub(separation, scale(axis, u));
    let rho = length(radial);
    let e = if rho > 1e-12 {
        scale(radial, 1.0 / rho)
    } else {
        perpendicular_to(axis)
    };
    let f = rho * cos - u * sin;
    let g = sub(scale(e, cos), scale(axis, sin));
    ConeSphereGeometry { f, u, rho, g }
}

/// One solid body whose face 0 is a cone along `axis` (30-degree half angle,
/// reference radius 4 at `origin`).
fn cone_body(id: u128, origin: [f64; 3], axis: [f64; 3]) -> DbEntity {
    let o = p(origin[0], origin[1], origin[2]);
    let ax = unit(p(axis[0], axis[1], axis[2]));
    let helper = if ax.x.abs() < 0.9 {
        p(1.0, 0.0, 0.0)
    } else {
        p(0.0, 1.0, 0.0)
    };
    let u = unit(cross(ax, helper));
    let faces = vec![BrepFace {
        id: 0,
        surface: BrepSurface::Cone {
            origin: o,
            axis: ax,
            ref_dir: u,
            radius: 4.0,
            sin_half_angle: 0.5,
            cos_half_angle: 3.0f64.sqrt() / 2.0,
        },
        reversed: false,
        loops: Vec::new(),
        tolerance: None,
        domain: None,
    }];
    let vertices = vec![o, add(o, scale(ax, 10.0)), add(o, scale(u, 5.0))];
    body(id, faces, vertices)
}

/// One solid body whose face 0 is a sphere centred at `center` with `radius`.
fn sphere_body(id: u128, center: [f64; 3], radius: f64) -> DbEntity {
    let c = p(center[0], center[1], center[2]);
    let faces = vec![BrepFace {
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
    }];
    let vertices = vec![c, p(c.x + radius, c.y, c.z), p(c.x, c.y + radius, c.z)];
    body(id, faces, vertices)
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

/// Sphere A at `center`/`radius`, cone B along `+Z` with reference radius 4 at
/// `(0, 0, 6)` (apex `(0, 0, 6 - 4 sqrt(3))`, 30-degree half angle), and a
/// second cone C at `(7, 8, 9)` used by the refusal cases.
fn database(center: [f64; 3], radius: f64) -> DrawingDatabase {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .expect("layer");
    builder
        .insert_entity(sphere_body(100, center, radius))
        .expect("sphere A");
    builder
        .insert_entity(cone_body(101, [0.0, 0.0, 6.0], [0.0, 0.0, 1.0]))
        .expect("cone B");
    builder
        .insert_entity(cone_body(102, [7.0, 8.0, 9.0], [0.0, 0.0, 1.0]))
        .expect("cone C");
    builder.finish().expect("database")
}

fn cone_apex_z() -> f64 {
    6.0 - 4.0 * 3.0f64.sqrt()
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

fn tangent(controller: &mut HostController) -> Result<CommandOutcome, CadError> {
    execute(
        controller,
        CommandId::Mate,
        CommandPayload::Mate(AssemblyMateSpec {
            kind: MateKind::Tangent,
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
            assert!(
                (before[row][column] - after[row][column]).abs() < 1e-9,
                "{label}: the rotation changed at [{row}][{column}]: {before:?} -> {after:?}"
            );
        }
    }
}

fn assert_same_placement(before: &BodyPlacement, after: &BodyPlacement, label: &str) {
    assert_same_matrix(&before.0, &after.0, label);
    assert!(
        (before.1.x - after.1.x).abs() < 1e-9
            && (before.1.y - after.1.y).abs() < 1e-9
            && (before.1.z - after.1.z).abs() < 1e-9,
        "{label}: the translation changed {:?} -> {:?}",
        before.1,
        after.1
    );
    assert!(
        (before.2 - after.2).abs() < 1e-9,
        "{label}: the scale changed {} -> {}",
        before.2,
        after.2
    );
}

/// The submitted position of the sphere/conical tangency point:
/// `u_T = dot(T - A, d)` with `T = C - side r_s g`, and the formula
/// `u_T = u_c + side r_s sin(theta)` recomputed from the same final geometry.
fn tangency_point_u(
    controller: &HostController,
    sphere_id: u128,
    cone_id: u128,
    side: f64,
) -> (f64, f64) {
    let (center, radius) = sphere_face(controller, sphere_id);
    let (apex, axis, sin, cos) = cone_face(controller, cone_id);
    let geometry = cone_sphere_geometry(center, apex, axis, sin, cos);
    let tangent_point = sub(center, scale(geometry.g, side * radius));
    let u_t = dot(sub(tangent_point, apex), axis);
    (u_t, geometry.u + side * radius * sin)
}

#[test]
fn sphere_then_cone_moves_the_cone_onto_the_outside_family() {
    let mut controller = controller_with(database([10.0, 0.0, 2.0], 2.0));
    let sphere_before = body_placement(&controller, 100);
    let cone_before = body_placement(&controller, 101);
    let (center_before, radius_before) = sphere_face(&controller, 100);
    let (apex_before, axis_before, sin_half, cos_half) = cone_face(&controller, 101);
    assert!((radius_before - 2.0).abs() < 1e-9);
    assert!((sin_half - 0.5).abs() < 1e-9);
    assert!((cos_half - 3.0f64.sqrt() / 2.0).abs() < 1e-9);
    assert!((axis_before.z - 1.0).abs() < 1e-9);
    assert!(
        (apex_before.z - cone_apex_z()).abs() < 1e-9,
        "the fixture apex is (0, 0, 6 - 4 sqrt(3)): {apex_before:?}"
    );
    let initial = cone_sphere_geometry(center_before, apex_before, axis_before, sin_half, cos_half);
    let expected_f = 3.0 * 3.0f64.sqrt() + 2.0;
    assert!((initial.f - expected_f).abs() < 1e-9, "{}", initial.f);
    assert!(initial.f > radius_before);
    let depth_before = undo_depth(&controller);
    select(&mut controller, &[(100, Some(FACE)), (101, Some(FACE))]);
    let outcome = tangent(&mut controller).expect("tangent mate");
    assert!(outcome
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code == "assembly.mate.applied"));
    assert_eq!(controller.session.assembly_mates.len(), 1);
    let mate = &controller.session.assembly_mates[0];
    assert_eq!(mate.kind, MateKind::Tangent);
    assert_eq!(mate.value, None);
    assert!(!mate.flipped);
    assert_eq!(
        mate.sub_elements,
        vec![Some(FACE.to_string()), Some(FACE.to_string())]
    );
    assert_eq!(undo_depth(&controller), depth_before + 1, "one undo step");
    // The sphere (the first reference) stays put; the cone only translates.
    assert_same_placement(
        &sphere_before,
        &body_placement(&controller, 100),
        "the first (sphere) component stays put",
    );
    let cone_after = body_placement(&controller, 101);
    assert_same_matrix(&cone_before.0, &cone_after.0, "the cone has no rotation");
    assert!((cone_before.2 - cone_after.2).abs() < 1e-9);
    let (apex_after, axis_after, sin_after, cos_after) = cone_face(&controller, 101);
    assert!(
        length(sub(axis_after, axis_before)) < 1e-9,
        "the cone axis is unchanged: {axis_after:?}"
    );
    // t = 2 - (3 sqrt(3) + 2) = -3 sqrt(3); g = (sqrt(3)/2, 0, -1/2), the cone
    // moves by -t g = (9/2, 0, -3 sqrt(3)/2).
    let expected_translation = p(4.5, 0.0, -1.5 * 3.0f64.sqrt());
    assert!(
        length(sub(cone_after.1, expected_translation)) < 1e-9,
        "the cone translates by (9/2, 0, -3 sqrt(3)/2): {:?}",
        cone_after.1
    );
    assert!(
        length(sub(apex_after, add(apex_before, expected_translation))) < 1e-9,
        "the apex follows the same translation: {apex_after:?}"
    );
    let final_geometry =
        cone_sphere_geometry(center_before, apex_after, axis_after, sin_after, cos_after);
    assert!(
        (final_geometry.f - radius_before).abs() < 1e-9,
        "f' = +r_s on the outside family: {}",
        final_geometry.f
    );
    let (u_t, formula) = tangency_point_u(&controller, 100, 101, 1.0);
    assert!((u_t - formula).abs() < 1e-9, "{u_t} vs {formula}");
    assert!((u_t - (final_geometry.u + radius_before * sin_after)).abs() < 1e-9);
    assert!(
        u_t >= 0.0,
        "the tangency point is on the positive nappe: {u_t}"
    );
    // Re-solving the settled pair writes nothing and does not duplicate the mate.
    let again = tangent(&mut controller).expect("repeat tangent");
    assert_eq!(controller.session.assembly_mates.len(), 1);
    assert!(
        again.objects.is_empty(),
        "a settled cone/sphere tangent writes nothing"
    );
    assert_eq!(undo_depth(&controller), depth_before + 1);
    // Undo restores the pre-mate cone placement; the session mate row stays.
    execute(&mut controller, CommandId::Undo, CommandPayload::None).expect("UNDO");
    assert_same_placement(
        &cone_before,
        &body_placement(&controller, 101),
        "undo restores the pre-mate cone placement",
    );
    assert_same_placement(
        &sphere_before,
        &body_placement(&controller, 100),
        "the sphere arrives untouched",
    );
    assert_eq!(controller.session.assembly_mates.len(), 1);
}

#[test]
fn cone_then_sphere_moves_the_sphere_by_the_gradient_shift() {
    let mut controller = controller_with(database([10.0, 0.0, 2.0], 2.0));
    let sphere_before = body_placement(&controller, 100);
    let cone_before = body_placement(&controller, 101);
    let (center_before, radius_before) = sphere_face(&controller, 100);
    let (apex_before, axis_before, sin_half, cos_half) = cone_face(&controller, 101);
    let initial = cone_sphere_geometry(center_before, apex_before, axis_before, sin_half, cos_half);
    let t = radius_before - initial.f;
    let expected_shift = scale(initial.g, t);
    let depth_before = undo_depth(&controller);
    select(&mut controller, &[(101, Some(FACE)), (100, Some(FACE))]);
    let outcome = tangent(&mut controller).expect("tangent mate");
    assert!(outcome
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code == "assembly.mate.applied"));
    assert_eq!(controller.session.assembly_mates.len(), 1);
    assert_eq!(undo_depth(&controller), depth_before + 1, "one undo step");
    // The cone (the first reference) stays put; the sphere only translates.
    assert_same_placement(
        &cone_before,
        &body_placement(&controller, 101),
        "the first (cone) component stays put",
    );
    let sphere_after = body_placement(&controller, 100);
    assert_same_matrix(
        &sphere_before.0,
        &sphere_after.0,
        "the sphere has no rotation",
    );
    assert!(
        length(sub(sphere_after.1, expected_shift)) < 1e-9,
        "the sphere translates by t*g = {:?}: {:?}",
        expected_shift,
        sphere_after.1
    );
    let (center_after, radius_after) = sphere_face(&controller, 100);
    assert!((radius_after - radius_before).abs() < 1e-9);
    assert!(
        length(sub(center_after, add(center_before, expected_shift))) < 1e-9,
        "the centre follows t*g: {center_after:?}"
    );
    let final_geometry =
        cone_sphere_geometry(center_after, apex_before, axis_before, sin_half, cos_half);
    assert!(
        (final_geometry.f - radius_before).abs() < 1e-9,
        "f' = +r_s: {}",
        final_geometry.f
    );
    let (u_t, formula) = tangency_point_u(&controller, 100, 101, 1.0);
    assert!((u_t - formula).abs() < 1e-9);
    assert!(u_t >= 0.0, "{u_t}");
    // Re-solving the settled pair writes nothing.
    let again = tangent(&mut controller).expect("repeat tangent");
    assert_eq!(controller.session.assembly_mates.len(), 1);
    assert!(
        again.objects.is_empty(),
        "settled cone/sphere writes nothing"
    );
    // Undo restores the sphere placement.
    execute(&mut controller, CommandId::Undo, CommandPayload::None).expect("UNDO");
    assert_same_placement(
        &sphere_before,
        &body_placement(&controller, 100),
        "undo restores the pre-mate sphere placement",
    );
    assert_eq!(controller.session.assembly_mates.len(), 1);
}

#[test]
fn an_inside_sphere_on_the_axis_is_solved_in_one_step_in_either_order() {
    for cone_moves in [false, true] {
        let apex_z = cone_apex_z();
        let mut controller = controller_with(database([0.0, 0.0, apex_z + 3.0], 2.0));
        let sphere_before = body_placement(&controller, 100);
        let cone_before = body_placement(&controller, 101);
        let (center_before, _radius_before) = sphere_face(&controller, 100);
        let (apex_before, axis_before, sin_half, cos_half) = cone_face(&controller, 101);
        let initial =
            cone_sphere_geometry(center_before, apex_before, axis_before, sin_half, cos_half);
        assert!(
            initial.rho < 1e-9,
            "the inside fixture centre starts on the axis: {}",
            initial.rho
        );
        // rho = 0, f = -u sin = -1.5 < 0 -> the inside family (-1).
        assert!((initial.f + 1.5).abs() < 1e-9, "{}", initial.f);
        let depth_before = undo_depth(&controller);
        let refs: [(u128, Option<&str>); 2] = if cone_moves {
            [(100, Some(FACE)), (101, Some(FACE))]
        } else {
            [(101, Some(FACE)), (100, Some(FACE))]
        };
        select(&mut controller, &refs);
        let outcome = tangent(&mut controller).expect("tangent mate");
        assert!(outcome
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == "assembly.mate.applied"));
        assert_eq!(controller.session.assembly_mates.len(), 1);
        assert_eq!(undo_depth(&controller), depth_before + 1, "one undo step");
        if cone_moves {
            assert_same_placement(
                &sphere_before,
                &body_placement(&controller, 100),
                "the sphere stays put when the cone moves",
            );
            let cone_after = body_placement(&controller, 101);
            assert_same_matrix(&cone_before.0, &cone_after.0, "the cone has no rotation");
            assert!(
                length(sub(cone_after.1, p(0.0, 0.0, -1.0))) < 1e-9,
                "the cone moves down one unit along the axis: {:?}",
                cone_after.1
            );
            let (apex_after, _, _, _) = cone_face(&controller, 101);
            assert!(
                (apex_after.x.abs() < 1e-9)
                    && (apex_after.y.abs() < 1e-9)
                    && (apex_after.z - (apex_z - 1.0)).abs() < 1e-9,
                "{apex_after:?}"
            );
        } else {
            assert_same_placement(
                &cone_before,
                &body_placement(&controller, 101),
                "the cone stays put when the sphere moves",
            );
            let sphere_after = body_placement(&controller, 100);
            assert_same_matrix(
                &sphere_before.0,
                &sphere_after.0,
                "the sphere has no rotation",
            );
            assert!(
                length(sub(sphere_after.1, p(0.0, 0.0, 1.0))) < 1e-9,
                "the sphere moves straight up the axis: {:?}",
                sphere_after.1
            );
            let (center_after, _) = sphere_face(&controller, 100);
            assert!(
                (center_after.x.abs() < 1e-9)
                    && (center_after.y.abs() < 1e-9)
                    && (center_after.z - (apex_z + 4.0)).abs() < 1e-9,
                "{center_after:?}"
            );
        }
        // Final relative geometry: rho = 0, u = r_s / sin = 4, f' = -r_s.
        let (center_after, radius_after) = sphere_face(&controller, 100);
        let (apex_after, axis_after, sin_after, cos_after) = cone_face(&controller, 101);
        let final_geometry =
            cone_sphere_geometry(center_after, apex_after, axis_after, sin_after, cos_after);
        assert!(final_geometry.rho < 1e-9, "{}", final_geometry.rho);
        assert!(
            (final_geometry.u - 4.0).abs() < 1e-9,
            "{}",
            final_geometry.u
        );
        assert!(
            (final_geometry.f + radius_after).abs() < 1e-9,
            "f' = -r_s: {}",
            final_geometry.f
        );
        let (u_t, formula) = tangency_point_u(&controller, 100, 101, -1.0);
        assert!((u_t - formula).abs() < 1e-9, "{u_t} vs {formula}");
        assert!((u_t - 3.0).abs() < 1e-9, "u_T = 4 - 2*0.5 = 3: {u_t}");
        assert!(u_t >= 0.0, "{u_t}");
        // The inside solve is one-shot: repeating MATE is a no-op.
        let again = tangent(&mut controller).expect("repeat tangent");
        assert_eq!(controller.session.assembly_mates.len(), 1);
        assert!(
            again.objects.is_empty(),
            "settled inside cone/sphere writes nothing"
        );
        let depth_after = undo_depth(&controller);
        assert_eq!(depth_after, depth_before + 1);
    }
}

#[test]
fn mateflip_switches_cone_sphere_between_outside_and_inside_and_back() {
    for sphere_first in [false, true] {
        let mut controller = controller_with(database([10.0, 0.0, 2.0], 2.0));
        let refs: [(u128, Option<&str>); 2] = if sphere_first {
            [(100, Some(FACE)), (101, Some(FACE))]
        } else {
            [(101, Some(FACE)), (100, Some(FACE))]
        };
        select(&mut controller, &refs);
        tangent(&mut controller).expect("tangent mate");
        let depth_after_tangent = undo_depth(&controller);
        let (saved_center, saved_radius) = sphere_face(&controller, 100);
        let (saved_apex, saved_axis, sin_half, cos_half) = cone_face(&controller, 101);
        let outside =
            cone_sphere_geometry(saved_center, saved_apex, saved_axis, sin_half, cos_half);
        assert!(
            (outside.f - saved_radius).abs() < 1e-9,
            "outside family first: {}",
            outside.f
        );
        let outcome = mateflip(&mut controller).expect("MATEFLIP");
        assert!(
            outcome.diagnostics.iter().any(|diagnostic| {
                diagnostic.code == "mateflip.applied"
                    && diagnostic.message.contains("tangent")
                    && diagnostic.message.contains("flipped=true")
            }),
            "{:?}",
            outcome.diagnostics
        );
        assert_eq!(controller.session.assembly_mates.len(), 1);
        assert!(controller.session.assembly_mates[0].flipped);
        assert_eq!(
            undo_depth(&controller),
            depth_after_tangent + 1,
            "one undo step per flip"
        );
        let (inside_center, inside_radius) = sphere_face(&controller, 100);
        let (inside_apex, inside_axis, inside_sin, inside_cos) = cone_face(&controller, 101);
        let inside = cone_sphere_geometry(
            inside_center,
            inside_apex,
            inside_axis,
            inside_sin,
            inside_cos,
        );
        assert!(
            (inside.f + inside_radius).abs() < 1e-9,
            "the flip moves to the inside family f = -r_s: {}",
            inside.f
        );
        assert!(
            length(sub(
                sub(inside_center, inside_apex),
                sub(saved_center, saved_apex)
            )) > 1e-3,
            "the flip changes the relative centre/apex placement"
        );
        let (u_t, formula) = tangency_point_u(&controller, 100, 101, -1.0);
        assert!((u_t - formula).abs() < 1e-9, "{u_t} vs {formula}");
        assert!(
            u_t >= 0.0,
            "inside tangency point on the positive nappe: {u_t}"
        );
        let back = mateflip(&mut controller).expect("MATEFLIP back");
        assert!(
            back.diagnostics.iter().any(|diagnostic| {
                diagnostic.code == "mateflip.applied"
                    && diagnostic.message.contains("tangent")
                    && diagnostic.message.contains("flipped=false")
            }),
            "{:?}",
            back.diagnostics
        );
        assert!(!controller.session.assembly_mates[0].flipped);
        let (back_center, back_radius) = sphere_face(&controller, 100);
        let (back_apex, back_axis, back_sin, back_cos) = cone_face(&controller, 101);
        let back_geometry =
            cone_sphere_geometry(back_center, back_apex, back_axis, back_sin, back_cos);
        assert!(
            (back_geometry.f - back_radius).abs() < 1e-9,
            "the second flip returns to the outside family: {}",
            back_geometry.f
        );
        assert!(
            length(sub(back_center, saved_center)) < 1e-9
                && length(sub(back_apex, saved_apex)) < 1e-9,
            "the second flip restores the outside placement: {back_center:?} {back_apex:?}"
        );
        // A further flip moves to the inside family again; undo restores the
        // pre-flip geometry while the session mate keeps its toggled flag.
        mateflip(&mut controller).expect("third MATEFLIP");
        assert!(controller.session.assembly_mates[0].flipped);
        let (third_center, third_radius) = sphere_face(&controller, 100);
        let (third_apex, third_axis, _, _) = cone_face(&controller, 101);
        let third = cone_sphere_geometry(third_center, third_apex, third_axis, back_sin, back_cos);
        assert!((third.f + third_radius).abs() < 1e-9, "{}", third.f);
        execute(&mut controller, CommandId::Undo, CommandPayload::None).expect("UNDO");
        let (undone_center, undone_radius) = sphere_face(&controller, 100);
        let (undone_apex, undone_axis, _, _) = cone_face(&controller, 101);
        let undone =
            cone_sphere_geometry(undone_center, undone_apex, undone_axis, back_sin, back_cos);
        assert!(
            (undone.f - undone_radius).abs() < 1e-9,
            "undo restores the pre-flip outside family: {}",
            undone.f
        );
        assert!(
            length(sub(undone_center, saved_center)) < 1e-9
                && length(sub(undone_apex, saved_apex)) < 1e-9,
            "undo restores the pre-flip placement"
        );
        assert!(
            controller.session.assembly_mates[0].flipped,
            "the session mate metadata is not part of the undo record"
        );
    }
}

#[test]
fn a_cone_sphere_tangent_survives_reopen_on_the_saved_family() {
    for flipped in [false, true] {
        let mut controller = controller_with(database([10.0, 0.0, 2.0], 2.0));
        select(&mut controller, &[(101, Some(FACE)), (100, Some(FACE))]);
        tangent(&mut controller).expect("tangent mate");
        if flipped {
            mateflip(&mut controller).expect("MATEFLIP");
        }
        let (saved_center, saved_radius) = sphere_face(&controller, 100);
        let (saved_apex, saved_axis, sin_half, cos_half) = cone_face(&controller, 101);
        let expected = if flipped { -saved_radius } else { saved_radius };
        let saved_geometry =
            cone_sphere_geometry(saved_center, saved_apex, saved_axis, sin_half, cos_half);
        assert!(
            (saved_geometry.f - expected).abs() < 1e-9,
            "saved family f = {expected}: {}",
            saved_geometry.f
        );
        let snapshot = controller.snapshot_document().expect("snapshot");
        let rows = snapshot
            .tables
            .get(cad_db::TableKind::Mates)
            .expect("mates table");
        assert_eq!(rows[0]["kind"], "tangent");
        // An unflipped row omits `flipped` (the table writes it only when true).
        let saved_flipped = rows[0]
            .get("flipped")
            .and_then(serde_json::Value::as_bool)
            .unwrap_or(false);
        assert_eq!(saved_flipped, flipped);
        assert_eq!(
            rows[0]["sub_elements"],
            serde_json::json!(["brep:face:0/0", "brep:face:0/0"])
        );
        let mut reopened = HostController::with_blank_document([800.0, 600.0]).expect("blank");
        reopened
            .install_snapshot(
                &snapshot,
                PersistenceState::untitled(),
                Some("tangent cone sphere".into()),
            )
            .expect("install");
        assert_eq!(reopened.session.assembly_mates.len(), 1);
        assert_eq!(reopened.session.assembly_mates[0].flipped, flipped);
        let (reopen_center, reopen_radius) = sphere_face(&reopened, 100);
        let (reopen_apex, reopen_axis, reopen_sin, reopen_cos) = cone_face(&reopened, 101);
        let reopen_geometry = cone_sphere_geometry(
            reopen_center,
            reopen_apex,
            reopen_axis,
            reopen_sin,
            reopen_cos,
        );
        assert!(
            (reopen_geometry.f - expected).abs() < 1e-9,
            "reopen keeps the saved family f = {expected}: {}",
            reopen_geometry.f
        );
        assert!(length(sub(reopen_center, saved_center)) < 1e-9);
        assert!(length(sub(reopen_apex, saved_apex)) < 1e-9);
        assert!(length(sub(reopen_axis, saved_axis)) < 1e-9);
        assert!((reopen_radius - saved_radius).abs() < 1e-9);
        select(&mut reopened, &[(101, Some(FACE)), (100, Some(FACE))]);
        let again = tangent(&mut reopened).expect("settled reopened tangent");
        assert!(
            again.objects.is_empty(),
            "the reopened cone/sphere tangent is already settled"
        );
        assert_eq!(reopened.session.assembly_mates.len(), 1);
    }
}

#[test]
fn tangent_refuses_a_cone_sphere_pair_with_the_tangency_point_below_the_apex() {
    let apex_z = cone_apex_z();
    // Centre on the axis 3 behind the apex, radius 2: f = +1.5 picks the
    // outside family and u_T = -3.25 + 1 = -2.25 < 0.
    for refs in [
        [(100, Some(FACE)), (101, Some(FACE))],
        [(101, Some(FACE)), (100, Some(FACE))],
    ] {
        let mut controller = controller_with(database([0.0, 0.0, apex_z - 3.0], 2.0));
        let bodies = [100u128, 101, 102];
        let placements = |controller: &HostController| -> Vec<BodyPlacement> {
            bodies
                .iter()
                .map(|id| body_placement(controller, *id))
                .collect()
        };
        let before = placements(&controller);
        let depth_before = undo_depth(&controller);
        select(&mut controller, &refs);
        let error = tangent(&mut controller).expect_err("tangency point below the apex");
        assert!(
            matches!(error, CadError::InvalidInput(ref message) if message.contains("assembly.mate.tangent_reference")),
            "{refs:?}: {error}"
        );
        assert!(controller.session.assembly_mates.is_empty());
        assert_eq!(undo_depth(&controller), depth_before);
        let after = placements(&controller);
        for (index, id) in bodies.iter().enumerate() {
            assert_same_placement(
                &before[index],
                &after[index],
                &format!("body {id} stays put for {refs:?}"),
            );
        }
    }
}

#[test]
fn tangent_still_refuses_cone_cone_and_cone_edge_pairs() {
    let mut controller = controller_with(database([10.0, 0.0, 2.0], 2.0));
    let bodies = [100u128, 101, 102];
    let placements = |controller: &HostController| -> Vec<BodyPlacement> {
        bodies
            .iter()
            .map(|id| body_placement(controller, *id))
            .collect()
    };
    let before = placements(&controller);
    let depth_before = undo_depth(&controller);
    let edge = "mesh:edge-vertices:0:1";
    #[allow(clippy::type_complexity)]
    let cases: [([(u128, Option<&str>); 2], &str); 3] = [
        ([(101, Some(FACE)), (102, Some(FACE))], "cone-cone"),
        ([(101, Some(FACE)), (101, Some(edge))], "cone-edge"),
        ([(101, Some(edge)), (101, Some(FACE))], "edge-cone"),
    ];
    for (refs, label) in cases {
        select(&mut controller, &refs);
        let error = tangent(&mut controller).expect_err(label);
        assert!(
            matches!(error, CadError::InvalidInput(ref message) if message.contains("assembly.mate.tangent_reference")),
            "{label}: {error}"
        );
        assert!(controller.session.assembly_mates.is_empty(), "{label}");
        assert_eq!(
            undo_depth(&controller),
            depth_before,
            "{label}: a refused tangent writes no undo record"
        );
        let after = placements(&controller);
        for (index, id) in bodies.iter().enumerate() {
            assert_same_placement(
                &before[index],
                &after[index],
                &format!("{label}: body {id} stays put"),
            );
        }
    }
}
