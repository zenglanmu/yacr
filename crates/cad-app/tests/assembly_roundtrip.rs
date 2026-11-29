//! Assembly slice contract: component INSERTs, component-origin mates
//! (coincident / distance / parallel), and the mate graph surviving a snapshot
//! save/install (with re-application).

use std::sync::Arc;

use cad_app::host::HostController;
use cad_app::{
    AssemblyMateSpec, Command, CommandId, CommandPayload, PersistenceState, SelectionSet,
};
use cad_db::{BlockDefinition, DbEntity, DbObject, DrawingDatabase, DrawingDatabaseBuilder, Layer};
use cad_domain::assembly::MateKind;
use cad_domain::{
    BlockId, DatabaseId, EntityId, InstancePath, LayerId, ObjectId, Point3, Revision, SelectionRef,
    SemanticGeometry, SpaceId, Transform3,
};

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
            start: Point3 {
                x: 0.0,
                y: 0.0,
                z: 0.0,
            },
            end: Point3 {
                x: 2.0,
                y: 0.0,
                z: 0.0,
            },
        },
        draw_order: id as i64,
    }
}

fn insert(id: u128, block: BlockId, at: [f64; 2]) -> DbEntity {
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

fn database() -> DrawingDatabase {
    database_with(false)
}

fn database_with(rotated_b: bool) -> DrawingDatabase {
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
    builder
        .insert_entity(insert(30, BlockId(10), [0.0, 0.0]))
        .expect("insert A");
    builder
        .insert_entity(if rotated_b {
            rotated_insert(31, BlockId(11), [5.0, 2.0], 30.0)
        } else {
            insert(31, BlockId(11), [5.0, 2.0])
        })
        .expect("insert B");
    builder
        .insert_entity(insert(32, BlockId(12), [2.0, 4.0]))
        .expect("insert C");
    builder.finish().expect("database")
}

fn selection(ids: &[u128]) -> SelectionSet {
    SelectionSet::from_refs(ids.iter().map(|id| SelectionRef {
        document: cad_domain::DocumentId(1),
        entity: EntityId(*id),
        instance: InstancePath::default(),
        sub_element: None,
    }))
}

fn mate_spec(controller: &mut HostController, kind: MateKind, value: Option<f64>) {
    let document = controller.document_id;
    let viewport = controller.viewport_id;
    controller
        .application
        .execute(
            &mut controller.session,
            Command {
                schema_version: 1,
                id: CommandId::Mate,
                document,
                viewport,
                payload: CommandPayload::Mate(AssemblyMateSpec { kind, value }),
            },
        )
        .expect("MATE");
}

fn mate(controller: &mut HostController) {
    mate_spec(controller, MateKind::Coincident, None);
}

fn rotated_insert(id: u128, block: BlockId, at: [f64; 2], degrees: f64) -> DbEntity {
    let (sin, cos) = degrees.to_radians().sin_cos();
    let mut transform = Transform3::translation(Point3 {
        x: at[0],
        y: at[1],
        z: 0.0,
    });
    transform.matrix[0][0] = cos;
    transform.matrix[0][1] = -sin;
    transform.matrix[1][0] = sin;
    transform.matrix[1][1] = cos;
    DbEntity {
        geometry: SemanticGeometry::Insert {
            block,
            transform,
            attributes: Vec::new(),
        },
        ..insert(id, block, at)
    }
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

#[test]
fn a_coincident_mate_moves_the_second_component_and_survives_install() {
    let mut source = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    let document = source.document_id;
    source
        .application
        .workspace
        .documents
        .get_mut(&document)
        .expect("document")
        .drawing = Arc::new(database());
    source.session.selection = selection(&[30, 31]);
    mate(&mut source);
    assert_eq!(source.session.assembly_mates.len(), 1);
    let moved = insertion(&source, 31);
    assert!(
        (moved.x).abs() < 1e-9 && (moved.y).abs() < 1e-9,
        "{moved:?}"
    );

    let snapshot = source.snapshot_document().expect("snapshot");
    let rows = snapshot
        .tables
        .get(cad_db::TableKind::Mates)
        .expect("mates table");
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0]["kind"], "coincident");
    assert_eq!(rows[0]["components"], serde_json::json!([30, 31]));

    let mut reopened = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    reopened
        .install_snapshot(
            &snapshot,
            PersistenceState::untitled(),
            Some("assembly".into()),
        )
        .expect("install");
    assert_eq!(reopened.session.assembly_mates.len(), 1);
    let moved = insertion(&reopened, 31);
    assert!(
        (moved.x).abs() < 1e-9 && (moved.y).abs() < 1e-9,
        "{moved:?}"
    );
}

#[test]
fn insert_component_resolves_a_named_block_or_the_first_block() {
    let mut controller = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    let document = controller.document_id;
    controller
        .application
        .workspace
        .documents
        .get_mut(&document)
        .expect("document")
        .drawing = Arc::new(database());
    let execute = |controller: &mut HostController, name: Option<&str>| {
        let document = controller.document_id;
        let viewport = controller.viewport_id;
        controller.application.execute(
            &mut controller.session,
            Command {
                schema_version: 1,
                id: CommandId::InsertComponent,
                document,
                viewport,
                payload: CommandPayload::InsertComponent(cad_app::AssemblyInsertComponent {
                    name: name.map(str::to_string),
                    insertion: Point3 {
                        x: 1.0,
                        y: 2.0,
                        z: 0.0,
                    },
                }),
            },
        )
    };
    execute(&mut controller, Some("COMP_B")).expect("named component");
    execute(&mut controller, None).expect("first component");
    let inserts = controller
        .drawing()
        .expect("drawing")
        .entities()
        .filter(|entity| matches!(entity.geometry, SemanticGeometry::Insert { .. }))
        .count();
    assert_eq!(
        inserts, 5,
        "three fixture inserts plus two component inserts"
    );
}

#[test]
fn a_mate_chain_re_solves_every_component_and_delmate_persists_the_removal() {
    let mut controller = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    let document = controller.document_id;
    controller
        .application
        .workspace
        .documents
        .get_mut(&document)
        .expect("document")
        .drawing = Arc::new(database());
    controller.session.selection = selection(&[30, 31]);
    mate(&mut controller);
    controller.session.selection = selection(&[31, 32]);
    mate(&mut controller);
    assert_eq!(controller.session.assembly_mates.len(), 2);
    for id in [31, 32] {
        let at = insertion(&controller, id);
        assert!((at.x).abs() < 1e-9 && (at.y).abs() < 1e-9, "{id}: {at:?}");
    }

    let snapshot = controller.snapshot_document().expect("snapshot");
    assert_eq!(
        snapshot
            .tables
            .get(cad_db::TableKind::Mates)
            .map_or(0, |rows| rows.len()),
        2
    );

    // Deleting one component's mates removes both rows that touch it.
    controller.session.selection = selection(&[31]);
    controller
        .application
        .execute(
            &mut controller.session,
            Command {
                schema_version: 1,
                id: CommandId::DelMate,
                document: controller.document_id,
                viewport: controller.viewport_id,
                payload: CommandPayload::None,
            },
        )
        .expect("DELMATE");
    assert!(controller.session.assembly_mates.is_empty());
    let snapshot = controller.snapshot_document().expect("snapshot");
    assert!(snapshot.tables.get(cad_db::TableKind::Mates).is_none());
    let mut reopened = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    reopened
        .install_snapshot(
            &snapshot,
            PersistenceState::untitled(),
            Some("no-mates".into()),
        )
        .expect("install");
    assert!(reopened.session.assembly_mates.is_empty());
}

#[test]
fn a_repeated_mate_is_not_duplicated_and_delmate_refuses_without_a_selection() {
    let mut controller = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    let document = controller.document_id;
    controller
        .application
        .workspace
        .documents
        .get_mut(&document)
        .expect("document")
        .drawing = Arc::new(database());
    controller.session.selection = selection(&[30, 31]);
    mate(&mut controller);
    mate(&mut controller);
    assert_eq!(
        controller.session.assembly_mates.len(),
        1,
        "same pair, one row"
    );
    controller.session.selection = selection(&[]);
    assert!(matches!(
        controller.application.execute(
            &mut controller.session,
            Command {
                schema_version: 1,
                id: CommandId::DelMate,
                document: controller.document_id,
                viewport: controller.viewport_id,
                payload: CommandPayload::None,
            },
        ),
        Err(cad_domain::CadError::InvalidInput(ref message))
            if message.contains("assembly.mate.selection_required")
    ));
}

#[test]
fn a_distance_mate_keeps_the_direction_at_the_requested_separation_and_persists() {
    let mut controller = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    let document = controller.document_id;
    controller
        .application
        .workspace
        .documents
        .get_mut(&document)
        .expect("document")
        .drawing = Arc::new(database());
    controller.session.selection = selection(&[30, 31]);
    mate_spec(&mut controller, MateKind::Distance, Some(10.0));
    assert_eq!(controller.session.assembly_mates.len(), 1);
    let at = insertion(&controller, 31);
    let length = 5.0f64.hypot(2.0);
    let unit = (5.0 / length, 2.0 / length);
    assert!((at.x - 10.0 * unit.0).abs() < 1e-9, "{at:?}");
    assert!((at.y - 10.0 * unit.1).abs() < 1e-9, "{at:?}");
    assert!((at.x.hypot(at.y) - 10.0).abs() < 1e-9, "{at:?}");

    let snapshot = controller.snapshot_document().expect("snapshot");
    let rows = snapshot
        .tables
        .get(cad_db::TableKind::Mates)
        .expect("mates table");
    assert_eq!(rows[0]["kind"], "distance");
    assert_eq!(rows[0]["value"], serde_json::json!(10.0));

    let mut reopened = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    reopened
        .install_snapshot(
            &snapshot,
            PersistenceState::untitled(),
            Some("distance".into()),
        )
        .expect("install");
    assert_eq!(reopened.session.assembly_mates.len(), 1);
    assert_eq!(reopened.session.assembly_mates[0].value, Some(10.0));
    let at = insertion(&reopened, 31);
    assert!((at.x.hypot(at.y) - 10.0).abs() < 1e-9, "{at:?}");
}

#[test]
fn a_parallel_mate_copies_the_first_components_x_axis_and_persists() {
    let mut controller = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    let document = controller.document_id;
    controller
        .application
        .workspace
        .documents
        .get_mut(&document)
        .expect("document")
        .drawing = Arc::new(database_with(true));
    assert!(
        (x_axis(&controller, 31).y).abs() > 0.1,
        "fixture starts rotated"
    );
    controller.session.selection = selection(&[30, 31]);
    mate_spec(&mut controller, MateKind::Parallel, None);
    let axis = x_axis(&controller, 31);
    assert!(
        (axis.x - 1.0).abs() < 1e-9 && axis.y.abs() < 1e-9,
        "{axis:?}"
    );
    assert!(
        (insertion(&controller, 31).x - 5.0).abs() < 1e-9,
        "parallel must not translate the component"
    );

    let snapshot = controller.snapshot_document().expect("snapshot");
    let rows = snapshot
        .tables
        .get(cad_db::TableKind::Mates)
        .expect("mates table");
    assert_eq!(rows[0]["kind"], "parallel");
    assert!(rows[0].get("value").is_none());
    let mut reopened = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    reopened
        .install_snapshot(
            &snapshot,
            PersistenceState::untitled(),
            Some("parallel".into()),
        )
        .expect("install");
    let axis = x_axis(&reopened, 31);
    assert!(
        (axis.x - 1.0).abs() < 1e-9 && axis.y.abs() < 1e-9,
        "{axis:?}"
    );
}

#[test]
fn distance_payload_validation_and_duplicate_dedupe() {
    let mut controller = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    let document = controller.document_id;
    controller
        .application
        .workspace
        .documents
        .get_mut(&document)
        .expect("document")
        .drawing = Arc::new(database());
    let execute = |controller: &mut HostController, value: Option<f64>| {
        let document = controller.document_id;
        let viewport = controller.viewport_id;
        controller.application.execute(
            &mut controller.session,
            Command {
                schema_version: 1,
                id: CommandId::Mate,
                document,
                viewport,
                payload: CommandPayload::Mate(AssemblyMateSpec {
                    kind: MateKind::Distance,
                    value,
                }),
            },
        )
    };
    controller.session.selection = selection(&[30, 31]);
    assert!(matches!(
        execute(&mut controller, None),
        Err(cad_domain::CadError::InvalidInput(ref message))
            if message.contains("assembly.mate.invalid_value")
    ));
    execute(&mut controller, Some(3.0)).expect("distance 3");
    execute(&mut controller, Some(3.0)).expect("same distance again");
    assert_eq!(controller.session.assembly_mates.len(), 1);
    execute(&mut controller, Some(4.0)).expect("a different distance is a new row");
    assert_eq!(controller.session.assembly_mates.len(), 2);
}
