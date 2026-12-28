//! `MATEFLIP` on tangent mates: a cylinder/plane tangent moves to the opposite
//! side of the plane at distance = radius (either selection order, axis stays
//! parallel, in-plane/axial slides stay free), two cylinders switch between
//! external `r1 + r2` and internal `|r1 - r2|` tangency on the same radial
//! side, the flipped flag persists and re-solves after reopen, undo restores
//! the geometry but keeps the session flag, and a tangent with no flipped
//! solution (a cone first against a cylinder second, equal-radius cylinders,
//! unresolvable or non-tangent references) is refused before any write; two
//! conical faces and a cylinder/cone pair (cylinder first) flip to a second
//! steady tangent-plane family.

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

/// A solid box with six planar faces (0:-Z, 1:+Z, 2:-Y, 3:+X, 4:+Y, 5:-X).
fn box_body(id: u128, origin: [f64; 3], size: f64) -> DbEntity {
    let o = origin;
    let corners = [
        p(o[0], o[1], o[2]),
        p(o[0] + size, o[1], o[2]),
        p(o[0] + size, o[1] + size, o[2]),
        p(o[0], o[1] + size, o[2]),
        p(o[0], o[1], o[2] + size),
        p(o[0] + size, o[1], o[2] + size),
        p(o[0] + size, o[1] + size, o[2] + size),
        p(o[0], o[1] + size, o[2] + size),
    ];
    let cycles: [&[usize]; 6] = [
        &[0, 3, 2, 1],
        &[4, 5, 6, 7],
        &[0, 1, 5, 4],
        &[1, 2, 6, 5],
        &[2, 3, 7, 6],
        &[3, 0, 4, 7],
    ];
    let faces = cycles
        .iter()
        .enumerate()
        .map(|(face, cycle)| {
            let first = corners[cycle[0]];
            let u_dir = unit(sub(corners[cycle[1]], first));
            let normal = unit(cross(
                sub(corners[cycle[1]], first),
                sub(corners[cycle[2]], first),
            ));
            planar_face(face as u32, first, normal, u_dir)
        })
        .collect();
    let mut triangles = Vec::new();
    for [a, b, c, d] in [
        [0, 3, 2, 1],
        [4, 5, 6, 7],
        [0, 1, 5, 4],
        [1, 2, 6, 5],
        [2, 3, 7, 6],
        [3, 0, 4, 7],
    ] {
        triangles.push([a, b, c]);
        triangles.push([a, c, d]);
    }
    body(id, faces, corners.to_vec(), triangles)
}

fn body(
    id: u128,
    faces: Vec<BrepFace>,
    vertices: Vec<Point3>,
    triangles: Vec<[u32; 3]>,
) -> DbEntity {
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
                    triangles,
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

/// One solid body whose face 0 is a cylinder along `axis` with `radius` and
/// face 1 is a plane; its display mesh is one triangle so mesh-edge keys exist.
fn cylinder_body(id: u128, origin: [f64; 3], axis: [f64; 3], radius: f64) -> DbEntity {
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
                radius,
            },
            reversed: false,
            loops: Vec::new(),
            tolerance: None,
            domain: None,
        },
        planar_face(1, o, u, unit(cross(ax, u))),
    ];
    let vertices = vec![o, add(o, scale(ax, 10.0)), add(o, scale(u, 5.0))];
    body(id, faces, vertices, vec![[0, 1, 2]])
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
    body(id, faces, vertices, vec![[0, 1, 2]])
}

fn database_with(entities: Vec<DbEntity>) -> DrawingDatabase {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .expect("layer");
    for entity in entities {
        builder.insert_entity(entity).expect("entity");
    }
    builder.finish().expect("database")
}

/// Cylinder A (radius 3), a box whose face 4 is the +Y plane, and cylinder C
/// (radius 1): the plane/cylinder and two-cylinder flip fixtures.
fn database() -> DrawingDatabase {
    database_with(vec![
        cylinder_body(100, [20.0, 0.0, 0.0], [0.0, 1.0, 1.0], 3.0),
        box_body(101, [0.0, 0.0, 0.0], 10.0),
        cylinder_body(110, [0.0, 20.0, 0.0], [1.0, 1.0, 0.0], 1.0),
    ])
}

/// Two cylinders with the same radius: external tangency is fine, the internal
/// (flipped) tangency degenerates to coaxial and is refused.
fn equal_radius_database() -> DrawingDatabase {
    database_with(vec![
        cylinder_body(100, [20.0, 0.0, 0.0], [0.0, 1.0, 1.0], 3.0),
        cylinder_body(110, [0.0, 20.0, 0.0], [1.0, 1.0, 0.0], 3.0),
    ])
}

/// Two cones (face 0 and planar face 1 each), a box and a cylinder for the
/// cone/cone and cylinder/cone flip fixtures and the cone/cylinder refusal.
fn cone_database() -> DrawingDatabase {
    database_with(vec![
        cone_body(100, [0.0, 0.0, 0.0], [0.0, 0.0, 1.0]),
        box_body(101, [0.0, 0.0, 0.0], 10.0),
        cylinder_body(102, [20.0, 8.0, 4.0], [0.0, 1.0, 0.0], 3.0),
        cone_body(103, [5.0, 0.0, 0.0], [0.0, 0.0, 1.0]),
    ])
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

/// The world anchor, unit axis and world radius of face 0's cylinder.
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

/// The world anchor and unit axis of face 0 (a cone face).
fn cone_axis(controller: &HostController, id: u128) -> (Point3, Point3) {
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
    let BrepSurface::Cone { origin, axis, .. } = &face.surface else {
        panic!("face 0 is not a cone");
    };
    let placement = brep.placement.unwrap_or_else(BrepPlacement::identity);
    (
        placement.apply(*origin),
        unit(placement.apply_direction(*axis)),
    )
}

/// The world anchor and unit normal of a planar box face.
fn box_plane(controller: &HostController, id: u128, face_id: u32) -> (Point3, Point3) {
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

/// The perpendicular separation between two parallel axes, measured from the
/// first anchor and projected off the first direction.
fn axis_separation(first_anchor: Point3, first_direction: Point3, second_anchor: Point3) -> Point3 {
    let separation = sub(second_anchor, first_anchor);
    let along = dot(separation, first_direction);
    sub(separation, scale(first_direction, along))
}

#[test]
fn a_plane_cylinder_tangent_flip_switches_sides_keeps_undo_geometry_and_the_flag() {
    let mut controller = controller_with(database());
    select(
        &mut controller,
        &[(101, Some("brep:face:0/4")), (100, Some("brep:face:0/0"))],
    );
    tangent(&mut controller).expect("tangent mate");
    let (plane_anchor, plane_normal) = box_plane(&controller, 101, 4);
    let (before_anchor, before_direction, radius) = cylinder_axis(&controller, 100);
    let before_signed = dot(sub(before_anchor, plane_anchor), plane_normal);
    assert!((before_signed + radius).abs() < 1e-9, "{before_signed}");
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
    let (flipped_anchor, flipped_direction, flipped_radius) = cylinder_axis(&controller, 100);
    assert!((flipped_radius - radius).abs() < 1e-9);
    let flipped_signed = dot(sub(flipped_anchor, plane_anchor), plane_normal);
    assert!(
        (flipped_signed - radius).abs() < 1e-9,
        "distance = radius on the opposite side: {flipped_signed}"
    );
    assert!(
        dot(flipped_direction, plane_normal).abs() < 1e-9,
        "the axis stays parallel to the plane: {flipped_direction:?}"
    );
    assert!(
        (flipped_direction.z - 1.0).abs() < 1e-9,
        "the axis direction is unchanged: {flipped_direction:?}"
    );
    assert_eq!(undo_depth(&controller), depth_before + 1, "one undo step");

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
    let (back_anchor, _, _) = cylinder_axis(&controller, 100);
    let back_signed = dot(sub(back_anchor, plane_anchor), plane_normal);
    assert!(
        (back_signed - before_signed).abs() < 1e-9,
        "the second flip returns to the original side: {back_signed}"
    );
    let (_, back_direction, _) = cylinder_axis(&controller, 100);
    assert!(
        length(sub(back_direction, before_direction)) < 1e-9,
        "the second flip keeps the original axis direction"
    );

    // A further flip moves back to the far side; undo restores the pre-flip
    // geometry while the session mate keeps its toggled flag.
    mateflip(&mut controller).expect("third MATEFLIP");
    let (third_anchor, _, _) = cylinder_axis(&controller, 100);
    let third_signed = dot(sub(third_anchor, plane_anchor), plane_normal);
    assert!((third_signed - radius).abs() < 1e-9, "{third_signed}");
    execute(&mut controller, CommandId::Undo, CommandPayload::None).expect("UNDO");
    let (undone_anchor, _, _) = cylinder_axis(&controller, 100);
    let undone_signed = dot(sub(undone_anchor, plane_anchor), plane_normal);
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
fn a_plane_cylinder_tangent_flip_switches_sides_in_either_order() {
    let orders: [[(u128, Option<&str>); 2]; 2] = [
        // plane first, cylinder second
        [(101, Some("brep:face:0/4")), (100, Some("brep:face:0/0"))],
        // cylinder first, plane second
        [(100, Some("brep:face:0/0")), (101, Some("brep:face:0/3"))],
    ];
    for refs in orders {
        let mut controller = controller_with(database());
        select(&mut controller, &refs);
        tangent(&mut controller).expect("tangent mate");
        let face = if refs[0].0 == 101 { 4 } else { 3 };
        let (plane_anchor, plane_normal) = box_plane(&controller, 101, face);
        let (axis_anchor, axis_direction, radius) = cylinder_axis(&controller, 100);
        let before_signed = dot(sub(axis_anchor, plane_anchor), plane_normal);
        assert!(
            (before_signed.abs() - radius).abs() < 1e-9,
            "{refs:?}: distance = radius on the current side: {before_signed}"
        );
        assert!(dot(axis_direction, plane_normal).abs() < 1e-9, "{refs:?}");

        mateflip(&mut controller).unwrap_or_else(|error| panic!("{refs:?}: {error}"));
        assert!(controller.session.assembly_mates[0].flipped, "{refs:?}");
        let (plane_anchor, plane_normal) = box_plane(&controller, 101, face);
        let (axis_anchor, axis_direction, flipped_radius) = cylinder_axis(&controller, 100);
        let flipped_signed = dot(sub(axis_anchor, plane_anchor), plane_normal);
        assert!(
            (flipped_radius - radius).abs() < 1e-9,
            "{refs:?}: scaled radius changed"
        );
        assert!(
            (flipped_signed.abs() - radius).abs() < 1e-9,
            "{refs:?}: the flipped side distance = radius: {flipped_signed}"
        );
        assert!(
            (flipped_signed + before_signed).abs() < 1e-9,
            "{refs:?}: the side reversed"
        );
        assert!(
            dot(axis_direction, plane_normal).abs() < 1e-9,
            "{refs:?}: the axis stays parallel to the plane"
        );

        mateflip(&mut controller).unwrap_or_else(|error| panic!("{refs:?}: {error}"));
        let (plane_anchor, plane_normal) = box_plane(&controller, 101, face);
        let (axis_anchor, _, _) = cylinder_axis(&controller, 100);
        let back_signed = dot(sub(axis_anchor, plane_anchor), plane_normal);
        assert!(
            (back_signed - before_signed).abs() < 1e-9,
            "{refs:?}: the second flip returns: {back_signed}"
        );
    }
}

#[test]
fn two_cylinders_flip_between_external_and_internal_and_reopen_keeps_internal() {
    let mut controller = controller_with(database());
    select(
        &mut controller,
        &[(100, Some("brep:face:0/0")), (110, Some("brep:face:0/0"))],
    );
    tangent(&mut controller).expect("tangent mate");
    let (first_anchor, first_direction, first_radius) = cylinder_axis(&controller, 100);
    let (second_anchor, second_direction, second_radius) = cylinder_axis(&controller, 110);
    assert!((first_radius - 3.0).abs() < 1e-9, "{first_radius}");
    assert!((second_radius - 1.0).abs() < 1e-9, "{second_radius}");
    let external = axis_separation(first_anchor, first_direction, second_anchor);
    assert!(
        (length(external) - (first_radius + second_radius)).abs() < 1e-9,
        "initial external distance = r1 + r2: {}",
        length(external)
    );
    let radial = unit(external);
    let along_before = dot(sub(second_anchor, first_anchor), first_direction);
    assert!((dot(second_direction, first_direction) - 1.0).abs() < 1e-9);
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
    assert!(controller.session.assembly_mates[0].flipped);
    let (second_anchor, second_direction, _) = cylinder_axis(&controller, 110);
    assert!((dot(second_direction, first_direction) - 1.0).abs() < 1e-9);
    let internal = axis_separation(first_anchor, first_direction, second_anchor);
    assert!(
        (length(internal) - (first_radius - second_radius).abs()).abs() < 1e-9,
        "internal distance = |r1 - r2|: {}",
        length(internal)
    );
    assert!(
        (dot(unit(internal), radial) - 1.0).abs() < 1e-9,
        "the radial side is kept: {:?} vs {radial:?}",
        unit(internal)
    );
    assert!(
        (dot(sub(second_anchor, first_anchor), first_direction) - along_before).abs() < 1e-9,
        "the axial slide is kept"
    );
    assert_eq!(undo_depth(&controller), depth_before + 1, "one undo step");

    // Save/reopen while the row is flipped: the flipped row persists and
    // re-solves to the internal radius difference on the same radial side.
    let (first_anchor_saved, first_direction_saved, _) = cylinder_axis(&controller, 100);
    let (second_anchor_saved, _, _) = cylinder_axis(&controller, 110);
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
            Some("tangent flip".into()),
        )
        .expect("install");
    assert_eq!(reopened.session.assembly_mates.len(), 1);
    assert!(reopened.session.assembly_mates[0].flipped);
    let (reopened_first_anchor, reopened_first_direction, _) = cylinder_axis(&reopened, 100);
    let (reopened_second_anchor, reopened_second_direction, _) = cylinder_axis(&reopened, 110);
    assert!(length(sub(reopened_first_anchor, first_anchor_saved)) < 1e-9);
    assert!(length(sub(reopened_first_direction, first_direction_saved)) < 1e-9);
    assert!(length(sub(reopened_second_anchor, second_anchor_saved)) < 1e-9);
    assert!((dot(reopened_second_direction, reopened_first_direction) - 1.0).abs() < 1e-9);
    let separation = axis_separation(
        reopened_first_anchor,
        reopened_first_direction,
        reopened_second_anchor,
    );
    assert!(
        (length(separation) - (first_radius - second_radius).abs()).abs() < 1e-9,
        "reopen keeps the internal tangency: {}",
        length(separation)
    );
    assert!((dot(unit(separation), radial) - 1.0).abs() < 1e-9);

    // Moving off the internal offset and reopening re-solves back to it.
    translate_body(&mut reopened, 110, scale(radial, 3.0));
    let (moved_anchor, _, _) = cylinder_axis(&reopened, 110);
    let moved = axis_separation(
        reopened_first_anchor,
        reopened_first_direction,
        moved_anchor,
    );
    assert!(
        (length(moved) - (first_radius - second_radius).abs()).abs() > 1e-6,
        "the moved cylinder is off internal tangency: {}",
        length(moved)
    );
    let snapshot = reopened.snapshot_document().expect("snapshot");
    let mut reopened_again = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    reopened_again
        .install_snapshot(
            &snapshot,
            PersistenceState::untitled(),
            Some("tangent flip moved".into()),
        )
        .expect("install");
    let (again_first_anchor, again_first_direction, _) = cylinder_axis(&reopened_again, 100);
    let (again_second_anchor, _, _) = cylinder_axis(&reopened_again, 110);
    let resolved = axis_separation(
        again_first_anchor,
        again_first_direction,
        again_second_anchor,
    );
    assert!(
        (length(resolved) - (first_radius - second_radius).abs()).abs() < 1e-9,
        "reopen re-solves to internal tangency: {}",
        length(resolved)
    );
    assert!((dot(unit(resolved), radial) - 1.0).abs() < 1e-9);

    // Back in the original controller: flip back to external, then flip once
    // more and undo: geometry returns to external while the toggled flag stays
    // in the session mate table.
    mateflip(&mut controller).expect("MATEFLIP back");
    assert!(!controller.session.assembly_mates[0].flipped);
    let (second_anchor, _, _) = cylinder_axis(&controller, 110);
    let external_again = axis_separation(first_anchor, first_direction, second_anchor);
    assert!(
        (length(external_again) - (first_radius + second_radius)).abs() < 1e-9,
        "the second flip returns to external: {}",
        length(external_again)
    );
    assert!((dot(unit(external_again), radial) - 1.0).abs() < 1e-9);

    mateflip(&mut controller).expect("third MATEFLIP");
    execute(&mut controller, CommandId::Undo, CommandPayload::None).expect("UNDO");
    let (second_anchor, _, _) = cylinder_axis(&controller, 110);
    let undone = axis_separation(first_anchor, first_direction, second_anchor);
    assert!(
        (length(undone) - (first_radius + second_radius)).abs() < 1e-9,
        "undo restores the pre-flip external geometry: {}",
        length(undone)
    );
    assert!(controller.session.assembly_mates[0].flipped);
}

#[test]
fn the_cylinder_flip_uses_the_radius_difference_in_the_reverse_order() {
    let mut controller = controller_with(database());
    select(
        &mut controller,
        &[(110, Some("brep:face:0/0")), (100, Some("brep:face:0/0"))],
    );
    tangent(&mut controller).expect("tangent mate");
    let (first_anchor, first_direction, first_radius) = cylinder_axis(&controller, 110);
    let (second_anchor, _, second_radius) = cylinder_axis(&controller, 100);
    let external = axis_separation(first_anchor, first_direction, second_anchor);
    assert!((first_radius - 1.0).abs() < 1e-9);
    assert!((second_radius - 3.0).abs() < 1e-9);
    assert!(
        (length(external) - 4.0).abs() < 1e-9,
        "{}",
        length(external)
    );
    let radial = unit(external);

    mateflip(&mut controller).expect("MATEFLIP");
    assert!(controller.session.assembly_mates[0].flipped);
    let (second_anchor, _, _) = cylinder_axis(&controller, 100);
    let internal = axis_separation(first_anchor, first_direction, second_anchor);
    assert!(
        (length(internal) - 2.0).abs() < 1e-9,
        "reverse order internal distance = |r1 - r2|: {}",
        length(internal)
    );
    assert!((dot(unit(internal), radial) - 1.0).abs() < 1e-9);

    mateflip(&mut controller).expect("MATEFLIP back");
    let (second_anchor, _, _) = cylinder_axis(&controller, 100);
    let external_again = axis_separation(first_anchor, first_direction, second_anchor);
    assert!((length(external_again) - 4.0).abs() < 1e-9);
}

#[test]
fn equal_radius_cylinders_refuse_the_internal_flip_without_writing() {
    let mut controller = controller_with(equal_radius_database());
    select(
        &mut controller,
        &[(100, Some("brep:face:0/0")), (110, Some("brep:face:0/0"))],
    );
    tangent(&mut controller).expect("tangent mate");
    let before_first = cylinder_axis(&controller, 100);
    let before_second = cylinder_axis(&controller, 110);
    let depth_before = undo_depth(&controller);

    let error = mateflip(&mut controller).expect_err("equal radii have no internal tangency");
    assert!(
        matches!(error, CadError::InvalidInput(ref message) if message.contains("mateflip.tangent_unsupported")),
        "{error}"
    );
    assert_eq!(controller.session.assembly_mates.len(), 1);
    assert!(!controller.session.assembly_mates[0].flipped);
    assert_eq!(undo_depth(&controller), depth_before);
    let after_first = cylinder_axis(&controller, 100);
    let after_second = cylinder_axis(&controller, 110);
    assert!(length(sub(after_first.0, before_first.0)) < 1e-9);
    assert!(length(sub(after_first.1, before_first.1)) < 1e-9);
    assert!(length(sub(after_second.0, before_second.0)) < 1e-9);
    assert!(length(sub(after_second.1, before_second.1)) < 1e-9);
}

#[test]
fn cone_against_a_cone_reference_flips_to_the_other_tangent_plane_family() {
    let mut controller = controller_with(cone_database());
    controller.session.assembly_mates = vec![AssemblyMate {
        kind: MateKind::Tangent,
        components: vec![EntityId(100), EntityId(103)],
        value: None,
        sub_elements: vec![Some("brep:face:0/0".into()), Some("brep:face:0/0".into())],
        flipped: false,
    }];
    let before_first = cone_axis(&controller, 100);
    let before_second = cone_axis(&controller, 103);
    let depth_before = undo_depth(&controller);

    let outcome = mateflip(&mut controller).expect("the second cone moves to the flipped family");
    assert!(
        outcome
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == "mateflip.applied"),
        "{:?}",
        outcome.diagnostics
    );
    assert_eq!(controller.session.assembly_mates.len(), 1);
    assert!(controller.session.assembly_mates[0].flipped);
    assert_eq!(undo_depth(&controller), depth_before + 1);

    // The first cone stays fixed. Both cones have half angle atan2(0.6, 0.8)
    // (sin 0.6, cos 0.8) and apexes (0, 0, -4) and (5, 0, -4). The flipped
    // family (s = -1) has n = (0, 0.8, -0.6), contact ruling
    // r = (0, 0.6, 0.8), target axis d2' = -s sin(theta2) n + cos(theta2) r
    // = (0, 0.96, 0.28), and the projection t = (A2 - A1) . r = 0 falls back
    // to t = 1, so A2' = A1 + r = (0, 0.6, -3.2). Face 0's reference-section
    // origin is apex + 4 * axis = (5, 0, 0), landing at A2' + 4 d2'
    // = (0, 4.44, -2.08).
    let after_first = cone_axis(&controller, 100);
    assert!(length(sub(after_first.0, before_first.0)) < 1e-9);
    assert!(length(sub(after_first.1, before_first.1)) < 1e-9);
    let after_second = cone_axis(&controller, 103);
    assert!(
        length(sub(after_second.0, p(0.0, 4.44, -2.08))) < 1e-9,
        "{:?}",
        after_second.0
    );
    assert!(
        length(sub(after_second.1, p(0.0, 0.96, 0.28))) < 1e-9,
        "{:?}",
        after_second.1
    );
    assert!(
        length(sub(after_second.0, before_second.0)) > 1e-6,
        "the second cone moved onto the common ruling"
    );
    assert!(
        length(sub(after_second.1, before_second.1)) > 1e-6,
        "the second cone axis rotated onto P's other side"
    );
}

#[test]
fn cone_against_a_cylinder_reference_refuses_the_flip_without_writing() {
    let mut controller = controller_with(cone_database());
    controller.session.assembly_mates = vec![AssemblyMate {
        kind: MateKind::Tangent,
        components: vec![EntityId(100), EntityId(102)],
        value: None,
        sub_elements: vec![Some("brep:face:0/0".into()), Some("brep:face:0/0".into())],
        flipped: false,
    }];
    let before_cone = cone_axis(&controller, 100);
    let before_cone_second = cone_axis(&controller, 103);
    let before_box = box_plane(&controller, 101, 4);
    let before_cylinder = cylinder_axis(&controller, 102);
    let depth_before = undo_depth(&controller);

    let error = mateflip(&mut controller).expect_err("cone first has no flipped solution");
    assert!(
        matches!(error, CadError::InvalidInput(ref message) if message.contains("mateflip.tangent_unsupported")),
        "{error}"
    );
    assert_eq!(controller.session.assembly_mates.len(), 1);
    assert!(!controller.session.assembly_mates[0].flipped);
    assert_eq!(undo_depth(&controller), depth_before);
    let after_cone = cone_axis(&controller, 100);
    let after_cone_second = cone_axis(&controller, 103);
    let after_box = box_plane(&controller, 101, 4);
    let after_cylinder = cylinder_axis(&controller, 102);
    assert!(length(sub(after_cone.0, before_cone.0)) < 1e-9);
    assert!(length(sub(after_cone.1, before_cone.1)) < 1e-9);
    assert!(length(sub(after_cone_second.0, before_cone_second.0)) < 1e-9);
    assert!(length(sub(after_cone_second.1, before_cone_second.1)) < 1e-9);
    assert!(length(sub(after_box.0, before_box.0)) < 1e-9);
    assert!(length(sub(after_box.1, before_box.1)) < 1e-9);
    assert!(length(sub(after_cylinder.0, before_cylinder.0)) < 1e-9);
    assert!(length(sub(after_cylinder.1, before_cylinder.1)) < 1e-9);
}

#[test]
fn cylinder_against_a_cone_reference_flips_to_the_fixed_perpendicular_plane() {
    // Cylinder face 102 first, cone face 100 second: the fixed perpendicular
    // n = perpendicular_to((0, 1, 0)) = (0, 0, -1) is the plane z = 1; the cone
    // axis rotates to (0, -0.8, -0.6), the apex moves to (0, 0, 1) and face 0's
    // origin (apex + 4 axis) lands at (0, -3.2, -1.4).
    let mut controller = controller_with(cone_database());
    controller.session.assembly_mates = vec![AssemblyMate {
        kind: MateKind::Tangent,
        components: vec![EntityId(102), EntityId(100)],
        value: None,
        sub_elements: vec![Some("brep:face:0/0".into()), Some("brep:face:0/0".into())],
        flipped: false,
    }];
    let before_cone_second = cone_axis(&controller, 103);
    let before_box = box_plane(&controller, 101, 4);
    let before_cylinder = cylinder_axis(&controller, 102);
    let depth_before = undo_depth(&controller);

    let outcome = mateflip(&mut controller).expect("cylinder first has a flipped solution");
    assert!(outcome
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code == "mateflip.applied"));
    assert_eq!(controller.session.assembly_mates.len(), 1);
    assert!(controller.session.assembly_mates[0].flipped);
    assert_eq!(undo_depth(&controller), depth_before + 1);

    let after_cylinder = cylinder_axis(&controller, 102);
    assert!(length(sub(after_cylinder.0, before_cylinder.0)) < 1e-9);
    assert!(length(sub(after_cylinder.1, before_cylinder.1)) < 1e-9);
    let after_cone = cone_axis(&controller, 100);
    assert!(
        length(sub(after_cone.0, p(0.0, -3.2, -1.4))) < 1e-9,
        "{:?}",
        after_cone.0
    );
    assert!(
        length(sub(after_cone.1, p(0.0, -0.8, -0.6))) < 1e-9,
        "{:?}",
        after_cone.1
    );
    let normal = p(0.0, 0.0, -1.0);
    let apex = p(0.0, 0.0, 1.0);
    assert!((dot(normal, sub(apex, p(20.0, 8.0, 4.0))) - 3.0).abs() < 1e-9);
    assert!((dot(normal, after_cone.1) - 0.6).abs() < 1e-9);
    assert!(dot(normal, sub(p(20.0, 8.0, 4.0), apex)) < 0.0);
    let after_cone_second = cone_axis(&controller, 103);
    assert!(length(sub(after_cone_second.0, before_cone_second.0)) < 1e-9);
    assert!(length(sub(after_cone_second.1, before_cone_second.1)) < 1e-9);
    let after_box = box_plane(&controller, 101, 4);
    assert!(length(sub(after_box.0, before_box.0)) < 1e-9);
    assert!(length(sub(after_box.1, before_box.1)) < 1e-9);
}
