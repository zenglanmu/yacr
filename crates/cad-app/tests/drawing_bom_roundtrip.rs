//! Drawing BOM persistence: the derived table is ordinary paper geometry and a
//! save/install keeps every header/cell row.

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
    for (block, name, member) in [(BlockId(10), "PART_A", 40u128), (BlockId(11), "PART_B", 41)] {
        b.insert_block(BlockDefinition {
            id: block,
            entities: vec![EntityId(member)],
            dynamic_visibility: None,
        })
        .unwrap();
        b.set_block_metadata(block, name, Point3::default())
            .unwrap();
        b.insert_entity(line(member, Some(block), [0.0, 0.0], [10.0, 0.0]))
            .unwrap();
    }
    for entity in [
        line(1, None, [0.0, 0.0], [100.0, 0.0]),
        line(2, None, [100.0, 0.0], [100.0, 60.0]),
        line(3, None, [100.0, 60.0], [0.0, 60.0]),
        line(4, None, [0.0, 60.0], [0.0, 0.0]),
        insert(30, BlockId(10), [0.0, 0.0]),
        insert(31, BlockId(10), [40.0, 0.0]),
        insert(32, BlockId(11), [80.0, 0.0]),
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

fn texts(controller: &HostController) -> Vec<String> {
    controller
        .drawing()
        .expect("drawing")
        .entities()
        .filter_map(|entity| match &entity.geometry {
            SemanticGeometry::Text { text, .. } => Some(text.clone()),
            _ => None,
        })
        .collect()
}

#[test]
fn a_drawing_bom_survives_save_and_reinstall() {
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
    let snapshot = source.snapshot_document().expect("snapshot");
    let mut reopened = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    reopened
        .install_snapshot(&snapshot, PersistenceState::untitled(), Some("bom".into()))
        .expect("install");
    let texts = texts(&reopened);
    for expected in ["ITEM", "PART", "QTY", "PART_A", "PART_B", "2", "1"] {
        assert!(
            texts.iter().any(|text| text == expected),
            "missing {expected:?} after reopen: {texts:?}"
        );
    }
}

#[test]
fn edited_bom_rows_survive_save_and_install() {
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
    for payload in [
        CommandPayload::BomSet(cad_app::BomSetInput {
            item: 1,
            field: "QTY".into(),
            value: "5".into(),
        }),
        CommandPayload::BomDelete(2),
    ] {
        let viewport = source.viewport_id;
        source
            .application
            .execute(
                &mut source.session,
                Command {
                    schema_version: 1,
                    id: match payload {
                        CommandPayload::BomSet(_) => CommandId::BomSet,
                        _ => CommandId::BomDelete,
                    },
                    document,
                    viewport,
                    payload,
                },
            )
            .expect("BOM edit");
    }
    let snapshot = source.snapshot_document().expect("snapshot");
    let rows = snapshot
        .tables
        .get(cad_db::TableKind::DrawingBom)
        .expect("bom table");
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0]["part"], "PART_A");
    assert_eq!(rows[0]["quantity"], 5);
    let mut reopened = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    reopened
        .install_snapshot(
            &snapshot,
            PersistenceState::untitled(),
            Some("bom-edit".into()),
        )
        .expect("install");
    let table = reopened
        .session
        .drawing_bom
        .first()
        .cloned()
        .expect("table");
    assert_eq!(table.rows[0].quantity, 5);
    assert_eq!(table.rows[0].part, "PART_A");
    let texts = texts(&reopened);
    assert!(texts.iter().any(|text| text == "5"));
    assert!(!texts.iter().any(|text| text == "PART_B"));
}

#[test]
fn a_bom_column_template_survives_save_and_reinstall() {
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
    let viewport = source.viewport_id;
    for payload in [
        CommandPayload::BomTemplate(cad_app::BomTemplateInput {
            field: "HEADER".into(),
            slot: Some("PART".into()),
            value: "PART NAME".into(),
        }),
        CommandPayload::BomTemplate(cad_app::BomTemplateInput {
            field: "WIDTH".into(),
            slot: Some("QTY".into()),
            value: "30".into(),
        }),
        CommandPayload::BomTemplate(cad_app::BomTemplateInput {
            field: "HEIGHT".into(),
            slot: None,
            value: "4.5".into(),
        }),
    ] {
        source
            .application
            .execute(
                &mut source.session,
                Command {
                    schema_version: 1,
                    id: CommandId::BomTemplate,
                    document,
                    viewport,
                    payload,
                },
            )
            .expect("BOM template edit");
    }
    let snapshot = source.snapshot_document().expect("snapshot");
    let rows = snapshot
        .tables
        .get(cad_db::TableKind::DrawingBomTemplate)
        .expect("template table");
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0]["headers"][1], "PART NAME");
    let mut reopened = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    reopened
        .install_snapshot(
            &snapshot,
            PersistenceState::untitled(),
            Some("bom-template".into()),
        )
        .expect("install");
    let table = reopened
        .session
        .drawing_bom
        .first()
        .cloned()
        .expect("table");
    assert_eq!(table.template.headers[1], "PART NAME");
    assert_eq!(table.template.widths[2], 30.0);
    assert_eq!(table.template.text_height, 4.5);
    let texts = texts(&reopened);
    assert!(texts.iter().any(|text| text == "PART NAME"));
}
