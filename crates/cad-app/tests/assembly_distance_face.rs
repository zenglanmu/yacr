//! Distance mates between two planar B-rep faces: the second face's normal is
//! aligned opposite the first face's normal and the second component is moved
//! along the first normal so the signed face-to-face separation is the value on
//! the side it currently is. `MATEFLIP` moves the second component to the
//! other side once and keeps the row's toggled flag; the steady-state solver
//! keeps the current side on reopen and on later solves. A zero distance has
//! no side and refuses `MATEFLIP`; mixed edge/axis references (a planar face
//! with a parallel linear edge has its own coverage in
//! `assembly_distance_face_edge`, and the edge/edge pair in
//! `assembly_distance_edge`), a non-parallel face/edge pair, a third
//! sub-element and a negative value are refused by name without writing.
//! Whole-component `MATE DISTANCE` is unchanged.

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
type DistanceRefsCase<'a> = ([(u128, Option<&'a str>); 2], &'a str);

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

/// Plane A (component 100, `z = 0`, normal `+Z`), plane B (component 101,
/// `z = 10`, normal `+Z`) and cylinder C (component 102) for the refused
/// non-face references.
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
        .expect("plane A");
    builder
        .insert_entity(plane_body(101, [0.0, 0.0, 10.0], [0.0, 0.0, 1.0]))
        .expect("plane B");
    builder
        .insert_entity(cylinder_body(102, [20.0, 0.0, 4.0], [0.0, 0.0, 1.0]))
        .expect("cylinder C");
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

/// The signed separation of the second face anchor from the first face anchor
/// along the first face normal.
fn signed_separation(first: (Point3, Point3), second: Point3) -> f64 {
    dot(sub(second, first.0), first.1)
}

#[test]
fn a_face_distance_mate_keeps_the_current_positive_side_and_undo_restores() {
    let mut controller = controller_with(database());
    let first_before = body_placement(&controller, 100);
    let second_before = body_placement(&controller, 101);
    let depth_before = undo_depth(&controller);

    select(
        &mut controller,
        &[(100, Some("brep:face:0/0")), (101, Some("brep:face:0/0"))],
    );
    let outcome = mate(&mut controller, MateKind::Distance, Some(5.0)).expect("MATE DISTANCE 5");
    assert!(outcome
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code == "assembly.mate.applied"));
    assert_eq!(controller.session.assembly_mates.len(), 1);
    let row = &controller.session.assembly_mates[0];
    assert_eq!(row.kind, MateKind::Distance);
    assert_eq!(row.value, Some(5.0));
    assert!(!row.flipped);
    assert_eq!(
        row.sub_elements,
        vec![
            Some("brep:face:0/0".to_string()),
            Some("brep:face:0/0".to_string())
        ]
    );

    let first = plane_face(&controller, 100, 0);
    let (second_anchor, second_normal) = plane_face(&controller, 101, 0);
    assert!(
        (second_normal.z + 1.0).abs() < 1e-9,
        "the second face normal is opposite the first: {second_normal:?}"
    );
    let signed = signed_separation(first, second_anchor);
    assert!(
        (signed - 5.0).abs() < 1e-9,
        "the signed separation is +5 on the current side: {signed}"
    );
    assert!(
        (second_anchor.z - 5.0).abs() < 1e-9,
        "the second face moves along the first normal only: {second_anchor:?}"
    );
    assert_eq!(undo_depth(&controller), depth_before + 1, "one undo step");
    assert_same_placement(
        &first_before,
        &body_placement(&controller, 100),
        "the first (face) component stays put",
    );
    let second_after = body_placement(&controller, 101);
    assert!(
        (second_before.0[2][2] - second_after.0[2][2]).abs() > 1e-9
            || (second_before.1.z - second_after.1.z).abs() > 1e-9,
        "the second component was reoriented and moved"
    );

    // A settled re-solve writes nothing and dedupes.
    let again = mate(&mut controller, MateKind::Distance, Some(5.0)).expect("repeat distance");
    assert_eq!(controller.session.assembly_mates.len(), 1);
    assert!(
        again.objects.is_empty(),
        "a settled face/face distance writes nothing"
    );
    assert_eq!(undo_depth(&controller), depth_before + 1);

    // Undo restores the pre-mate geometry; the session mate row stays.
    execute(&mut controller, CommandId::Undo, CommandPayload::None).expect("UNDO");
    assert_same_placement(
        &second_before,
        &body_placement(&controller, 101),
        "undo restores the pre-mate second placement",
    );
    assert_same_placement(
        &first_before,
        &body_placement(&controller, 100),
        "the first component stays put after undo",
    );
    assert_eq!(
        controller.session.assembly_mates.len(),
        1,
        "the session mate row is not part of the undo record"
    );
}

#[test]
fn a_face_distance_mate_keeps_the_current_negative_side() {
    let mut controller = controller_with(database());
    translate_body(&mut controller, 101, p(0.0, 0.0, -20.0));
    let first_before = body_placement(&controller, 100);
    select(
        &mut controller,
        &[(100, Some("brep:face:0/0")), (101, Some("brep:face:0/0"))],
    );
    mate(&mut controller, MateKind::Distance, Some(5.0)).expect("MATE DISTANCE 5");

    let first = plane_face(&controller, 100, 0);
    let (second_anchor, second_normal) = plane_face(&controller, 101, 0);
    assert!(
        (second_normal.z + 1.0).abs() < 1e-9,
        "the second face normal is opposite the first: {second_normal:?}"
    );
    let signed = signed_separation(first, second_anchor);
    assert!(
        (signed + 5.0).abs() < 1e-9,
        "the signed separation is -5 on the current side: {signed}"
    );
    assert!(
        (second_anchor.z + 5.0).abs() < 1e-9,
        "the second face stays below the first plane: {second_anchor:?}"
    );
    assert_same_placement(
        &first_before,
        &body_placement(&controller, 100),
        "the first (face) component stays put",
    );
    assert_eq!(controller.session.assembly_mates.len(), 1);
}

#[test]
fn mateflip_moves_a_face_distance_mate_to_the_other_side_and_undo_keeps_the_flag() {
    let mut controller = controller_with(database());
    select(
        &mut controller,
        &[(100, Some("brep:face:0/0")), (101, Some("brep:face:0/0"))],
    );
    mate(&mut controller, MateKind::Distance, Some(5.0)).expect("MATE DISTANCE 5");
    let first = plane_face(&controller, 100, 0);
    let (before_anchor, _) = plane_face(&controller, 101, 0);
    let before_signed = signed_separation(first, before_anchor);
    assert!((before_signed - 5.0).abs() < 1e-9, "{before_signed}");
    let depth_before = undo_depth(&controller);

    let outcome = mateflip(&mut controller).expect("MATEFLIP");
    assert!(
        outcome.diagnostics.iter().any(|diagnostic| {
            diagnostic.code == "mateflip.applied"
                && diagnostic.message.contains("distance")
                && diagnostic.message.contains("flipped=true")
        }),
        "{:?}",
        outcome.diagnostics
    );
    assert_eq!(controller.session.assembly_mates.len(), 1);
    assert!(controller.session.assembly_mates[0].flipped);
    assert_eq!(undo_depth(&controller), depth_before + 1, "one undo step");
    let (flipped_anchor, flipped_normal) = plane_face(&controller, 101, 0);
    let flipped_signed = signed_separation(first, flipped_anchor);
    assert!(
        (flipped_signed + 5.0).abs() < 1e-9,
        "the flipped side is -5: {flipped_signed}"
    );
    assert!(
        (flipped_signed + before_signed).abs() < 1e-9,
        "the signed side reversed: {before_signed} -> {flipped_signed}"
    );
    assert!(
        (flipped_normal.z + 1.0).abs() < 1e-9,
        "the flipped face stays opposite the first: {flipped_normal:?}"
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
    let (back_anchor, _) = plane_face(&controller, 101, 0);
    let back_signed = signed_separation(first, back_anchor);
    assert!(
        (back_signed - before_signed).abs() < 1e-9,
        "the second flip returns to the original side: {back_signed}"
    );

    // A further flip moves to the far side; undo restores the pre-flip
    // geometry while the session mate keeps its toggled flag.
    mateflip(&mut controller).expect("third MATEFLIP");
    let (third_anchor, _) = plane_face(&controller, 101, 0);
    let third_signed = signed_separation(first, third_anchor);
    assert!((third_signed + 5.0).abs() < 1e-9, "{third_signed}");
    execute(&mut controller, CommandId::Undo, CommandPayload::None).expect("UNDO");
    let (undone_anchor, undone_normal) = plane_face(&controller, 101, 0);
    let undone_signed = signed_separation(first, undone_anchor);
    assert!(
        (undone_signed - before_signed).abs() < 1e-9,
        "undo restores the pre-flip side: {undone_signed}"
    );
    assert!((undone_normal.z + 1.0).abs() < 1e-9, "{undone_normal:?}");
    assert!(
        controller.session.assembly_mates[0].flipped,
        "the session mate metadata is not part of the undo record"
    );
}

#[test]
fn a_zero_face_distance_mate_rejects_mateflip_without_writing() {
    let mut controller = controller_with(database());
    select(
        &mut controller,
        &[(100, Some("brep:face:0/0")), (101, Some("brep:face:0/0"))],
    );
    mate(&mut controller, MateKind::Distance, Some(0.0)).expect("MATE DISTANCE 0");
    let first = plane_face(&controller, 100, 0);
    let (zero_anchor, zero_normal) = plane_face(&controller, 101, 0);
    let signed = signed_separation(first, zero_anchor);
    assert!(signed.abs() < 1e-9, "the faces are coplanar: {signed}");
    assert!(
        (zero_normal.z + 1.0).abs() < 1e-9,
        "the faces are anti-parallel: {zero_normal:?}"
    );
    let first_before = body_placement(&controller, 100);
    let second_before = body_placement(&controller, 101);
    let depth_before = undo_depth(&controller);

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
    assert_eq!(controller.session.assembly_mates.len(), 1);
    assert_eq!(undo_depth(&controller), depth_before, "zero writes");
    assert_same_placement(
        &first_before,
        &body_placement(&controller, 100),
        "the first component is unchanged",
    );
    assert_same_placement(
        &second_before,
        &body_placement(&controller, 101),
        "the second component is unchanged",
    );
}

#[test]
fn distance_refuses_mixed_edge_axis_sub_elements_without_writing() {
    let mut controller = controller_with(database());
    let bodies = [100u128, 101, 102];
    let placements = |controller: &HostController| -> Vec<BodyPlacement> {
        bodies
            .iter()
            .map(|id| body_placement(controller, *id))
            .collect()
    };
    let before = placements(&controller);
    let depth_before = undo_depth(&controller);
    let face = "brep:face:0/0";
    let edge = "mesh:edge-vertices:0:1";
    let cases: [DistanceRefsCase<'_>; 3] = [
        ([(101, Some(edge)), (102, Some(face))], "edge-axis"),
        ([(102, Some(face)), (101, Some(face))], "axis-face"),
        ([(100, Some(face)), (102, Some(face))], "face-axis"),
    ];
    for (refs, label) in cases {
        select(&mut controller, &refs);
        let error = mate(&mut controller, MateKind::Distance, Some(5.0)).expect_err(label);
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
fn distance_keeps_the_three_element_and_value_rejections() {
    let mut controller = controller_with(database());
    let bodies = [100u128, 101, 102];
    let before: Vec<BodyPlacement> = bodies
        .iter()
        .map(|id| body_placement(&controller, *id))
        .collect();
    let depth_before = undo_depth(&controller);

    select(
        &mut controller,
        &[
            (100, Some("brep:face:0/0")),
            (101, Some("brep:face:0/0")),
            (102, Some("brep:face:0/1")),
        ],
    );
    let error = mate(&mut controller, MateKind::Distance, Some(5.0)).expect_err("three elements");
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

    select(
        &mut controller,
        &[(100, Some("brep:face:0/0")), (101, Some("brep:face:0/0"))],
    );
    let error = mate(&mut controller, MateKind::Distance, Some(-5.0)).expect_err("negative value");
    assert!(
        matches!(
            error,
            CadError::InvalidInput(ref message)
                if message.contains("assembly.mate.invalid_value")
        ),
        "{error}"
    );
    assert!(controller.session.assembly_mates.is_empty());
    assert_eq!(undo_depth(&controller), depth_before);
    let after: Vec<BodyPlacement> = bodies
        .iter()
        .map(|id| body_placement(&controller, *id))
        .collect();
    for (index, id) in bodies.iter().enumerate() {
        assert_same_placement(
            &before[index],
            &after[index],
            &format!("body {id} is untouched"),
        );
    }
}

#[test]
fn a_flipped_face_distance_mate_survives_reopen_on_the_saved_side() {
    let mut controller = controller_with(database());
    select(
        &mut controller,
        &[(100, Some("brep:face:0/0")), (101, Some("brep:face:0/0"))],
    );
    mate(&mut controller, MateKind::Distance, Some(5.0)).expect("MATE DISTANCE 5");
    mateflip(&mut controller).expect("MATEFLIP");
    assert!(controller.session.assembly_mates[0].flipped);
    let saved_first = plane_face(&controller, 100, 0);
    let (saved_anchor, saved_normal) = plane_face(&controller, 101, 0);
    let saved_signed = signed_separation(saved_first, saved_anchor);
    assert!(
        (saved_signed + 5.0).abs() < 1e-9,
        "the fixture is flipped onto the negative side: {saved_signed}"
    );
    assert!((saved_normal.z + 1.0).abs() < 1e-9, "{saved_normal:?}");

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
            Some("distance face".into()),
        )
        .expect("install");
    assert_eq!(reopened.session.assembly_mates.len(), 1);
    assert!(reopened.session.assembly_mates[0].flipped);
    let reopened_first = plane_face(&reopened, 100, 0);
    let (reopened_anchor, reopened_normal) = plane_face(&reopened, 101, 0);
    let reopened_signed = signed_separation(reopened_first, reopened_anchor);
    assert!(
        (reopened_signed + 5.0).abs() < 1e-9,
        "reopen solves on the saved flipped side: {reopened_signed}"
    );
    assert!((reopened_signed - saved_signed).abs() < 1e-9);
    assert!(
        (reopened_normal.z + 1.0).abs() < 1e-9,
        "{reopened_normal:?}"
    );
    assert!(
        length(sub(reopened_anchor, saved_anchor)) < 1e-9,
        "reopen leaves the saved geometry in place"
    );

    // The reopened row resolves to two planar faces again and re-solves as a
    // no-op on the saved side.
    select(
        &mut reopened,
        &[(100, Some("brep:face:0/0")), (101, Some("brep:face:0/0"))],
    );
    let again =
        mate(&mut reopened, MateKind::Distance, Some(5.0)).expect("settled reopened distance");
    assert!(
        again.objects.is_empty(),
        "the reopened flipped face distance is already settled"
    );
    assert_eq!(reopened.session.assembly_mates.len(), 1);
    let (again_anchor, _) = plane_face(&reopened, 101, 0);
    let again_signed = signed_separation(reopened_first, again_anchor);
    assert!(
        (again_signed + 5.0).abs() < 1e-9,
        "the settled solve keeps the flipped side: {again_signed}"
    );
}
