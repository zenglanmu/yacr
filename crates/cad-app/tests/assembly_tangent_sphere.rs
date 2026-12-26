//! Tangent mates between a spherical B-rep face and a planar B-rep face:
//! the sphere contributes its placement-mapped centre and scaled radius, so
//! `MATE TANGENT` puts the signed centre-to-plane distance at the radius while
//! keeping the current side (the second component moves, either selection
//! order, no rotation). `MATEFLIP` moves the second component to the other side
//! once and keeps the row's toggled flag; the steady-state solver keeps the
//! current side on reopen and on later solves. Sphere–sphere, sphere–cylinder,
//! sphere–cone and sphere–edge tangent pairs are refused by name without
//! writing, and a fabricated tangent row with no plane/sphere or cylinder
//! solution refuses the flip without writing.

use std::sync::Arc;

use cad_app::host::HostController;
use cad_app::{
    AssemblyMate, AssemblyMateSpec, Command, CommandId, CommandOutcome, CommandPayload,
    PersistenceState, SelectionSet,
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
type FabricatedRowCase = (Vec<EntityId>, Vec<Option<String>>, &'static str);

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

/// One solid body whose face 0 is the plane through `origin` with unit
/// `normal`; its display mesh is one triangle so mesh-edge keys exist too.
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

/// One solid body whose face 0 is a cylinder along `axis` and face 1 is a
/// plane.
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

/// One solid body whose face 0 is a cone along `axis` and face 1 is a plane.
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

/// Sphere A (centre `(2, 3, 10)`, radius 3), the plane B at `z = 0` with normal
/// `+Z`, sphere C, cylinder D and cone E: the sphere/plane tangent fixture and
/// the refused sphere pairs.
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
        .insert_entity(sphere_body(100, [2.0, 3.0, 10.0], 3.0))
        .expect("sphere A");
    builder
        .insert_entity(plane_body(101, [0.0, 0.0, 0.0], [0.0, 0.0, 1.0]))
        .expect("plane B");
    builder
        .insert_entity(sphere_body(102, [0.0, 0.0, 0.0], 2.0))
        .expect("sphere C");
    builder
        .insert_entity(cylinder_body(103, [20.0, 8.0, 4.0], [0.0, 1.0, 0.0]))
        .expect("cylinder D");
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

/// The signed distance from the sphere centre to the plane along the plane
/// normal.
fn signed_center_distance(center: Point3, plane_anchor: Point3, plane_normal: Point3) -> f64 {
    dot(sub(center, plane_anchor), plane_normal)
}

#[test]
fn a_plane_sphere_tangent_moves_the_second_sphere_to_the_current_side() {
    let mut controller = controller_with(database());
    let plane_before = body_placement(&controller, 101);
    let sphere_before = body_placement(&controller, 100);
    let (center_before, radius) = sphere_face(&controller, 100);
    assert!((radius - 3.0).abs() < 1e-9, "{radius}");
    assert!((center_before.z - 10.0).abs() < 1e-9, "{center_before:?}");
    let depth_before = undo_depth(&controller);

    select(
        &mut controller,
        &[(101, Some("brep:face:0/0")), (100, Some("brep:face:0/0"))],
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

    let (plane_anchor, plane_normal) = plane_face(&controller, 101, 0);
    let (center_after, radius_after) = sphere_face(&controller, 100);
    assert!((radius_after - 3.0).abs() < 1e-9, "{radius_after}");
    let signed = signed_center_distance(center_after, plane_anchor, plane_normal);
    assert!(
        (signed - radius).abs() < 1e-9,
        "centre-to-plane distance = radius on the current side: {signed}"
    );
    assert!(
        (center_after.x - 2.0).abs() < 1e-9
            && (center_after.y - 3.0).abs() < 1e-9
            && (center_after.z - 3.0).abs() < 1e-9,
        "the sphere only moves along the plane normal: {center_after:?}"
    );
    assert_eq!(undo_depth(&controller), depth_before + 1, "one undo step");
    assert_same_placement(
        &plane_before,
        &body_placement(&controller, 101),
        "the first (plane) component stays put",
    );
    assert_same_matrix(
        &sphere_before.0,
        &body_placement(&controller, 100).0,
        "the sphere keeps its rotation",
    );

    // A settled re-solve writes nothing and dedupes.
    let again = tangent(&mut controller).expect("repeat tangent");
    assert_eq!(controller.session.assembly_mates.len(), 1);
    assert!(
        again.objects.is_empty(),
        "a settled plane/sphere tangent writes nothing"
    );
    assert_eq!(undo_depth(&controller), depth_before + 1);

    // Sliding the sphere in the plane keeps the tangent.
    translate_body(&mut controller, 100, p(4.0, -2.0, 0.0));
    let slid = tangent(&mut controller).expect("slid tangent");
    assert!(
        slid.objects.is_empty(),
        "the in-plane slide stays unsnapped"
    );
    let (slid_center, _) = sphere_face(&controller, 100);
    assert!(
        (slid_center.x - 6.0).abs() < 1e-9
            && (slid_center.y - 1.0).abs() < 1e-9
            && (slid_center.z - 3.0).abs() < 1e-9,
        "{slid_center:?}"
    );

    // Undo restores the pre-mate geometry; the session mate row stays.
    execute(&mut controller, CommandId::Undo, CommandPayload::None).expect("UNDO");
    let (undone_center, _) = sphere_face(&controller, 100);
    assert!(
        (undone_center.x - 2.0).abs() < 1e-9
            && (undone_center.y - 3.0).abs() < 1e-9
            && (undone_center.z - 10.0).abs() < 1e-9,
        "undo restores the pre-mate sphere centre: {undone_center:?}"
    );
    assert_eq!(
        controller.session.assembly_mates.len(),
        1,
        "the session mate row is not part of the undo record"
    );
}

#[test]
fn mateflip_moves_a_plane_sphere_tangent_to_the_other_side_and_undo_keeps_the_flag() {
    let mut controller = controller_with(database());
    select(
        &mut controller,
        &[(101, Some("brep:face:0/0")), (100, Some("brep:face:0/0"))],
    );
    tangent(&mut controller).expect("tangent mate");
    let (plane_anchor, plane_normal) = plane_face(&controller, 101, 0);
    let (before_center, radius) = sphere_face(&controller, 100);
    let before_signed = signed_center_distance(before_center, plane_anchor, plane_normal);
    assert!((before_signed - radius).abs() < 1e-9, "{before_signed}");
    let sphere_before_flip = body_placement(&controller, 100);
    let depth_before = undo_depth(&controller);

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
    assert_eq!(undo_depth(&controller), depth_before + 1, "one undo step");
    let (flipped_center, flipped_radius) = sphere_face(&controller, 100);
    let flipped_signed = signed_center_distance(flipped_center, plane_anchor, plane_normal);
    assert!(
        (flipped_signed - radius).abs() < 1e-9,
        "distance = radius on the opposite side of the plane: {flipped_signed}"
    );
    assert!(
        (flipped_signed + before_signed).abs() < 1e-9,
        "the signed side reversed: {before_signed} -> {flipped_signed}"
    );
    assert!((flipped_radius - radius).abs() < 1e-9);
    assert_same_matrix(
        &sphere_before_flip.0,
        &body_placement(&controller, 100).0,
        "the sphere rotation is unchanged by the flip",
    );

    let back = mateflip(&mut controller).expect("MATEFLIP back");
    assert!(
        back.diagnostics.iter().any(|diagnostic| {
            diagnostic.code == "mateflip.applied" && diagnostic.message.contains("flipped=false")
        }),
        "{:?}",
        back.diagnostics
    );
    assert!(!controller.session.assembly_mates[0].flipped);
    let (back_center, _) = sphere_face(&controller, 100);
    let back_signed = signed_center_distance(back_center, plane_anchor, plane_normal);
    assert!(
        (back_signed - before_signed).abs() < 1e-9,
        "the second flip returns to the original side: {back_signed}"
    );

    // A further flip moves to the far side; undo restores the pre-flip
    // geometry while the session mate keeps its toggled flag.
    mateflip(&mut controller).expect("third MATEFLIP");
    let (third_center, _) = sphere_face(&controller, 100);
    let third_signed = signed_center_distance(third_center, plane_anchor, plane_normal);
    assert!((third_signed + radius).abs() < 1e-9, "{third_signed}");
    execute(&mut controller, CommandId::Undo, CommandPayload::None).expect("UNDO");
    let (undone_center, _) = sphere_face(&controller, 100);
    let undone_signed = signed_center_distance(undone_center, plane_anchor, plane_normal);
    assert!(
        (undone_signed - before_signed).abs() < 1e-9,
        "undo restores the pre-flip side: {undone_signed}"
    );
    assert!(
        controller.session.assembly_mates[0].flipped,
        "the session mate metadata is not part of the undo record"
    );
}

#[test]
fn a_sphere_plane_tangent_moves_the_second_plane_to_the_current_side() {
    let mut controller = controller_with(database());
    let sphere_before = body_placement(&controller, 100);
    select(
        &mut controller,
        &[(100, Some("brep:face:0/0")), (101, Some("brep:face:0/0"))],
    );
    tangent(&mut controller).expect("tangent mate");
    let (plane_anchor, plane_normal) = plane_face(&controller, 101, 0);
    let (sphere_center, radius) = sphere_face(&controller, 100);
    let signed = signed_center_distance(sphere_center, plane_anchor, plane_normal);
    assert!(
        (signed - radius).abs() < 1e-9,
        "the moved plane puts the centre at distance = radius: {signed}"
    );
    assert!(
        plane_anchor.x.abs() < 1e-9
            && plane_anchor.y.abs() < 1e-9
            && (plane_anchor.z - 7.0).abs() < 1e-9,
        "the plane anchor moves to z = 10 - 3: {plane_anchor:?}"
    );
    assert!(
        (plane_normal.z - 1.0).abs() < 1e-9,
        "the plane normal is unchanged: {plane_normal:?}"
    );
    assert_same_placement(
        &sphere_before,
        &body_placement(&controller, 100),
        "the first (sphere) component stays put",
    );
    assert!(
        tangent(&mut controller)
            .expect("repeat tangent")
            .objects
            .is_empty(),
        "a settled sphere/plane tangent writes nothing"
    );

    // Sliding the plane in-plane stays free.
    translate_body(&mut controller, 101, p(5.0, -4.0, 0.0));
    let slid = tangent(&mut controller).expect("slid tangent");
    assert!(
        slid.objects.is_empty(),
        "the in-plane slide stays unsnapped"
    );
    let (slid_anchor, slid_normal) = plane_face(&controller, 101, 0);
    assert!(
        (slid_anchor.x - 5.0).abs() < 1e-9
            && (slid_anchor.y + 4.0).abs() < 1e-9
            && (slid_anchor.z - 7.0).abs() < 1e-9,
        "{slid_anchor:?}"
    );
    assert!((slid_normal.z - 1.0).abs() < 1e-9, "{slid_normal:?}");

    // Flip: the second (plane) component moves to the other side.
    mateflip(&mut controller).expect("MATEFLIP");
    assert!(controller.session.assembly_mates[0].flipped);
    let (flipped_anchor, flipped_normal) = plane_face(&controller, 101, 0);
    let flipped_signed = signed_center_distance(sphere_center, flipped_anchor, flipped_normal);
    assert!(
        (flipped_signed + radius).abs() < 1e-9,
        "the flipped plane puts the centre on the other side at distance = radius: {flipped_signed}"
    );
    assert!(
        (flipped_anchor.z - 13.0).abs() < 1e-9,
        "the plane moves to z = 10 + 3: {flipped_anchor:?}"
    );

    mateflip(&mut controller).expect("MATEFLIP back");
    assert!(!controller.session.assembly_mates[0].flipped);
    let (back_anchor, _) = plane_face(&controller, 101, 0);
    let back_signed = signed_center_distance(sphere_center, back_anchor, plane_normal);
    assert!((back_signed - radius).abs() < 1e-9, "{back_signed}");
    assert!(
        (back_anchor.z - 7.0).abs() < 1e-9,
        "the second flip returns the plane to z = 7: {back_anchor:?}"
    );
}

#[test]
fn a_flipped_sphere_plane_tangent_survives_reopen_on_the_saved_side() {
    let mut controller = controller_with(database());
    select(
        &mut controller,
        &[(101, Some("brep:face:0/0")), (100, Some("brep:face:0/0"))],
    );
    tangent(&mut controller).expect("tangent mate");
    mateflip(&mut controller).expect("MATEFLIP");
    assert!(controller.session.assembly_mates[0].flipped);
    let (saved_plane_anchor, saved_plane_normal) = plane_face(&controller, 101, 0);
    let (saved_center, radius) = sphere_face(&controller, 100);
    let saved_signed = signed_center_distance(saved_center, saved_plane_anchor, saved_plane_normal);
    assert!(
        (saved_signed + radius).abs() < 1e-9,
        "the fixture is flipped onto the negative side: {saved_signed}"
    );

    let snapshot = controller.snapshot_document().expect("snapshot");
    let rows = snapshot
        .tables
        .get(cad_db::TableKind::Mates)
        .expect("mates table");
    assert_eq!(rows[0]["kind"], "tangent");
    assert_eq!(rows[0]["flipped"], serde_json::json!(true));
    assert_eq!(
        rows[0]["sub_elements"],
        serde_json::json!(["brep:face:0/0", "brep:face:0/0"])
    );

    let mut reopened = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    reopened
        .install_snapshot(
            &snapshot,
            PersistenceState::untitled(),
            Some("tangent sphere".into()),
        )
        .expect("install");
    assert_eq!(reopened.session.assembly_mates.len(), 1);
    assert!(reopened.session.assembly_mates[0].flipped);
    let (reopened_plane_anchor, reopened_plane_normal) = plane_face(&reopened, 101, 0);
    let (reopened_center, reopened_radius) = sphere_face(&reopened, 100);
    assert!((reopened_radius - radius).abs() < 1e-9);
    let reopened_signed = signed_center_distance(
        reopened_center,
        reopened_plane_anchor,
        reopened_plane_normal,
    );
    assert!(
        (reopened_signed + radius).abs() < 1e-9,
        "reopen solves on the saved flipped side: {reopened_signed}"
    );
    assert!((reopened_signed - saved_signed).abs() < 1e-9);
    assert!(
        length(sub(reopened_center, saved_center)) < 1e-9,
        "reopen leaves the saved geometry in place"
    );

    // The reopened row resolves to a sphere centre and a plane again and
    // re-solves as a no-op on that side.
    select(
        &mut reopened,
        &[(101, Some("brep:face:0/0")), (100, Some("brep:face:0/0"))],
    );
    let again = tangent(&mut reopened).expect("settled reopened tangent");
    assert!(
        again.objects.is_empty(),
        "the reopened flipped tangent is already settled"
    );
    assert_eq!(reopened.session.assembly_mates.len(), 1);
}

#[test]
fn tangent_refuses_sphere_pairs_without_a_plane_without_writing() {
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
    let cases: [TangentRefsCase<'_>; 4] = [
        (
            [(100, Some("brep:face:0/0")), (102, Some("brep:face:0/0"))],
            "sphere-sphere",
        ),
        (
            [(100, Some("brep:face:0/0")), (103, Some("brep:face:0/0"))],
            "sphere-cylinder",
        ),
        (
            [(100, Some("brep:face:0/0")), (104, Some("brep:face:0/0"))],
            "sphere-cone",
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

#[test]
fn mateflip_refuses_fabricated_sphere_tangent_rows_without_writing() {
    let cases: [FabricatedRowCase; 3] = [
        (
            vec![EntityId(100), EntityId(102)],
            vec![Some("brep:face:0/0".into()), Some("brep:face:0/0".into())],
            "sphere-sphere",
        ),
        (
            vec![EntityId(100), EntityId(103)],
            vec![Some("brep:face:0/0".into()), Some("brep:face:0/0".into())],
            "sphere-cylinder",
        ),
        (
            vec![EntityId(100), EntityId(100)],
            vec![
                Some("brep:face:0/0".into()),
                Some("mesh:edge-vertices:0:1".into()),
            ],
            "sphere-edge",
        ),
    ];
    for (components, sub_elements, label) in cases {
        let mut controller = controller_with(database());
        controller.session.assembly_mates = vec![AssemblyMate {
            kind: MateKind::Tangent,
            components,
            value: None,
            sub_elements,
            flipped: false,
        }];
        let bodies = [100u128, 101, 102, 103, 104];
        let before: Vec<BodyPlacement> = bodies
            .iter()
            .map(|id| body_placement(&controller, *id))
            .collect();
        let depth_before = undo_depth(&controller);

        let error = mateflip(&mut controller).expect_err("no flipped solution");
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
