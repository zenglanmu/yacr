//! Tangent mates between a conical B-rep face and a planar B-rep face: a plane
//! is tangent to a cone along one ruling when it passes through the cone apex
//! and its normal makes `dot(normal, axis) = side * sin(half angle)` with the
//! cone axis. `MATE TANGENT` moves the second component (either selection
//! order): a second cone rotates about its apex and translates the apex onto
//! the plane, a second plane rotates about its anchor and translates through
//! the apex. `MATEFLIP` moves to the mirror tangent family and back; the
//! steady-state solver keeps the current family, the row survives reopen and
//! one mate is one undo record. A cone against an edge, and a cone with an
//! invalid half angle, are refused by name without writing; two valid cones are
//! solved in either order by the common tangent-plane family of
//! `mate_tangent_cone_pair.rs`.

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

/// One solid body whose face 0 is a cone along `axis` with the given reference
/// `radius` at `origin` and half-angle sine/cosine, and face 1 is a plane.
fn cone_body_with(
    id: u128,
    origin: [f64; 3],
    axis: [f64; 3],
    radius: f64,
    sin_half_angle: f64,
    cos_half_angle: f64,
) -> DbEntity {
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
                radius,
                sin_half_angle,
                cos_half_angle,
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

/// One solid body whose face 0 is a cone with the 30-degree half angle
/// (`sin = 0.5`, `cos = sqrt(3) / 2`) and reference radius 4 at `origin`.
fn cone_body(id: u128, origin: [f64; 3], axis: [f64; 3]) -> DbEntity {
    cone_body_with(id, origin, axis, 4.0, 0.5, 3.0f64.sqrt() / 2.0)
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

/// Plane A at `z = 0` with normal `+Z`, cone B (30-degree half angle, radius 4
/// at `(2, 3, 6)`, axis `+Z`, apex `(2, 3, 6 - 4 sqrt(3))`), sphere C, a second
/// cone D, and two cones with invalid records (E: sin 0, F: cos < 0).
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
        .insert_entity(plane_body(101, [0.0, 0.0, 0.0], [0.0, 0.0, 1.0]))
        .expect("plane A");
    builder
        .insert_entity(cone_body(100, [2.0, 3.0, 6.0], [0.0, 0.0, 1.0]))
        .expect("cone B");
    builder
        .insert_entity(sphere_body(102, [12.0, 0.0, 0.0], 2.0))
        .expect("sphere C");
    builder
        .insert_entity(cone_body(103, [7.0, 8.0, 9.0], [0.0, 0.0, 1.0]))
        .expect("cone D");
    builder
        .insert_entity(cone_body_with(
            104,
            [1.0, 1.0, 1.0],
            [0.0, 0.0, 1.0],
            4.0,
            0.0,
            1.0,
        ))
        .expect("degenerate cone E");
    builder
        .insert_entity(cone_body_with(
            105,
            [1.0, 1.0, 1.0],
            [0.0, 0.0, 1.0],
            4.0,
            0.6,
            -0.8,
        ))
        .expect("obtuse cone F");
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

/// The world apex, unit axis direction and half-angle sine/cosine of face 0's
/// cone. The apex is the reference-section origin moved back along the local
/// axis by `radius * cos / sin` and mapped by the placement.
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

/// The signed distance from the cone apex to the plane along the plane normal.
fn signed_apex_distance(apex: Point3, plane_anchor: Point3, plane_normal: Point3) -> f64 {
    dot(sub(apex, plane_anchor), plane_normal)
}

#[test]
fn plane_then_cone_tangent_rotates_the_cone_and_puts_its_apex_on_the_plane() {
    let mut controller = controller_with(database());
    let plane_before = body_placement(&controller, 101);
    let cone_before = body_placement(&controller, 100);
    let (apex_before, axis_before, sin_half, _) = cone_face(&controller, 100);
    assert!((sin_half - 0.5).abs() < 1e-9, "{sin_half}");
    assert!((axis_before.z - 1.0).abs() < 1e-9, "{axis_before:?}");
    let expected_apex_z = 6.0 - 4.0 * 3.0f64.sqrt();
    assert!(
        (apex_before.z - expected_apex_z).abs() < 1e-9,
        "the fixture apex sits at 6 - 4 sqrt(3): {apex_before:?}"
    );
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
    let (apex_after, axis_after, sin_after, _) = cone_face(&controller, 100);
    assert!((sin_after - 0.5).abs() < 1e-9, "{sin_after}");
    let signed = signed_apex_distance(apex_after, plane_anchor, plane_normal);
    assert!(
        signed.abs() < 1e-9,
        "the cone apex lands on the plane: {signed}"
    );
    let along = dot(plane_normal, axis_after);
    assert!(
        (along - 0.5).abs() < 1e-9,
        "dot(n, d) = +sin(half angle) on the current side: {along}"
    );
    assert!(
        length(sub(axis_after, axis_before)) > 1e-3,
        "the cone axis rotates away from the plane normal: {axis_after:?}"
    );
    assert_eq!(undo_depth(&controller), depth_before + 1, "one undo step");
    assert_same_placement(
        &plane_before,
        &body_placement(&controller, 101),
        "the first (plane) component stays put",
    );
    assert!(
        body_placement(&controller, 100) != cone_before,
        "the cone actually moves"
    );

    // Re-solving the settled pair writes nothing and dedupes.
    let again = tangent(&mut controller).expect("repeat tangent");
    assert_eq!(controller.session.assembly_mates.len(), 1);
    assert!(
        again.objects.is_empty(),
        "a settled plane/cone tangent writes nothing"
    );
    assert_eq!(undo_depth(&controller), depth_before + 1);
    let (settled_apex, settled_axis, _, _) = cone_face(&controller, 100);
    assert!(length(sub(settled_apex, apex_after)) < 1e-9);
    assert!(length(sub(settled_axis, axis_after)) < 1e-9);

    // Undo restores the pre-mate geometry; the session mate row stays.
    execute(&mut controller, CommandId::Undo, CommandPayload::None).expect("UNDO");
    let (undone_apex, undone_axis, _, _) = cone_face(&controller, 100);
    assert!(
        length(sub(undone_apex, apex_before)) < 1e-9,
        "undo restores the pre-mate apex: {undone_apex:?}"
    );
    assert!(
        length(sub(undone_axis, axis_before)) < 1e-9,
        "undo restores the pre-mate axis: {undone_axis:?}"
    );
    assert_eq!(
        controller.session.assembly_mates.len(),
        1,
        "the session mate row is not part of the undo record"
    );
}

#[test]
fn cone_then_plane_tangent_moves_the_plane_to_pass_through_the_apex() {
    let mut controller = controller_with(database());
    let cone_before = body_placement(&controller, 100);
    let plane_before = body_placement(&controller, 101);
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
    assert_eq!(undo_depth(&controller), depth_before + 1, "one undo step");

    let (apex, axis, sin_half, _) = cone_face(&controller, 100);
    assert!((sin_half - 0.5).abs() < 1e-9, "{sin_half}");
    let (plane_anchor, plane_normal) = plane_face(&controller, 101, 0);
    let along = dot(plane_normal, axis);
    assert!(
        (along - 0.5).abs() < 1e-9,
        "dot(n', d) = +sin(half angle) on the current side: {along}"
    );
    let signed = signed_apex_distance(apex, plane_anchor, plane_normal);
    assert!(
        signed.abs() < 1e-9,
        "the moved plane passes through the apex: {signed}"
    );
    assert_same_placement(
        &cone_before,
        &body_placement(&controller, 100),
        "the first (cone) component stays put",
    );
    assert!(
        body_placement(&controller, 101) != plane_before,
        "the plane actually moves"
    );

    // Re-solving the settled pair writes nothing.
    let again = tangent(&mut controller).expect("repeat tangent");
    assert_eq!(controller.session.assembly_mates.len(), 1);
    assert!(
        again.objects.is_empty(),
        "a settled cone/plane tangent writes nothing"
    );

    // Undo restores the plane placement.
    execute(&mut controller, CommandId::Undo, CommandPayload::None).expect("UNDO");
    let (undone_anchor, undone_normal) = plane_face(&controller, 101, 0);
    assert!(
        length(sub(undone_anchor, p(0.0, 0.0, 0.0))) < 1e-9
            && length(sub(undone_normal, p(0.0, 0.0, 1.0))) < 1e-9,
        "undo restores the pre-mate plane: {undone_anchor:?} {undone_normal:?}"
    );
    assert_same_placement(
        &plane_before,
        &body_placement(&controller, 101),
        "undo restores the pre-mate plane placement",
    );
}

#[test]
fn mateflip_moves_a_plane_cone_tangent_to_the_other_family_and_back() {
    for first_plane in [true, false] {
        let mut controller = controller_with(database());
        let refs: [(u128, Option<&str>); 2] = if first_plane {
            [(101, Some("brep:face:0/0")), (100, Some("brep:face:0/0"))]
        } else {
            [(100, Some("brep:face:0/0")), (101, Some("brep:face:0/0"))]
        };
        select(&mut controller, &refs);
        tangent(&mut controller).expect("tangent mate");
        let (plane_anchor, plane_normal) = plane_face(&controller, 101, 0);
        let (apex, axis, _sin_half, _) = cone_face(&controller, 100);
        let side_before = dot(plane_normal, axis);
        assert!((side_before - 0.5).abs() < 1e-9, "{side_before}");
        assert!(signed_apex_distance(apex, plane_anchor, plane_normal).abs() < 1e-9);
        let depth_after_tangent = undo_depth(&controller);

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
        let (flipped_anchor, flipped_normal) = plane_face(&controller, 101, 0);
        let (flipped_apex, flipped_axis, _, _) = cone_face(&controller, 100);
        let flipped_side = dot(flipped_normal, flipped_axis);
        assert!(
            (flipped_side + 0.5).abs() < 1e-9,
            "the flip mirrors dot(n, d) to -sin(half angle): {flipped_side}"
        );
        assert!(
            signed_apex_distance(flipped_apex, flipped_anchor, flipped_normal).abs() < 1e-9,
            "the apex stays on the plane after the flip"
        );
        assert_eq!(
            undo_depth(&controller),
            depth_after_tangent + 1,
            "one undo step per flip"
        );

        let back = mateflip(&mut controller).expect("MATFLIP back");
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
        let (back_anchor, back_normal) = plane_face(&controller, 101, 0);
        let (back_apex, back_axis, _, _) = cone_face(&controller, 100);
        let back_side = dot(back_normal, back_axis);
        assert!(
            (back_side - 0.5).abs() < 1e-9,
            "the second flip returns to the original family: {back_side}"
        );
        assert!(
            signed_apex_distance(back_apex, back_anchor, back_normal).abs() < 1e-9,
            "the apex stays on the plane after flipping back"
        );
        if first_plane {
            assert!(
                length(sub(back_axis, axis)) < 1e-9,
                "the cone returns to the same axis: {back_axis:?} vs {axis:?}"
            );
        } else {
            assert!(
                length(sub(back_normal, plane_normal)) < 1e-9,
                "the plane returns to the same normal: {back_normal:?} vs {plane_normal:?}"
            );
        }
    }
}

#[test]
fn a_flipped_plane_cone_tangent_survives_reopen_on_the_saved_family() {
    let mut controller = controller_with(database());
    select(
        &mut controller,
        &[(101, Some("brep:face:0/0")), (100, Some("brep:face:0/0"))],
    );
    tangent(&mut controller).expect("tangent mate");
    mateflip(&mut controller).expect("MATEFLIP");
    assert!(controller.session.assembly_mates[0].flipped);
    let (saved_anchor, saved_normal) = plane_face(&controller, 101, 0);
    let (saved_apex, saved_axis, sin_half, _) = cone_face(&controller, 100);
    let saved_side = dot(saved_normal, saved_axis);
    assert!((saved_side + 0.5).abs() < 1e-9, "{saved_side}");
    assert!(signed_apex_distance(saved_apex, saved_anchor, saved_normal).abs() < 1e-9);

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
            Some("tangent cone".into()),
        )
        .expect("install");
    assert_eq!(reopened.session.assembly_mates.len(), 1);
    assert!(reopened.session.assembly_mates[0].flipped);
    let (reopened_anchor, reopened_normal) = plane_face(&reopened, 101, 0);
    let (reopened_apex, reopened_axis, reopened_sin, _) = cone_face(&reopened, 100);
    assert!((reopened_sin - sin_half).abs() < 1e-9);
    let reopened_side = dot(reopened_normal, reopened_axis);
    assert!(
        (reopened_side + 0.5).abs() < 1e-9,
        "reopen solves on the saved flipped family: {reopened_side}"
    );
    assert!(
        signed_apex_distance(reopened_apex, reopened_anchor, reopened_normal).abs() < 1e-9,
        "reopen keeps the apex on the plane"
    );
    assert!(
        length(sub(reopened_apex, saved_apex)) < 1e-9
            && length(sub(reopened_axis, saved_axis)) < 1e-9,
        "reopen leaves the saved geometry in place"
    );

    // The reopened row resolves to the same plane/cone pair and re-solves as
    // a no-op on that family.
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
fn tangent_refuses_cone_pairs_without_a_valid_plane_pair_without_writing() {
    let mut controller = controller_with(database());
    let ids = [100u128, 101, 102, 103, 104, 105];
    let placements = |controller: &HostController| -> Vec<BodyPlacement> {
        ids.iter()
            .map(|id| body_placement(controller, *id))
            .collect()
    };
    let before = placements(&controller);
    let depth_before = undo_depth(&controller);
    let edge_key = "mesh:edge-vertices:0:1";
    #[allow(clippy::type_complexity)]
    let cases: [([(u128, Option<&str>); 2], &str); 5] = [
        (
            [(100, Some("brep:face:0/0")), (100, Some(edge_key))],
            "cone-edge",
        ),
        (
            [(100, Some(edge_key)), (100, Some("brep:face:0/0"))],
            "edge-cone",
        ),
        (
            [(101, Some("brep:face:0/0")), (104, Some("brep:face:0/0"))],
            "plane-degenerate-cone",
        ),
        (
            [(104, Some("brep:face:0/0")), (101, Some("brep:face:0/0"))],
            "degenerate-cone-plane",
        ),
        (
            [(101, Some("brep:face:0/0")), (105, Some("brep:face:0/0"))],
            "plane-obtuse-cone",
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
        for (index, id) in ids.iter().enumerate() {
            assert_same_placement(
                &before[index],
                &after[index],
                &format!("{label}: body {id} stays put"),
            );
        }
    }
}

/// Check a solved cone/cone tangent pair whose first reference is `first_id`
/// and moved second reference is `second_id`. Both fixture cones have a
/// 30-degree half angle and an axis of +Z, so the unflipped common tangent
/// plane has normal `n = (0, sqrt(3)/2, 0.5)` (the deterministic
/// perpendicular of +Z is +Y) and the first cone's contact ruling is
/// `r1 = (0, -0.5, sqrt(3)/2)`. The moved cone sits on the opposite side of
/// the plane, its apex lies on that ruling ahead of the fixed apex, and its
/// axis points along the ruling (`dot(r1, d2') = cos(half angle)`).
fn assert_cone_cone_tangent(controller: &HostController, first_id: u128, second_id: u128) {
    let (first_apex, first_axis, sin_first, cos_first) = cone_face(controller, first_id);
    let (second_apex, second_axis, sin_second, cos_second) = cone_face(controller, second_id);
    assert!((sin_first - 0.5).abs() < 1e-9 && (cos_first - 3.0f64.sqrt() / 2.0).abs() < 1e-9);
    assert!((sin_second - 0.5).abs() < 1e-9 && (cos_second - 3.0f64.sqrt() / 2.0).abs() < 1e-9);
    assert!(
        length(sub(first_axis, p(0.0, 0.0, 1.0))) < 1e-9,
        "the fixed cone axis stays +Z: {first_axis:?}"
    );

    let normal = p(0.0, 3.0f64.sqrt() / 2.0, 0.5);
    let ruling = p(0.0, -0.5, 3.0f64.sqrt() / 2.0);
    assert!((dot(normal, first_axis) - 0.5).abs() < 1e-9);
    assert!(
        (dot(normal, second_axis) + 0.5).abs() < 1e-9,
        "the moved cone sits on the opposite side of P: {second_axis:?}"
    );
    let offset = sub(second_apex, first_apex);
    assert!(
        dot(normal, offset).abs() < 1e-9,
        "both apexes sit in the common tangent plane: {offset:?}"
    );
    let t = dot(offset, ruling);
    assert!(
        t > 1e-9,
        "the moved apex is ahead on the positive ruling: {t}"
    );
    assert!(
        offset.x.abs() < 1e-9
            && (offset.y + 0.5 * t).abs() < 1e-9
            && (offset.z - 3.0f64.sqrt() / 2.0 * t).abs() < 1e-9,
        "the moved apex lies on the contact ruling: {offset:?} at t = {t}"
    );
    assert!(
        (dot(ruling, second_axis) - 3.0f64.sqrt() / 2.0).abs() < 1e-9,
        "the moved cone shares the positive ruling direction: {second_axis:?}"
    );
}

#[test]
fn cone_against_cone_tangent_creates_a_mate_in_either_order() {
    for (first_id, second_id) in [(100u128, 103u128), (103, 100)] {
        let mut controller = controller_with(database());
        let first_before = cone_face(&controller, first_id);
        let second_before = cone_face(&controller, second_id);
        let first_placement = body_placement(&controller, first_id);
        let second_placement = body_placement(&controller, second_id);
        let depth_before = undo_depth(&controller);

        select(
            &mut controller,
            &[
                (first_id, Some("brep:face:0/0")),
                (second_id, Some("brep:face:0/0")),
            ],
        );
        let outcome = tangent(&mut controller).expect("the cone/cone tangent mate is created");
        assert!(
            outcome
                .diagnostics
                .iter()
                .any(|diagnostic| diagnostic.code == "assembly.mate.applied"),
            "{:?}",
            outcome.diagnostics
        );
        assert_eq!(controller.session.assembly_mates.len(), 1);
        let mate = &controller.session.assembly_mates[0];
        assert_eq!(mate.kind, MateKind::Tangent);
        assert_eq!(mate.value, None);
        assert_eq!(
            mate.components,
            vec![EntityId(first_id), EntityId(second_id)]
        );
        assert!(!mate.flipped);
        assert_eq!(undo_depth(&controller), depth_before + 1, "one undo step");

        assert_same_placement(
            &first_placement,
            &body_placement(&controller, first_id),
            "the first cone stays put",
        );
        assert!(
            body_placement(&controller, second_id) != second_placement,
            "the second cone actually moves"
        );
        let first_after = cone_face(&controller, first_id);
        assert!(length(sub(first_after.0, first_before.0)) < 1e-9);
        assert!(length(sub(first_after.1, first_before.1)) < 1e-9);
        let second_after = cone_face(&controller, second_id);
        assert!(
            length(sub(second_after.0, second_before.0)) > 1e-6,
            "the second cone apex moves onto the common ruling"
        );
        assert!(
            length(sub(second_after.1, second_before.1)) > 1e-6,
            "the second cone axis rotates onto the common plane"
        );
        assert_cone_cone_tangent(&controller, first_id, second_id);

        // Re-solving the settled pair writes nothing and dedupes.
        select(
            &mut controller,
            &[
                (first_id, Some("brep:face:0/0")),
                (second_id, Some("brep:face:0/0")),
            ],
        );
        let again = tangent(&mut controller).expect("repeat cone/cone tangent");
        assert_eq!(controller.session.assembly_mates.len(), 1);
        assert!(
            again.objects.is_empty(),
            "a settled cone/cone tangent writes nothing"
        );
        assert_eq!(undo_depth(&controller), depth_before + 1);
        let settled = cone_face(&controller, second_id);
        assert!(length(sub(settled.0, second_after.0)) < 1e-9);
        assert!(length(sub(settled.1, second_after.1)) < 1e-9);

        // Undo restores the moved cone; the session mate row stays.
        execute(&mut controller, CommandId::Undo, CommandPayload::None).expect("UNDO");
        let undone = cone_face(&controller, second_id);
        assert!(
            length(sub(undone.0, second_before.0)) < 1e-9,
            "undo restores the pre-mate apex: {undone:?}"
        );
        assert!(
            length(sub(undone.1, second_before.1)) < 1e-9,
            "undo restores the pre-mate axis: {undone:?}"
        );
        assert_eq!(
            controller.session.assembly_mates.len(),
            1,
            "the session mate row is not part of the undo record"
        );
    }
}
