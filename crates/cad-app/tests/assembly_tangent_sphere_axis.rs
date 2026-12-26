//! Tangent mates between a spherical B-rep face and a cylindrical B-rep face:
//! the sphere contributes its placement-mapped centre and scaled radius and the
//! cylinder its placement-mapped axis, unit direction and scaled radius, so
//! `MATE TANGENT` translates the second component along the radial direction
//! from the axis to the sphere centre until the centre-to-axis distance is
//! `r_sphere + r_cylinder` (`2 + 3 = 5` here), keeping the current radial side,
//! the axis direction and the axial position free, with no rotation (either
//! selection order). A sphere centre on the axis uses the deterministic
//! perpendicular (`+Y` for a `+Z` axis). `MATEFLIP` has no other side for a
//! sphere/cylinder tangent and refuses without writing; the steady-state solver
//! keeps the current side, so a saved row survives reopen at the radius sum.
//! Sphere–cone (a conical axis has no radius) and sphere–edge tangent pairs are
//! still refused by name without writing.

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
    Transform3,
};

type BodyPlacement = ([[f64; 3]; 3], Point3, f64);
type TangentRefsCase<'a> = ([(u128, Option<&'a str>); 2], &'a str);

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

/// Distance from `point` to the line through `anchor` along the unit `axis`.
fn line_distance(point: Point3, anchor: Point3, axis: Point3) -> f64 {
    let delta = sub(point, anchor);
    let along = dot(delta, axis);
    length(sub(delta, scale(axis, along)))
}

/// The unit radial direction from the cylinder axis (through `anchor` along the
/// unit `direction`) to `center`.
fn radial_from_axis(center: Point3, anchor: Point3, direction: Point3) -> Point3 {
    let delta = sub(center, anchor);
    let along = dot(delta, direction);
    unit(sub(delta, scale(direction, along)))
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
/// and face 1 is a plane through the centre. Its display mesh is one triangle
/// so mesh-edge keys exist too.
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

/// One solid body whose face 0 is a cylinder along `axis` with radius 3 and
/// face 1 is a plane.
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

/// One solid body whose face 0 is a cone along `axis` (radius 3 at `origin`)
/// and face 1 is a plane.
fn cone_body(id: u128, origin: [f64; 3], axis: [f64; 3]) -> DbEntity {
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

/// Sphere A (centre `(10, 0, 5)`, radius 2), the cylinder B along `+Z` through
/// the origin (radius 3), sphere C at `(0, 10, 5)` (radius 2), sphere D on the
/// cylinder axis at `(0, 0, 5)` (radius 2), and cone E for the refused
/// sphere/cone pair.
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
        .insert_entity(sphere_body(100, [10.0, 0.0, 5.0], 2.0))
        .expect("sphere A");
    builder
        .insert_entity(cylinder_body(101, [0.0, 0.0, 0.0], [0.0, 0.0, 1.0]))
        .expect("cylinder B");
    builder
        .insert_entity(sphere_body(102, [0.0, 10.0, 5.0], 2.0))
        .expect("sphere C");
    builder
        .insert_entity(sphere_body(103, [0.0, 0.0, 5.0], 2.0))
        .expect("sphere D");
    builder
        .insert_entity(cone_body(104, [5.0, 6.0, 7.0], [0.0, 0.0, 1.0]))
        .expect("cone E");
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

/// The world anchor, unit direction and placement-scaled radius of face 0's
/// cylinder.
fn cylinder_axis(controller: &HostController, id: u128) -> (Point3, Point3, f64) {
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
        .expect("cylinder face");
    let BrepSurface::Cylinder {
        origin,
        axis,
        radius,
        ..
    } = &face.surface
    else {
        panic!("face 0 is not a cylinder");
    };
    let placement = brep.placement.unwrap_or_else(BrepPlacement::identity);
    (
        placement.apply(*origin),
        unit(placement.apply_direction(*axis)),
        radius.abs() * placement.scale.abs(),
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

fn translate_body(controller: &mut HostController, id: u128, offset: Point3) {
    let document = controller.document_id;
    let state = controller
        .application
        .workspace
        .documents
        .get_mut(&document)
        .expect("document");
    let mut candidate = state.drawing.as_ref().clone();
    let entity = candidate.entity(EntityId(id)).expect("body").clone();
    let mut after = entity.clone();
    after.geometry = cad_db::transform_geometry(&entity.geometry, &Transform3::translation(offset))
        .expect("transform");
    let mut staged = candidate
        .begin_drawing_transaction("test move", cad_domain::TransactionId(u128::MAX))
        .expect("transaction");
    staged.update_entity(after).expect("update");
    staged.commit().expect("commit");
    state.drawing = Arc::new(candidate);
}

#[test]
fn a_sphere_then_cylinder_tangent_moves_the_cylinder_axis_to_the_radius_sum() {
    let mut controller = controller_with(database());
    let sphere_before = body_placement(&controller, 100);
    let cylinder_before = body_placement(&controller, 101);
    let (center_before, radius_before) = sphere_face(&controller, 100);
    assert!((radius_before - 2.0).abs() < 1e-9, "{radius_before}");
    assert!((center_before.x - 10.0).abs() < 1e-9, "{center_before:?}");
    let depth_before = undo_depth(&controller);

    select(
        &mut controller,
        &[(100, Some("brep:face:0/0")), (101, Some("brep:face:0/0"))],
    );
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
        vec![
            Some("brep:face:0/0".to_string()),
            Some("brep:face:0/0".to_string())
        ]
    );

    let (axis_anchor, axis_direction, cylinder_radius) = cylinder_axis(&controller, 101);
    assert!(
        (axis_anchor.x - 5.0).abs() < 1e-9
            && axis_anchor.y.abs() < 1e-9
            && axis_anchor.z.abs() < 1e-9,
        "the axis moves radially to x = 10 - 5: {axis_anchor:?}"
    );
    assert!((cylinder_radius - 3.0).abs() < 1e-9, "{cylinder_radius}");
    assert!(
        (axis_direction.z - 1.0).abs() < 1e-9,
        "the axis direction is unchanged: {axis_direction:?}"
    );
    let (center_after, radius_after) = sphere_face(&controller, 100);
    assert!((radius_after - 2.0).abs() < 1e-9, "{radius_after}");
    assert!(
        (center_after.x - 10.0).abs() < 1e-9
            && center_after.y.abs() < 1e-9
            && (center_after.z - 5.0).abs() < 1e-9,
        "the first (sphere) centre stays put: {center_after:?}"
    );
    let distance = line_distance(center_after, axis_anchor, axis_direction);
    assert!(
        (distance - 5.0).abs() < 1e-9,
        "centre-to-axis distance = r_sphere + r_cylinder: {distance}"
    );
    let radial = radial_from_axis(center_after, axis_anchor, axis_direction);
    assert!(
        (radial.x - 1.0).abs() < 1e-9 && radial.y.abs() < 1e-9 && radial.z.abs() < 1e-9,
        "the +X radial side is kept: {radial:?}"
    );
    assert_same_placement(
        &sphere_before,
        &body_placement(&controller, 100),
        "the first (sphere) component stays put",
    );
    assert_same_matrix(
        &cylinder_before.0,
        &body_placement(&controller, 101).0,
        "the cylinder keeps its rotation",
    );
    assert_eq!(undo_depth(&controller), depth_before + 1, "one undo step");

    // A settled re-solve writes nothing and dedupes; the axial slide stays free.
    let again = tangent(&mut controller).expect("repeat tangent");
    assert_eq!(controller.session.assembly_mates.len(), 1);
    assert!(
        again.objects.is_empty(),
        "a settled sphere/cylinder tangent writes nothing"
    );
    translate_body(&mut controller, 101, p(0.0, 0.0, 7.0));
    let slid = tangent(&mut controller).expect("slid tangent");
    assert!(slid.objects.is_empty(), "the axial slide stays unsnapped");
    let (slid_anchor, slid_direction, _) = cylinder_axis(&controller, 101);
    assert!(
        (slid_anchor.x - 5.0).abs() < 1e-9
            && slid_anchor.y.abs() < 1e-9
            && (slid_anchor.z - 7.0).abs() < 1e-9,
        "the axis slides along itself: {slid_anchor:?}"
    );
    assert!((slid_direction.z - 1.0).abs() < 1e-9, "{slid_direction:?}");

    // Undo restores the pre-mate geometry; the session mate row stays.
    execute(&mut controller, CommandId::Undo, CommandPayload::None).expect("UNDO");
    let (undone_anchor, undone_direction, _) = cylinder_axis(&controller, 101);
    assert!(
        undone_anchor.x.abs() < 1e-9
            && undone_anchor.y.abs() < 1e-9
            && undone_anchor.z.abs() < 1e-9,
        "undo restores the pre-mate cylinder axis: {undone_anchor:?}"
    );
    assert!(
        (undone_direction.z - 1.0).abs() < 1e-9,
        "{undone_direction:?}"
    );
    let (undone_center, _) = sphere_face(&controller, 100);
    assert!(
        (undone_center.x - 10.0).abs() < 1e-9
            && undone_center.y.abs() < 1e-9
            && (undone_center.z - 5.0).abs() < 1e-9,
        "{undone_center:?}"
    );
    assert_eq!(
        controller.session.assembly_mates.len(),
        1,
        "the session mate row is not part of the undo record"
    );
}

#[test]
fn a_cylinder_then_sphere_tangent_moves_the_sphere_center_to_the_radius_sum() {
    let mut controller = controller_with(database());
    let cylinder_before = body_placement(&controller, 101);
    let sphere_before = body_placement(&controller, 100);
    let (center_before, _) = sphere_face(&controller, 100);
    assert!((center_before.x - 10.0).abs() < 1e-9, "{center_before:?}");
    let depth_before = undo_depth(&controller);

    select(
        &mut controller,
        &[(101, Some("brep:face:0/0")), (100, Some("brep:face:0/0"))],
    );
    tangent(&mut controller).expect("tangent mate");
    let (center_after, radius_after) = sphere_face(&controller, 100);
    assert!((radius_after - 2.0).abs() < 1e-9, "{radius_after}");
    assert!(
        (center_after.x - 5.0).abs() < 1e-9
            && center_after.y.abs() < 1e-9
            && (center_after.z - 5.0).abs() < 1e-9,
        "the sphere centre moves to x = 5 at the same z: {center_after:?}"
    );
    let (axis_anchor, axis_direction, cylinder_radius) = cylinder_axis(&controller, 101);
    assert!(
        axis_anchor.x.abs() < 1e-9 && axis_anchor.y.abs() < 1e-9 && axis_anchor.z.abs() < 1e-9,
        "the first (cylinder) axis stays put: {axis_anchor:?}"
    );
    assert!((axis_direction.z - 1.0).abs() < 1e-9, "{axis_direction:?}");
    assert!((cylinder_radius - 3.0).abs() < 1e-9, "{cylinder_radius}");
    let distance = line_distance(center_after, axis_anchor, axis_direction);
    assert!((distance - 5.0).abs() < 1e-9, "{distance}");
    let radial = radial_from_axis(center_after, axis_anchor, axis_direction);
    assert!(
        (radial.x - 1.0).abs() < 1e-9 && radial.y.abs() < 1e-9 && radial.z.abs() < 1e-9,
        "the +X radial side is kept: {radial:?}"
    );
    assert_same_placement(
        &cylinder_before,
        &body_placement(&controller, 101),
        "the first (cylinder) component stays put",
    );
    assert_same_matrix(
        &sphere_before.0,
        &body_placement(&controller, 100).0,
        "the sphere keeps its rotation",
    );
    assert_eq!(undo_depth(&controller), depth_before + 1, "one undo step");
    assert!(
        tangent(&mut controller)
            .expect("repeat tangent")
            .objects
            .is_empty(),
        "a settled sphere/cylinder tangent writes nothing"
    );
    execute(&mut controller, CommandId::Undo, CommandPayload::None).expect("UNDO");
    let (undone_center, _) = sphere_face(&controller, 100);
    assert!(
        (undone_center.x - 10.0).abs() < 1e-9
            && undone_center.y.abs() < 1e-9
            && (undone_center.z - 5.0).abs() < 1e-9,
        "undo restores the pre-mate sphere centre: {undone_center:?}"
    );
    assert_eq!(controller.session.assembly_mates.len(), 1);
}

#[test]
fn an_axis_then_sphere_tangent_keeps_the_plus_y_radial_side() {
    let mut controller = controller_with(database());
    let cylinder_before = body_placement(&controller, 101);
    select(
        &mut controller,
        &[(101, Some("brep:face:0/0")), (102, Some("brep:face:0/0"))],
    );
    tangent(&mut controller).expect("tangent mate");
    let (center_after, radius_after) = sphere_face(&controller, 102);
    assert!((radius_after - 2.0).abs() < 1e-9, "{radius_after}");
    assert!(
        center_after.x.abs() < 1e-9
            && (center_after.y - 5.0).abs() < 1e-9
            && (center_after.z - 5.0).abs() < 1e-9,
        "the sphere centre moves in +Y to y = 5 at the same z: {center_after:?}"
    );
    let (axis_anchor, axis_direction, _) = cylinder_axis(&controller, 101);
    assert!(
        axis_anchor.x.abs() < 1e-9 && axis_anchor.y.abs() < 1e-9 && axis_anchor.z.abs() < 1e-9,
        "the first (cylinder) axis stays put: {axis_anchor:?}"
    );
    assert!((axis_direction.z - 1.0).abs() < 1e-9, "{axis_direction:?}");
    let distance = line_distance(center_after, axis_anchor, axis_direction);
    assert!((distance - 5.0).abs() < 1e-9, "{distance}");
    let radial = radial_from_axis(center_after, axis_anchor, axis_direction);
    assert!(
        radial.x.abs() < 1e-9 && (radial.y - 1.0).abs() < 1e-9 && radial.z.abs() < 1e-9,
        "the +Y radial side is kept: {radial:?}"
    );
    assert_same_placement(
        &cylinder_before,
        &body_placement(&controller, 101),
        "the first (cylinder) component stays put",
    );
    assert!(
        tangent(&mut controller)
            .expect("repeat tangent")
            .objects
            .is_empty(),
        "a settled sphere/cylinder tangent writes nothing"
    );
}

#[test]
fn a_sphere_center_on_the_axis_uses_the_deterministic_plus_y_side() {
    // Sphere first: the axis moves to -Y so the centre sits +Y of it at 5.
    let mut controller = controller_with(database());
    select(
        &mut controller,
        &[(103, Some("brep:face:0/0")), (101, Some("brep:face:0/0"))],
    );
    tangent(&mut controller).expect("tangent mate");
    let (center_after, _) = sphere_face(&controller, 103);
    assert!(
        center_after.x.abs() < 1e-9
            && center_after.y.abs() < 1e-9
            && (center_after.z - 5.0).abs() < 1e-9,
        "the first (sphere) centre stays on its axis: {center_after:?}"
    );
    let (axis_anchor, axis_direction, _) = cylinder_axis(&controller, 101);
    assert!(
        axis_anchor.x.abs() < 1e-9
            && (axis_anchor.y + 5.0).abs() < 1e-9
            && axis_anchor.z.abs() < 1e-9,
        "perpendicular_to(+Z) = +Y puts the axis at y = -5: {axis_anchor:?}"
    );
    let distance = line_distance(center_after, axis_anchor, axis_direction);
    assert!((distance - 5.0).abs() < 1e-9, "{distance}");
    let radial = radial_from_axis(center_after, axis_anchor, axis_direction);
    assert!(
        radial.x.abs() < 1e-9 && (radial.y - 1.0).abs() < 1e-9 && radial.z.abs() < 1e-9,
        "{radial:?}"
    );
    assert!(
        tangent(&mut controller)
            .expect("repeat tangent")
            .objects
            .is_empty(),
        "a settled coaxial sphere/cylinder tangent writes nothing"
    );

    // Cylinder first: the sphere centre moves along +Y to y = 5.
    let mut controller = controller_with(database());
    select(
        &mut controller,
        &[(101, Some("brep:face:0/0")), (103, Some("brep:face:0/0"))],
    );
    tangent(&mut controller).expect("tangent mate");
    let (center_after, _) = sphere_face(&controller, 103);
    assert!(
        center_after.x.abs() < 1e-9
            && (center_after.y - 5.0).abs() < 1e-9
            && (center_after.z - 5.0).abs() < 1e-9,
        "the sphere centre moves along the deterministic +Y: {center_after:?}"
    );
    let (axis_anchor, axis_direction, _) = cylinder_axis(&controller, 101);
    assert!(
        axis_anchor.x.abs() < 1e-9 && axis_anchor.y.abs() < 1e-9 && axis_anchor.z.abs() < 1e-9,
        "the first (cylinder) axis stays put: {axis_anchor:?}"
    );
    let radial = radial_from_axis(center_after, axis_anchor, axis_direction);
    assert!(
        radial.x.abs() < 1e-9 && (radial.y - 1.0).abs() < 1e-9 && radial.z.abs() < 1e-9,
        "{radial:?}"
    );
}

#[test]
fn mateflip_refuses_a_sphere_cylinder_tangent_without_writing() {
    let orders: [TangentRefsCase<'_>; 2] = [
        (
            [(100, Some("brep:face:0/0")), (101, Some("brep:face:0/0"))],
            "sphere-cylinder",
        ),
        (
            [(101, Some("brep:face:0/0")), (100, Some("brep:face:0/0"))],
            "cylinder-sphere",
        ),
    ];
    for (refs, label) in orders {
        let mut controller = controller_with(database());
        select(&mut controller, &refs);
        tangent(&mut controller).expect("tangent mate");
        let bodies = [100u128, 101];
        let before: Vec<BodyPlacement> = bodies
            .iter()
            .map(|id| body_placement(&controller, *id))
            .collect();
        let depth_before = undo_depth(&controller);

        let error =
            mateflip(&mut controller).expect_err("a sphere/cylinder tangent has no other side");
        assert!(
            matches!(error, CadError::InvalidInput(ref message) if message.contains("mateflip.tangent_unsupported")),
            "{label}: {error}"
        );
        assert_eq!(controller.session.assembly_mates.len(), 1, "{label}");
        assert!(
            !controller.session.assembly_mates[0].flipped,
            "{label}: the flag stays false"
        );
        assert_eq!(
            undo_depth(&controller),
            depth_before,
            "{label}: a refused flip writes no undo record"
        );
        for (index, id) in bodies.iter().enumerate() {
            assert_same_placement(
                &before[index],
                &body_placement(&controller, *id),
                &format!("{label}: body {id} is untouched"),
            );
        }
    }
}

#[test]
fn a_sphere_cylinder_tangent_survives_reopen_at_the_radius_sum() {
    let mut controller = controller_with(database());
    select(
        &mut controller,
        &[(100, Some("brep:face:0/0")), (101, Some("brep:face:0/0"))],
    );
    tangent(&mut controller).expect("tangent mate");
    let (saved_anchor, saved_direction, saved_radius) = cylinder_axis(&controller, 101);
    let (saved_center, _) = sphere_face(&controller, 100);
    let saved_placement = body_placement(&controller, 101);
    assert!(
        (line_distance(saved_center, saved_anchor, saved_direction) - 5.0).abs() < 1e-9,
        "the fixture is settled at the radius sum"
    );

    let snapshot = controller.snapshot_document().expect("snapshot");
    let rows = snapshot
        .tables
        .get(cad_db::TableKind::Mates)
        .expect("mates table");
    assert_eq!(rows[0]["kind"], "tangent");
    assert!(
        rows[0].get("flipped").is_none(),
        "an unflipped row omits the flag"
    );
    assert_eq!(
        rows[0]["sub_elements"],
        serde_json::json!(["brep:face:0/0", "brep:face:0/0"])
    );

    let mut reopened = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    reopened
        .install_snapshot(
            &snapshot,
            PersistenceState::untitled(),
            Some("tangent sphere cylinder".into()),
        )
        .expect("install");
    assert_eq!(reopened.session.assembly_mates.len(), 1);
    assert!(!reopened.session.assembly_mates[0].flipped);
    let (reopened_anchor, reopened_direction, reopened_radius) = cylinder_axis(&reopened, 101);
    let (reopened_center, _) = sphere_face(&reopened, 100);
    assert!((reopened_radius - saved_radius).abs() < 1e-9);
    let distance = line_distance(reopened_center, reopened_anchor, reopened_direction);
    assert!(
        (distance - 5.0).abs() < 1e-9,
        "reopen solves at the saved radius sum: {distance}"
    );
    assert!(
        length(sub(reopened_anchor, saved_anchor)) < 1e-9,
        "reopen leaves the saved axis in place"
    );
    assert!(
        length(sub(reopened_center, saved_center)) < 1e-9,
        "reopen leaves the saved centre in place"
    );
    assert_same_placement(
        &saved_placement,
        &body_placement(&reopened, 101),
        "reopen leaves the saved cylinder placement in place",
    );

    select(
        &mut reopened,
        &[(100, Some("brep:face:0/0")), (101, Some("brep:face:0/0"))],
    );
    let again = tangent(&mut reopened).expect("settled reopened tangent");
    assert!(
        again.objects.is_empty(),
        "the reopened sphere/cylinder tangent is already settled"
    );
    assert_eq!(reopened.session.assembly_mates.len(), 1);
}

#[test]
fn tangent_refuses_sphere_cone_and_sphere_edge_without_writing() {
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
    let edge_key = "mesh:edge-vertices:0:1";
    let cases: [TangentRefsCase<'_>; 3] = [
        (
            [(100, Some("brep:face:0/0")), (104, Some("brep:face:0/0"))],
            "sphere-cone",
        ),
        (
            [(104, Some("brep:face:0/0")), (100, Some("brep:face:0/0"))],
            "cone-sphere",
        ),
        (
            [(100, Some("brep:face:0/0")), (100, Some(edge_key))],
            "sphere-edge",
        ),
    ];
    for (refs, label) in cases {
        select(&mut controller, &refs);
        let error = tangent(&mut controller).expect_err(label);
        assert!(
            matches!(error, CadError::InvalidInput(ref message) if message.contains("assembly.mate.tangent_reference")),
            "{label}: {error}"
        );
        assert!(
            controller.session.assembly_mates.is_empty(),
            "{label}: no mate row is recorded"
        );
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
                &format!("{label}: body {id} is untouched"),
            );
        }
    }
}
