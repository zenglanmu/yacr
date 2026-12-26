//! `MATEFLIP` on angle, perpendicular and distance mates: the flipped solve
//! mirrors the second reference to the other side of the first (same angle,
//! same perpendicularity, same distance), toggles the session `flipped` flag
//! and commits one transaction / one undo step; a second flip mirrors back;
//! the flipped side survives snapshot reopen and steady-state re-solve; and a
//! mate with no flipped solution (0°/180° angle, zero distance, unresolvable
//! references, a sub-element distance) or a lock/symmetric/whole-component
//! coincident mate is refused before any write.

use std::sync::Arc;

use cad_app::host::HostController;
use cad_app::{
    AssemblyMate, AssemblyMateSpec, Command, CommandId, CommandOutcome, CommandPayload,
    PersistenceState, SelectionSet,
};
use cad_db::{BlockDefinition, DbEntity, DbObject, DrawingDatabase, DrawingDatabaseBuilder, Layer};
use cad_domain::assembly::MateKind;
use cad_domain::{
    BlockId, Body3d, BodyDisplay, BodyExact, BodyKind, BrepData, BrepFace, BrepPlacement,
    BrepShell, BrepSurface, CadError, Completeness, DatabaseId, EntityId, InstancePath, LayerId,
    Mesh, ObjectId, Point3, Precision, Revision, SelectionRef, SemanticGeometry, SpaceId,
    SubElementId, Transform3,
};

fn p(x: f64, y: f64, z: f64) -> Point3 {
    Point3 { x, y, z }
}

fn sub(a: Point3, b: Point3) -> Point3 {
    p(a.x - b.x, a.y - b.y, a.z - b.z)
}

fn cross(a: Point3, b: Point3) -> Point3 {
    p(
        a.y * b.z - a.z * b.y,
        a.z * b.x - a.x * b.z,
        a.x * b.y - a.y * b.x,
    )
}

fn dot(a: Point3, b: Point3) -> f64 {
    a.x * b.x + a.y * b.y + a.z * b.z
}

fn unit(v: Point3) -> Point3 {
    let len = v.x.hypot(v.y).hypot(v.z);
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

/// Two boxes at the origin: face 3 of both is the +X plane, so an angle or
/// perpendicular face mate between them starts from identical +X normals.
fn body_database() -> DrawingDatabase {
    database_with(vec![
        box_body(100, [0.0, 0.0, 0.0], 10.0),
        box_body(101, [0.0, 0.0, 0.0], 10.0),
    ])
}

fn member(id: u128, block: BlockId) -> DbEntity {
    DbEntity {
        object: DbObject {
            id: ObjectId(id),
            type_key: "AcDbLine".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(id),
        layer: LayerId(0),
        space: SpaceId::Block(block),
        geometry: SemanticGeometry::Line {
            start: p(0.0, 0.0, 0.0),
            end: p(2.0, 0.0, 0.0),
        },
        draw_order: id as i64,
    }
}

fn insert_at(id: u128, block: BlockId, at: [f64; 2]) -> DbEntity {
    DbEntity {
        object: DbObject {
            id: ObjectId(id),
            type_key: "AcDbBlockReference".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(id),
        layer: LayerId(0),
        space: SpaceId::Model,
        geometry: SemanticGeometry::Insert {
            block,
            transform: Transform3::translation(Point3 {
                x: at[0],
                y: at[1],
                z: 0.0,
            }),
            attributes: Vec::new(),
        },
        draw_order: id as i64,
    }
}

/// Two whole components: A at the origin and B at (5, 2), both with local X
/// along world X. The origin direction from A to B is (5, 2).
fn insert_database() -> DrawingDatabase {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .expect("layer");
    for (block, name, member_id) in [(BlockId(10), "COMP_A", 20), (BlockId(11), "COMP_B", 21)] {
        builder
            .insert_block(BlockDefinition {
                id: block,
                entities: vec![EntityId(member_id)],
                dynamic_visibility: None,
            })
            .expect("block");
        builder
            .set_block_metadata(block, name, Point3::default())
            .expect("metadata");
        builder
            .insert_entity(member(member_id, block))
            .expect("member");
    }
    builder
        .insert_entity(insert_at(30, BlockId(10), [0.0, 0.0]))
        .expect("insert A");
    builder
        .insert_entity(insert_at(31, BlockId(11), [5.0, 2.0]))
        .expect("insert B");
    builder.finish().expect("database")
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

fn select_components(controller: &mut HostController, ids: &[u128]) {
    let document = controller.document_id;
    controller.session.selection = SelectionSet::from_refs(ids.iter().map(|id| SelectionRef {
        document,
        entity: EntityId(*id),
        instance: InstancePath::default(),
        sub_element: None,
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

fn mate_spec(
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

fn x_axis(controller: &HostController, id: u128) -> Point3 {
    let drawing = controller.drawing().expect("drawing");
    let entity = drawing.entity(EntityId(id)).expect("insert");
    match &entity.geometry {
        SemanticGeometry::Insert { transform, .. } => Point3 {
            x: transform.matrix[0][0],
            y: transform.matrix[1][0],
            z: transform.matrix[2][0],
        },
        other => panic!("not an insert: {other:?}"),
    }
}

fn insertion(controller: &HostController, id: u128) -> Point3 {
    let drawing = controller.drawing().expect("drawing");
    let entity = drawing.entity(EntityId(id)).expect("insert");
    match &entity.geometry {
        SemanticGeometry::Insert { transform, .. } => Point3 {
            x: transform.matrix[0][3],
            y: transform.matrix[1][3],
            z: transform.matrix[2][3],
        },
        other => panic!("not an insert: {other:?}"),
    }
}

fn assert_normal(actual: Point3, expected: Point3, context: &str) {
    assert!(
        (actual.x - expected.x).abs() < 1e-9
            && (actual.y - expected.y).abs() < 1e-9
            && (actual.z - expected.z).abs() < 1e-9,
        "{context}: {actual:?} != {expected:?}"
    );
}

fn assert_point(actual: Point3, expected: Point3, context: &str) {
    assert!(
        (actual.x - expected.x).abs() < 1e-9
            && (actual.y - expected.y).abs() < 1e-9
            && (actual.z - expected.z).abs() < 1e-9,
        "{context}: {actual:?} != {expected:?}"
    );
}

fn applied_angle_diagnostic(outcome: &CommandOutcome, token: &str) -> bool {
    outcome.diagnostics.iter().any(|diagnostic| {
        diagnostic.code == "mateflip.applied"
            && diagnostic.message.contains(token)
            && diagnostic.message.contains("flipped=true")
    })
}

fn q60() -> Point3 {
    p(0.5, 0.0, 3.0_f64.sqrt() / 2.0)
}

#[test]
fn flipping_a_face_angle_mate_mirrors_the_second_normal_and_survives_reopen() {
    let mut controller = controller_with(body_database());
    select(
        &mut controller,
        &[(100, Some("brep:face:0/3")), (101, Some("brep:face:0/3"))],
    );
    mate_spec(&mut controller, MateKind::Angle, Some(60.0)).expect("MATE ANGLE 60");
    let (_, first_normal) = box_plane(&controller, 100, 3);
    assert_normal(first_normal, p(1.0, 0.0, 0.0), "first normal");
    let (anchor, normal) = box_plane(&controller, 101, 3);
    assert_normal(
        normal,
        q60(),
        "the initial 60 degree solve lands on one side",
    );
    let depth_before = undo_depth(&controller);

    let outcome = mateflip(&mut controller).expect("MATEFLIP");
    let (anchor_flipped, normal_flipped) = box_plane(&controller, 101, 3);
    assert_normal(
        normal_flipped,
        p(0.5, 0.0, -3.0_f64.sqrt() / 2.0),
        "the flip mirrors the normal to the other side at the same 60 degrees",
    );
    assert!(
        (dot(first_normal, normal_flipped).clamp(-1.0, 1.0).acos() - 60.0_f64.to_radians()).abs()
            < 1e-9,
        "the unsigned angle is unchanged"
    );
    assert!(
        dot(first_normal, normal_flipped) > 0.0,
        "the second normal is not reversed, only mirrored across the first reference"
    );
    assert_point(anchor_flipped, anchor, "the face anchor stays fixed");
    assert!(controller.session.assembly_mates[0].flipped);
    assert_eq!(
        undo_depth(&controller),
        depth_before + 1,
        "one transaction / one undo step"
    );
    assert!(
        applied_angle_diagnostic(&outcome, "angle"),
        "the diagnostic names the angle kind and flipped=true"
    );

    mateflip(&mut controller).expect("MATEFLIP back");
    let (_, normal_back) = box_plane(&controller, 101, 3);
    assert_normal(normal_back, q60(), "the second flip mirrors back");
    assert!(!controller.session.assembly_mates[0].flipped);

    // Flip once more and round-trip through a snapshot: the flag is persisted
    // and the reopened solve keeps the mirrored side.
    mateflip(&mut controller).expect("MATEFLIP again");
    let snapshot = controller.snapshot_document().expect("snapshot");
    let rows = snapshot
        .tables
        .get(cad_db::TableKind::Mates)
        .expect("mates table");
    assert_eq!(rows[0]["kind"], "angle");
    assert_eq!(rows[0]["flipped"], serde_json::json!(true));
    let mut reopened = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    reopened
        .install_snapshot(
            &snapshot,
            PersistenceState::untitled(),
            Some("flipped-angle".into()),
        )
        .expect("install");
    assert!(reopened.session.assembly_mates[0].flipped);
    let (_, reopened_normal) = box_plane(&reopened, 101, 3);
    assert_normal(
        reopened_normal,
        p(0.5, 0.0, -3.0_f64.sqrt() / 2.0),
        "reopen keeps the flipped side",
    );
}

#[test]
fn mateflip_undo_restores_an_angle_flip_geometry_but_keeps_the_flag() {
    let mut controller = controller_with(body_database());
    select(
        &mut controller,
        &[(100, Some("brep:face:0/3")), (101, Some("brep:face:0/3"))],
    );
    mate_spec(&mut controller, MateKind::Angle, Some(60.0)).expect("MATE ANGLE 60");
    mateflip(&mut controller).expect("MATEFLIP");
    let (_, flipped) = box_plane(&controller, 101, 3);
    assert!(flipped.z < -0.8, "{flipped:?}");

    execute(&mut controller, CommandId::Undo, CommandPayload::None).expect("UNDO");
    let (_, restored) = box_plane(&controller, 101, 3);
    assert_normal(restored, q60(), "undo restores the pre-flip geometry");
    assert!(
        controller.session.assembly_mates[0].flipped,
        "the session mate metadata is not part of the undo record"
    );
}

#[test]
fn flipping_a_face_perpendicular_mate_takes_the_other_ninety_degree_side() {
    let mut controller = controller_with(body_database());
    select(
        &mut controller,
        &[(100, Some("brep:face:0/3")), (101, Some("brep:face:0/3"))],
    );
    mate_spec(&mut controller, MateKind::Perpendicular, None).expect("MATE PERPENDICULAR");
    let (_, first_normal) = box_plane(&controller, 100, 3);
    let (anchor, normal) = box_plane(&controller, 101, 3);
    assert_normal(normal, p(0.0, 0.0, 1.0), "the initial perpendicular solve");
    assert!(
        dot(first_normal, normal).abs() < 1e-9,
        "still perpendicular"
    );

    let outcome = mateflip(&mut controller).expect("MATEFLIP");
    let (_, flipped) = box_plane(&controller, 101, 3);
    assert_normal(flipped, p(0.0, 0.0, -1.0), "the perpendicular flips sides");
    assert!(
        dot(first_normal, flipped).abs() < 1e-9,
        "the flipped normal is still strictly perpendicular"
    );
    assert!(controller.session.assembly_mates[0].flipped);
    assert!(applied_angle_diagnostic(&outcome, "perpendicular"));
    let (anchor_flipped, _) = box_plane(&controller, 101, 3);
    assert_point(anchor_flipped, anchor, "the face anchor stays fixed");

    mateflip(&mut controller).expect("MATEFLIP back");
    let (_, back) = box_plane(&controller, 101, 3);
    assert_normal(back, p(0.0, 0.0, 1.0), "the second perpendicular flip");
    assert!(!controller.session.assembly_mates[0].flipped);

    mateflip(&mut controller).expect("MATEFLIP third");
    let (_, third) = box_plane(&controller, 101, 3);
    assert_normal(third, p(0.0, 0.0, -1.0), "flipped once more");
    execute(&mut controller, CommandId::Undo, CommandPayload::None).expect("UNDO");
    let (_, after_undo) = box_plane(&controller, 101, 3);
    assert_normal(after_undo, p(0.0, 0.0, 1.0), "undo restores the pre-flip");
    assert!(controller.session.assembly_mates[0].flipped);
}

#[test]
fn flipping_an_origin_angle_mate_mirrors_the_local_x_axis() {
    let mut controller = controller_with(insert_database());
    select_components(&mut controller, &[30, 31]);
    mate_spec(&mut controller, MateKind::Angle, Some(45.0)).expect("MATE ANGLE 45");
    let expected = 45.0_f64.to_radians();
    let axis = x_axis(&controller, 31);
    assert_point(
        axis,
        p(expected.cos(), expected.sin(), 0.0),
        "the initial origin angle solve",
    );
    let at_before = insertion(&controller, 31);
    let depth_before = undo_depth(&controller);

    let outcome = mateflip(&mut controller).expect("MATEFLIP");
    let axis = x_axis(&controller, 31);
    assert_point(
        axis,
        p(expected.cos(), -expected.sin(), 0.0),
        "the flip mirrors local X to the other side at the same angle",
    );
    assert_point(
        insertion(&controller, 31),
        at_before,
        "the flip rotates about the insertion point",
    );
    assert!(controller.session.assembly_mates[0].flipped);
    assert_eq!(undo_depth(&controller), depth_before + 1);
    assert!(applied_angle_diagnostic(&outcome, "angle"));

    mateflip(&mut controller).expect("MATEFLIP back");
    let axis = x_axis(&controller, 31);
    assert_point(
        axis,
        p(expected.cos(), expected.sin(), 0.0),
        "the second flip mirrors back",
    );
    assert!(!controller.session.assembly_mates[0].flipped);
}

#[test]
fn flipping_an_origin_perpendicular_mate_mirrors_the_local_x_axis() {
    let mut controller = controller_with(insert_database());
    select_components(&mut controller, &[30, 31]);
    mate_spec(&mut controller, MateKind::Perpendicular, None).expect("MATE PERPENDICULAR");
    let axis = x_axis(&controller, 31);
    assert_point(
        axis,
        p(0.0, 1.0, 0.0),
        "the initial origin perpendicular solve",
    );
    let depth_before = undo_depth(&controller);

    let outcome = mateflip(&mut controller).expect("MATEFLIP");
    let axis = x_axis(&controller, 31);
    assert_point(axis, p(0.0, -1.0, 0.0), "the other perpendicular side");
    assert!(controller.session.assembly_mates[0].flipped);
    assert_eq!(undo_depth(&controller), depth_before + 1);
    assert!(applied_angle_diagnostic(&outcome, "perpendicular"));

    mateflip(&mut controller).expect("MATEFLIP back");
    let axis = x_axis(&controller, 31);
    assert_point(axis, p(0.0, 1.0, 0.0), "the second flip mirrors back");
    assert!(!controller.session.assembly_mates[0].flipped);

    mateflip(&mut controller).expect("MATEFLIP third");
    let axis = x_axis(&controller, 31);
    assert_point(axis, p(0.0, -1.0, 0.0), "flipped once more");
    execute(&mut controller, CommandId::Undo, CommandPayload::None).expect("UNDO");
    let axis = x_axis(&controller, 31);
    assert_point(axis, p(0.0, 1.0, 0.0), "undo restores the pre-flip");
    assert!(controller.session.assembly_mates[0].flipped);
}

#[test]
fn flipping_an_origin_distance_mate_moves_the_component_to_the_opposite_side() {
    let mut controller = controller_with(insert_database());
    select_components(&mut controller, &[30, 31]);
    mate_spec(&mut controller, MateKind::Distance, Some(5.0)).expect("MATE DISTANCE 5");
    let sqrt29 = 29.0_f64.sqrt();
    let expected = p(25.0 / sqrt29, 10.0 / sqrt29, 0.0);
    assert_point(
        insertion(&controller, 31),
        expected,
        "the initial distance solve keeps the A->B direction at 5 units",
    );
    let depth_before = undo_depth(&controller);

    let outcome = mateflip(&mut controller).expect("MATEFLIP");
    let at = insertion(&controller, 31);
    assert_point(
        at,
        p(-expected.x, -expected.y, 0.0),
        "the flip puts B on the opposite side of A at the same separation",
    );
    assert!((at.x.hypot(at.y) - 5.0).abs() < 1e-9, "{at:?}");
    assert!(controller.session.assembly_mates[0].flipped);
    assert_eq!(undo_depth(&controller), depth_before + 1);
    assert!(
        outcome.diagnostics.iter().any(|diagnostic| {
            diagnostic.code == "mateflip.applied"
                && diagnostic.message.contains("distance")
                && diagnostic.message.contains("flipped=true")
        }),
        "the diagnostic names the distance kind and flipped=true"
    );

    mateflip(&mut controller).expect("MATEFLIP back");
    assert_point(
        insertion(&controller, 31),
        expected,
        "the second flip returns to the original side",
    );
    assert!(!controller.session.assembly_mates[0].flipped);

    mateflip(&mut controller).expect("MATEFLIP third");
    assert_point(
        insertion(&controller, 31),
        p(-expected.x, -expected.y, 0.0),
        "flipped once more",
    );
    execute(&mut controller, CommandId::Undo, CommandPayload::None).expect("UNDO");
    assert_point(
        insertion(&controller, 31),
        expected,
        "undo restores the pre-flip geometry",
    );
    assert!(controller.session.assembly_mates[0].flipped);
}

#[test]
fn mateflip_refuses_degenerate_face_angle_flips_without_writing() {
    for degrees in [0.0_f64, 180.0] {
        let mut controller = controller_with(body_database());
        select(
            &mut controller,
            &[(100, Some("brep:face:0/3")), (101, Some("brep:face:0/3"))],
        );
        mate_spec(&mut controller, MateKind::Angle, Some(degrees))
            .unwrap_or_else(|error| panic!("MATE ANGLE {degrees}: {error}"));
        let (anchor_before, before) = box_plane(&controller, 101, 3);
        let depth_before = undo_depth(&controller);

        let error = mateflip(&mut controller).expect_err("no other side");
        assert!(
            matches!(
                error,
                CadError::InvalidInput(ref message)
                    if message.contains(
                        "mateflip.unsupported_reference: the last angle mate has no flipped solution"
                    )
            ),
            "{degrees}: {error}"
        );
        assert!(!controller.session.assembly_mates[0].flipped);
        assert_eq!(controller.session.assembly_mates.len(), 1);
        assert_eq!(undo_depth(&controller), depth_before, "zero writes");
        let (anchor_after, after) = box_plane(&controller, 101, 3);
        assert_normal(after, before, "the geometry is unchanged");
        assert_point(anchor_after, anchor_before, "the anchor is unchanged");
    }
}

#[test]
fn mateflip_refuses_degenerate_origin_angles_and_zero_distance_without_writing() {
    for (kind, value, token) in [
        (MateKind::Angle, Some(0.0), "angle"),
        (MateKind::Angle, Some(180.0), "angle"),
        (MateKind::Distance, Some(0.0), "distance"),
    ] {
        let mut controller = controller_with(insert_database());
        select_components(&mut controller, &[30, 31]);
        mate_spec(&mut controller, kind, value)
            .unwrap_or_else(|error| panic!("MATE {kind:?} {value:?}: {error}"));
        let at_before = insertion(&controller, 31);
        let axis_before = x_axis(&controller, 31);
        let depth_before = undo_depth(&controller);

        let error = mateflip(&mut controller).expect_err("no other side");
        let marker = format!(
            "mateflip.unsupported_reference: the last {token} mate has no flipped solution"
        );
        assert!(
            matches!(error, CadError::InvalidInput(ref message) if message.contains(&marker)),
            "{kind:?} {value:?}: {error}"
        );
        assert!(!controller.session.assembly_mates[0].flipped);
        assert_eq!(controller.session.assembly_mates.len(), 1);
        assert_eq!(undo_depth(&controller), depth_before, "zero writes");
        assert_point(
            insertion(&controller, 31),
            at_before,
            "the insertion is unchanged",
        );
        assert_point(
            x_axis(&controller, 31),
            axis_before,
            "the axis is unchanged",
        );
    }
}

#[test]
fn mateflip_refuses_unresolvable_angle_and_sub_element_distance_references() {
    // A face key that does not resolve on the second body.
    let mut controller = controller_with(body_database());
    controller.session.assembly_mates = vec![AssemblyMate {
        kind: MateKind::Angle,
        components: vec![EntityId(100), EntityId(101)],
        value: Some(60.0),
        sub_elements: vec![Some("brep:face:0/3".into()), Some("brep:face:0/9".into())],
        flipped: false,
    }];
    let (anchor_before, normal_before) = box_plane(&controller, 101, 3);
    let depth_before = undo_depth(&controller);
    let error = mateflip(&mut controller).expect_err("the face reference does not resolve");
    assert!(
        matches!(
            error,
            CadError::InvalidInput(ref message)
                if message.contains(
                    "mateflip.unsupported_reference: the last angle mate has no flipped solution"
                )
        ),
        "{error}"
    );
    assert!(!controller.session.assembly_mates[0].flipped);
    assert_eq!(undo_depth(&controller), depth_before);
    let (anchor_after, normal_after) = box_plane(&controller, 101, 3);
    assert_normal(normal_after, normal_before, "unchanged");
    assert_point(anchor_after, anchor_before, "unchanged");

    // A sub-element distance row whose face keys do not resolve on the
    // INSERT components has no flipped solution.
    let mut controller = controller_with(insert_database());
    controller.session.assembly_mates = vec![AssemblyMate {
        kind: MateKind::Distance,
        components: vec![EntityId(30), EntityId(31)],
        value: Some(5.0),
        sub_elements: vec![Some("brep:face:0/3".into()), Some("brep:face:0/3".into())],
        flipped: false,
    }];
    let at_before = insertion(&controller, 31);
    let depth_before = undo_depth(&controller);
    let error = mateflip(&mut controller).expect_err("the face keys do not resolve");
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
    assert_eq!(undo_depth(&controller), depth_before);
    assert_point(insertion(&controller, 31), at_before, "unchanged");
}

#[test]
fn lock_lock_rotation_origin_coincident_and_symmetric_still_refuse_a_flip_by_kind() {
    for (kind, value) in [
        (MateKind::Lock, None),
        (MateKind::LockRotation, None),
        (MateKind::Coincident, None),
    ] {
        let mut controller = controller_with(insert_database());
        select_components(&mut controller, &[30, 31]);
        mate_spec(&mut controller, kind, value)
            .unwrap_or_else(|error| panic!("MATE {kind:?}: {error}"));
        let depth_before = undo_depth(&controller);
        let error = mateflip(&mut controller).expect_err("no flip alignment");
        let marker = format!("mateflip.unsupported_kind: {}", kind.token());
        assert!(
            matches!(error, CadError::InvalidInput(ref message) if message.contains(&marker)),
            "{kind:?}: {error}"
        );
        assert!(!controller.session.assembly_mates[0].flipped);
        assert_eq!(undo_depth(&controller), depth_before, "zero writes");
    }

    let mut controller = controller_with(body_database());
    controller.session.assembly_mates = vec![AssemblyMate {
        kind: MateKind::Symmetric,
        components: vec![EntityId(100), EntityId(101), EntityId(102)],
        value: None,
        sub_elements: vec![
            Some("brep:face:0/3".into()),
            Some("brep:face:0/3".into()),
            Some("brep:face:0/3".into()),
        ],
        flipped: false,
    }];
    let error = mateflip(&mut controller).expect_err("symmetric has no flip");
    assert!(
        matches!(
            error,
            CadError::InvalidInput(ref message)
                if message.contains("mateflip.unsupported_kind: symmetric")
        ),
        "{error}"
    );
    assert!(!controller.session.assembly_mates[0].flipped);
}
