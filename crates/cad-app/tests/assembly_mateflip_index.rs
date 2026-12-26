//! `MATEFLIP <index>`: flip one 1-based session mate by position (bare
//! `MATEFLIP` keeps flipping the last mate). The index is resolved against the
//! session mate order; the existing kind whitelist, pre-validation (an angle
//! with no other side, an equal-radius tangent), one-shot side moves, one
//! transaction / one undo step and the `flipped` flag semantics are unchanged.
//! An unknown index (`mateflip.unknown_mate`), a bad payload
//! (`mateflip.invalid_payload`) or a refused pre-check writes nothing.

use std::sync::Arc;

use cad_app::host::HostController;
use cad_app::{
    AssemblyMate, AssemblyMateSpec, Command, CommandId, CommandOutcome, CommandPayload,
    SelectionSet,
};
use cad_db::{BlockDefinition, DbEntity, DbObject, DrawingDatabase, DrawingDatabaseBuilder, Layer};
use cad_domain::assembly::MateKind;
use cad_domain::{
    BlockId, Body3d, BodyDisplay, BodyExact, BodyKind, BrepData, BrepFace, BrepShell, BrepSurface,
    CadError, Completeness, DatabaseId, EntityId, InstancePath, LayerId, Mesh, ObjectId, Point3,
    Precision, Revision, SelectionRef, SemanticGeometry, SpaceId, Transform3,
};

fn p(x: f64, y: f64, z: f64) -> Point3 {
    Point3 { x, y, z }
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

/// Three whole components A/B/C, each with local X along world X.
fn insert_database() -> DrawingDatabase {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .expect("layer");
    for (block, name, member_id) in [
        (BlockId(10), "COMP_A", 20),
        (BlockId(11), "COMP_B", 21),
        (BlockId(12), "COMP_C", 22),
    ] {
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
    for (id, block, at) in [
        (30, BlockId(10), [0.0, 0.0]),
        (31, BlockId(11), [5.0, 2.0]),
        (32, BlockId(12), [9.0, -3.0]),
    ] {
        builder
            .insert_entity(insert_at(id, block, at))
            .expect("insert");
    }
    builder.finish().expect("database")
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

/// One cylindrical face (face 0) along world Z; the display mesh is one
/// triangle so mesh-edge keys exist.
fn cylinder_body(id: u128, origin: [f64; 3], radius: f64) -> DbEntity {
    let o = p(origin[0], origin[1], origin[2]);
    let faces = vec![BrepFace {
        id: 0,
        surface: BrepSurface::Cylinder {
            origin: o,
            axis: p(0.0, 0.0, 1.0),
            ref_dir: p(1.0, 0.0, 0.0),
            radius,
        },
        reversed: false,
        loops: Vec::new(),
        tolerance: None,
        domain: None,
    }];
    body(
        id,
        faces,
        vec![o, p(o.x, o.y, o.z + 10.0), p(o.x + 5.0, o.y, o.z)],
        vec![[0, 1, 2]],
    )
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

fn mateflip_index(controller: &mut HostController, index: u32) -> Result<CommandOutcome, CadError> {
    execute(
        controller,
        CommandId::MateFlip,
        CommandPayload::MateFlip(index),
    )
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

fn x_axis(controller: &HostController, id: u128) -> Point3 {
    let drawing = controller.drawing().expect("drawing");
    let entity = drawing.entity(EntityId(id)).expect("component");
    let SemanticGeometry::Insert { transform, .. } = &entity.geometry else {
        panic!("not an insert");
    };
    p(
        transform.matrix[0][0],
        transform.matrix[1][0],
        transform.matrix[2][0],
    )
}

fn assert_axis(controller: &HostController, id: u128, degrees: f64) {
    let axis = x_axis(controller, id);
    let (sin, cos) = degrees.to_radians().sin_cos();
    assert!(
        (axis.x - cos).abs() < 1e-9 && (axis.y - sin).abs() < 1e-9 && axis.z.abs() < 1e-9,
        "component {id}: expected local X at {degrees} degrees, got {axis:?}"
    );
}

fn applied_message(outcome: &CommandOutcome) -> &str {
    outcome
        .diagnostics
        .iter()
        .find(|diagnostic| diagnostic.code == "mateflip.applied")
        .map(|diagnostic| diagnostic.message.as_str())
        .expect("mateflip.applied")
}

/// Two origin angle mates: mate 1 is A-B (45°), mate 2 is A-C (60°).
fn two_mate_controller() -> HostController {
    let mut controller = controller_with(insert_database());
    select_components(&mut controller, &[30, 31]);
    mate_spec(&mut controller, MateKind::Angle, Some(45.0)).expect("MATE ANGLE 45");
    select_components(&mut controller, &[30, 32]);
    mate_spec(&mut controller, MateKind::Angle, Some(60.0)).expect("MATE ANGLE 60");
    assert_eq!(controller.session.assembly_mates.len(), 2);
    controller
}

#[test]
fn mateflip_index_flips_the_named_mate_and_bare_flips_the_last() {
    let mut controller = two_mate_controller();
    assert_axis(&controller, 31, 45.0);
    assert_axis(&controller, 32, 60.0);
    let depth = undo_depth(&controller);

    let outcome = mateflip_index(&mut controller, 1).expect("MATEFLIP 1");
    assert_axis(&controller, 31, -45.0);
    assert_axis(&controller, 32, 60.0);
    assert!(controller.session.assembly_mates[0].flipped);
    assert!(!controller.session.assembly_mates[1].flipped);
    assert_eq!(undo_depth(&controller), depth + 1);
    let message = applied_message(&outcome);
    assert!(message.contains("mate 1 of 2"), "{message}");
    assert!(message.contains("angle"), "{message}");
    assert!(message.contains("flipped=true"), "{message}");
    assert!(message.contains("(2 session mate(s))"), "{message}");

    let outcome = mateflip_index(&mut controller, 2).expect("MATEFLIP 2");
    assert_axis(&controller, 31, -45.0);
    assert_axis(&controller, 32, -60.0);
    assert!(controller.session.assembly_mates[0].flipped);
    assert!(controller.session.assembly_mates[1].flipped);
    assert_eq!(undo_depth(&controller), depth + 2);
    let message = applied_message(&outcome);
    assert!(message.contains("mate 2 of 2"), "{message}");
    assert!(message.contains("flipped=true"), "{message}");

    let outcome = mateflip(&mut controller).expect("bare MATEFLIP");
    assert_axis(&controller, 31, -45.0);
    assert_axis(&controller, 32, 60.0);
    assert!(controller.session.assembly_mates[0].flipped);
    assert!(!controller.session.assembly_mates[1].flipped);
    assert_eq!(undo_depth(&controller), depth + 3);
    let message = applied_message(&outcome);
    assert!(message.contains("set the last mate"), "{message}");
    assert!(message.contains("flipped=false"), "{message}");
}

#[test]
fn mateflip_index_rejects_zero_out_of_range_and_wrong_payloads_without_writing() {
    let mut controller = two_mate_controller();
    let depth = undo_depth(&controller);
    for (payload, code) in [
        (
            CommandPayload::MateFlip(99),
            "mateflip.unknown_mate: MATEFLIP has no mate 99 (the session has 2 mate(s))",
        ),
        (
            CommandPayload::MateFlip(0),
            "mateflip.unknown_mate: MATEFLIP has no mate 0 (the session has 2 mate(s))",
        ),
    ] {
        let error =
            execute(&mut controller, CommandId::MateFlip, payload).expect_err("unknown mate index");
        assert!(
            matches!(error, CadError::InvalidInput(ref message) if message.as_str() == code),
            "{error}"
        );
    }
    let error = execute(
        &mut controller,
        CommandId::MateFlip,
        CommandPayload::Mate(AssemblyMateSpec {
            kind: MateKind::Parallel,
            value: None,
        }),
    )
    .expect_err("a non-index payload is refused");
    assert!(
        matches!(error, CadError::InvalidInput(ref message) if message.contains("mateflip.invalid_payload")),
        "{error}"
    );
    assert_eq!(undo_depth(&controller), depth);
    assert_axis(&controller, 31, 45.0);
    assert_axis(&controller, 32, 60.0);
    assert!(controller
        .session
        .assembly_mates
        .iter()
        .all(|mate| !mate.flipped));
}

#[test]
fn mateflip_without_mates_keeps_the_bare_and_indexed_refusals() {
    let mut blank = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    let error = mateflip(&mut blank).expect_err("no mates");
    assert!(
        matches!(error, CadError::InvalidInput(ref message) if message.contains("mateflip.no_mate")),
        "{error}"
    );
    let error = mateflip_index(&mut blank, 1).expect_err("no mate 1");
    assert!(
        matches!(error, CadError::InvalidInput(ref message) if message.contains(
            "mateflip.unknown_mate: MATEFLIP has no mate 1 (the session has 0 mate(s))"
        )),
        "{error}"
    );
    assert_eq!(undo_depth(&blank), 0);
}

#[test]
fn mateflip_index_refuses_an_unflippable_first_mate_without_writing() {
    let mut controller = controller_with(insert_database());
    select_components(&mut controller, &[30, 31]);
    mate_spec(&mut controller, MateKind::Lock, None).expect("MATE LOCK");
    select_components(&mut controller, &[30, 32]);
    mate_spec(&mut controller, MateKind::Angle, Some(60.0)).expect("MATE ANGLE 60");
    assert_eq!(controller.session.assembly_mates.len(), 2);
    assert_eq!(controller.session.assembly_mates[0].kind, MateKind::Lock);
    assert_axis(&controller, 32, 60.0);
    let depth = undo_depth(&controller);

    let error = mateflip_index(&mut controller, 1).expect_err("a lock has no flip alignment");
    assert!(
        matches!(error, CadError::InvalidInput(ref message) if message.contains("mateflip.unsupported_kind: lock")),
        "{error}"
    );
    assert_eq!(undo_depth(&controller), depth);
    assert_axis(&controller, 32, 60.0);
    assert!(controller
        .session
        .assembly_mates
        .iter()
        .all(|mate| !mate.flipped));
}

#[test]
fn mateflip_index_precheck_refuses_a_degenerate_angle_without_writing() {
    let mut controller = controller_with(insert_database());
    select_components(&mut controller, &[30, 31]);
    mate_spec(&mut controller, MateKind::Angle, Some(0.0)).expect("MATE ANGLE 0");
    select_components(&mut controller, &[30, 32]);
    mate_spec(&mut controller, MateKind::Angle, Some(60.0)).expect("MATE ANGLE 60");
    assert_eq!(controller.session.assembly_mates.len(), 2);
    let depth = undo_depth(&controller);

    let error = mateflip_index(&mut controller, 1).expect_err("0 degrees has no other side");
    assert!(
        matches!(error, CadError::InvalidInput(ref message) if message.contains("mateflip.unsupported_reference")),
        "{error}"
    );
    assert_eq!(undo_depth(&controller), depth);
    assert_axis(&controller, 31, 0.0);
    assert_axis(&controller, 32, 60.0);
    assert!(controller
        .session
        .assembly_mates
        .iter()
        .all(|mate| !mate.flipped));
}

#[test]
fn mateflip_index_precheck_refuses_an_equal_radius_tangent_without_writing() {
    let mut controller = controller_with(database_with(vec![
        cylinder_body(100, [0.0, 0.0, 0.0], 1.0),
        cylinder_body(101, [4.0, 0.0, 0.0], 1.0),
    ]));
    controller.session.assembly_mates = vec![
        AssemblyMate {
            kind: MateKind::Tangent,
            components: vec![EntityId(100), EntityId(101)],
            value: None,
            sub_elements: vec![Some("brep:face:0/0".into()), Some("brep:face:0/0".into())],
            flipped: false,
        },
        AssemblyMate {
            kind: MateKind::Lock,
            components: vec![EntityId(100), EntityId(101)],
            value: None,
            sub_elements: Vec::new(),
            flipped: false,
        },
    ];
    let depth = undo_depth(&controller);

    let error =
        mateflip_index(&mut controller, 1).expect_err("equal radii have no internal tangency");
    assert!(
        matches!(error, CadError::InvalidInput(ref message) if message.contains("mateflip.tangent_unsupported")),
        "{error}"
    );
    assert_eq!(undo_depth(&controller), depth);
    assert!(controller
        .session
        .assembly_mates
        .iter()
        .all(|mate| !mate.flipped));
}
