//! Cross-sheet BOM roll-up: the aggregate table and its sources persist.

use std::sync::Arc;

use cad_app::host::HostController;
use cad_app::{Command, CommandId, CommandPayload, PersistenceState};
use cad_db::{BlockDefinition, DbEntity, DbObject, DrawingDatabaseBuilder, Layer};
use cad_domain::{
    BlockId, DatabaseId, EntityId, LayerId, ObjectId, Point3, Revision, SemanticGeometry, SpaceId,
};

fn line(id: u128, block: Option<BlockId>, a: [f64; 2], b: [f64; 2]) -> DbEntity {
    DbEntity {
        object: DbObject {
            id: ObjectId(id),
            type_key: "AcDbLine".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(id),
        layer: LayerId(0),
        space: block.map_or(SpaceId::Model, SpaceId::Block),
        geometry: SemanticGeometry::Line {
            start: Point3 {
                x: a[0],
                y: a[1],
                z: 0.0,
            },
            end: Point3 {
                x: b[0],
                y: b[1],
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
            transform: cad_domain::Transform3::translation(Point3 {
                x: at[0],
                y: at[1],
                z: 0.0,
            }),
            attributes: Vec::new(),
        },
        draw_order: id as i64,
    }
}

fn database() -> cad_db::DrawingDatabase {
    let mut b = DrawingDatabaseBuilder::new(DatabaseId(1));
    b.insert_layer(Layer {
        id: LayerId(0),
        name: "0".into(),
        visible: true,
    })
    .unwrap();
    b.insert_block(BlockDefinition {
        id: BlockId(10),
        entities: vec![EntityId(40)],
        dynamic_visibility: None,
    })
    .unwrap();
    b.set_block_metadata(BlockId(10), "PART_A", Point3::default())
        .unwrap();
    b.insert_entity(line(40, Some(BlockId(10)), [0.0, 0.0], [10.0, 0.0]))
        .unwrap();
    for entity in [
        line(1, None, [0.0, 0.0], [100.0, 0.0]),
        line(2, None, [100.0, 0.0], [100.0, 60.0]),
        line(3, None, [100.0, 60.0], [0.0, 60.0]),
        line(4, None, [0.0, 60.0], [0.0, 0.0]),
        insert(30, BlockId(10), [0.0, 0.0]),
        insert(31, BlockId(10), [40.0, 0.0]),
    ] {
        b.insert_entity(entity).unwrap();
    }
    b.finish().unwrap()
}

fn run(controller: &mut HostController, id: CommandId) {
    let document = controller.document_id;
    let viewport = controller.viewport_id;
    controller
        .application
        .execute(
            &mut controller.session,
            Command {
                schema_version: 1,
                id,
                document,
                viewport,
                payload: CommandPayload::None,
            },
        )
        .expect("drawing command");
}

fn run_payload(controller: &mut HostController, id: CommandId, payload: CommandPayload) {
    let document = controller.document_id;
    let viewport = controller.viewport_id;
    controller
        .application
        .execute(
            &mut controller.session,
            Command {
                schema_version: 1,
                id,
                document,
                viewport,
                payload,
            },
        )
        .expect("drawing command");
}

#[test]
fn a_bom_rollup_survives_save_and_reinstall_with_its_sources() {
    let mut source = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    let document = source.document_id;
    source
        .application
        .workspace
        .documents
        .get_mut(&document)
        .expect("document")
        .drawing = Arc::new(database());
    run(&mut source, CommandId::MakeDrawing);
    run(&mut source, CommandId::DrawBom);
    run(&mut source, CommandId::NewSheet);
    run(&mut source, CommandId::DrawBom);
    run(&mut source, CommandId::NewSheet);
    run(&mut source, CommandId::BomRollup);
    let snapshot = source.snapshot_document().expect("snapshot");
    assert_eq!(
        snapshot
            .tables
            .get(cad_db::TableKind::DrawingBom)
            .expect("normal rows")
            .len(),
        2,
        "one row per source sheet"
    );
    assert_eq!(
        snapshot
            .tables
            .get(cad_db::TableKind::BomRollup)
            .expect("roll-up rows")
            .len(),
        1
    );
    let mut reopened = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    reopened
        .install_snapshot(
            &snapshot,
            PersistenceState::untitled(),
            Some("rollup".into()),
        )
        .expect("install");
    assert_eq!(reopened.session.drawing_bom.len(), 3);
    let rollup = reopened
        .session
        .drawing_bom
        .iter()
        .find(|table| table.rollup)
        .expect("roll-up table");
    assert_eq!(rollup.sources.len(), 2);
    assert_eq!(rollup.rows.len(), 1);
    assert_eq!(rollup.rows[0].part, "PART_A");
    assert_eq!(rollup.rows[0].quantity, 4, "2 + 2");
    let texts: Vec<String> = reopened
        .drawing()
        .expect("drawing")
        .entities()
        .filter_map(|entity| match &entity.geometry {
            SemanticGeometry::Text { text, .. } => Some(text.clone()),
            _ => None,
        })
        .collect();
    assert!(texts.iter().any(|text| text == "4"));
}

#[test]
fn a_bom_rollup_persists_its_rolled_up_extra_column_values() {
    let mut source = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    let document = source.document_id;
    source
        .application
        .workspace
        .documents
        .get_mut(&document)
        .expect("document")
        .drawing = Arc::new(database());
    run(&mut source, CommandId::MakeDrawing);
    run_payload(
        &mut source,
        CommandId::BomColumn,
        CommandPayload::BomColumn(cad_app::BomColumnInput {
            action: "ADD".into(),
            key: "WEIGHT".into(),
            header: "WEIGHT".into(),
        }),
    );
    run(&mut source, CommandId::DrawBom);
    run_payload(
        &mut source,
        CommandId::BomSet,
        CommandPayload::BomSet(cad_app::BomSetInput {
            item: 1,
            field: "WEIGHT".into(),
            value: "2.5".into(),
        }),
    );
    run(&mut source, CommandId::NewSheet);
    run(&mut source, CommandId::DrawBom);
    run_payload(
        &mut source,
        CommandId::BomSet,
        CommandPayload::BomSet(cad_app::BomSetInput {
            item: 1,
            field: "WEIGHT".into(),
            value: "2.5".into(),
        }),
    );
    run(&mut source, CommandId::NewSheet);
    run_payload(
        &mut source,
        CommandId::BomDerived,
        CommandPayload::BomDerived(cad_app::BomDerivedInput {
            action: "ADD".into(),
            key: "TOTAL".into(),
            header: "TOTAL".into(),
            source: "WEIGHT".into(),
        }),
    );
    run(&mut source, CommandId::BomRollup);
    let snapshot = source.snapshot_document().expect("snapshot");
    let rows = snapshot
        .tables
        .get(cad_db::TableKind::BomRollup)
        .expect("roll-up rows");
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0]["rows"][0]["part"], "PART_A");
    assert_eq!(rows[0]["rows"][0]["quantity"], 4, "2 + 2");
    assert_eq!(
        rows[0]["rows"][0]["values"]["WEIGHT"], "2.5",
        "the agreed extra value is persisted on the roll-up row"
    );

    let mut reopened = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    reopened
        .install_snapshot(
            &snapshot,
            PersistenceState::untitled(),
            Some("rollup-values".into()),
        )
        .expect("install");
    let rollup = reopened
        .session
        .drawing_bom
        .iter()
        .find(|table| table.rollup)
        .expect("roll-up table");
    assert_eq!(
        rollup.rows[0].values.get("WEIGHT").map(String::as_str),
        Some("2.5")
    );
    let texts: Vec<String> = reopened
        .drawing()
        .expect("drawing")
        .entities()
        .filter_map(|entity| match &entity.geometry {
            SemanticGeometry::Text { text, .. } => Some(text.clone()),
            _ => None,
        })
        .collect();
    assert!(texts.iter().any(|text| text == "WEIGHT"));
    assert!(texts.iter().any(|text| text == "2.5"));
    assert!(texts.iter().any(|text| text == "TOTAL"));
    assert!(texts.iter().any(|text| text == "10.00"), "4 x 2.5");
}

#[test]
fn a_bom_rollup_persists_conflicting_extra_column_cells_as_blank() {
    let mut source = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    let document = source.document_id;
    source
        .application
        .workspace
        .documents
        .get_mut(&document)
        .expect("document")
        .drawing = Arc::new(database());
    run(&mut source, CommandId::MakeDrawing);
    run_payload(
        &mut source,
        CommandId::BomColumn,
        CommandPayload::BomColumn(cad_app::BomColumnInput {
            action: "ADD".into(),
            key: "WEIGHT".into(),
            header: "WEIGHT".into(),
        }),
    );
    run(&mut source, CommandId::DrawBom);
    run_payload(
        &mut source,
        CommandId::BomSet,
        CommandPayload::BomSet(cad_app::BomSetInput {
            item: 1,
            field: "WEIGHT".into(),
            value: "2.5".into(),
        }),
    );
    run(&mut source, CommandId::NewSheet);
    run(&mut source, CommandId::DrawBom);
    run_payload(
        &mut source,
        CommandId::BomSet,
        CommandPayload::BomSet(cad_app::BomSetInput {
            item: 1,
            field: "WEIGHT".into(),
            value: "3.0".into(),
        }),
    );
    run(&mut source, CommandId::NewSheet);
    run(&mut source, CommandId::BomRollup);
    let snapshot = source.snapshot_document().expect("snapshot");
    let rows = snapshot
        .tables
        .get(cad_db::TableKind::BomRollup)
        .expect("roll-up rows");
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0]["rows"][0]["part"], "PART_A");
    assert_eq!(rows[0]["rows"][0]["quantity"], 4, "2 + 2");
    assert!(
        rows[0]["rows"][0].get("values").is_none(),
        "a conflicting extra-column value is not persisted: {}",
        rows[0]
    );

    let mut reopened = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    reopened
        .install_snapshot(
            &snapshot,
            PersistenceState::untitled(),
            Some("rollup-conflict".into()),
        )
        .expect("install");
    let rollup = reopened
        .session
        .drawing_bom
        .iter()
        .find(|table| table.rollup)
        .expect("roll-up table");
    assert_eq!(rollup.rows.len(), 1);
    assert!(
        rollup.rows[0].values.is_empty(),
        "the reopened roll-up keeps the conflicted cell blank"
    );
    let rollup_sheet = rollup.sheet;
    let texts: Vec<String> = reopened
        .drawing()
        .expect("drawing")
        .entities()
        .filter(|entity| entity.space == SpaceId::Paper(rollup_sheet))
        .filter_map(|entity| match &entity.geometry {
            SemanticGeometry::Text { text, .. } => Some(text.clone()),
            _ => None,
        })
        .collect();
    assert!(texts.iter().any(|text| text == "WEIGHT"), "header only");
    assert!(!texts.iter().any(|text| text == "2.5"));
    assert!(!texts.iter().any(|text| text == "3.0"));
}
