//! Multi-sheet persistence: every sheet keeps its own BOM rows/template and
//! paper annotations across a save/open cycle.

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

fn run(controller: &mut HostController, id: CommandId, payload: CommandPayload) {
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
fn two_sheets_keep_their_own_bom_template_and_notes_across_reopen() {
    let mut source = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    let document = source.document_id;
    source
        .application
        .workspace
        .documents
        .get_mut(&document)
        .expect("document")
        .drawing = Arc::new(database());
    run(&mut source, CommandId::MakeDrawing, CommandPayload::None);
    run(&mut source, CommandId::DrawBom, CommandPayload::None);
    run(
        &mut source,
        CommandId::BomTemplate,
        CommandPayload::BomTemplate(cad_app::BomTemplateInput {
            field: "HEADER".into(),
            slot: Some("PART".into()),
            value: "PART NAME".into(),
        }),
    );
    run(&mut source, CommandId::NewSheet, CommandPayload::None);
    run(&mut source, CommandId::DrawBom, CommandPayload::None);
    run(
        &mut source,
        CommandId::BomSet,
        CommandPayload::BomSet(cad_app::BomSetInput {
            item: 1,
            field: "QTY".into(),
            value: "5".into(),
        }),
    );
    run(
        &mut source,
        CommandId::BomColumn,
        CommandPayload::BomColumn(cad_app::BomColumnInput {
            action: "ADD".into(),
            key: "DESCRIPTION".into(),
            header: "DESCRIPTION".into(),
        }),
    );
    run(
        &mut source,
        CommandId::BomSet,
        CommandPayload::BomSet(cad_app::BomSetInput {
            item: 1,
            field: "DESCRIPTION".into(),
            value: "SHEET TWO BRACKET".into(),
        }),
    );
    run(
        &mut source,
        CommandId::DrawNote,
        CommandPayload::DrawNote(cad_app::DrawNoteInput {
            x: 35.0,
            y: 185.0,
            leader: None,
            text: "SHEET TWO NOTE".into(),
            border: false,
            height: None,
            angle: None,
            justify: None,
            padding: None,
            border_shape: None,
        }),
    );
    let snapshot = source.snapshot_document().expect("snapshot");
    assert_eq!(
        snapshot
            .tables
            .get(cad_db::TableKind::DrawingBom)
            .expect("rows")
            .len(),
        2
    );
    assert_eq!(
        snapshot
            .tables
            .get(cad_db::TableKind::DrawingBomTemplate)
            .expect("templates")
            .len(),
        1,
        "only sheet 1 customized its template"
    );
    let mut reopened = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    reopened
        .install_snapshot(
            &snapshot,
            PersistenceState::untitled(),
            Some("two-sheets".into()),
        )
        .expect("install");
    let drawing = reopened.drawing().expect("drawing");
    let layouts: Vec<(cad_domain::LayoutId, String)> = drawing
        .layouts()
        .map(|layout| (layout.id, layout.name.clone()))
        .collect();
    assert_eq!(layouts.len(), 2);
    assert_eq!(layouts[1].1, "Sheet2");
    assert_eq!(reopened.session.drawing_bom.len(), 2);
    let first = reopened
        .session
        .drawing_bom
        .iter()
        .find(|table| table.sheet == layouts[0].0)
        .expect("sheet 1 table");
    let second = reopened
        .session
        .drawing_bom
        .iter()
        .find(|table| table.sheet == layouts[1].0)
        .expect("sheet 2 table");
    assert_eq!(first.rows[0].quantity, 2);
    assert_eq!(first.template.headers[1], "PART NAME");
    assert_eq!(second.rows[0].quantity, 5);
    assert_eq!(second.template.headers[1], "PART");
    assert_eq!(reopened.session.bom_columns.len(), 1);
    assert_eq!(reopened.session.bom_columns[0].key, "DESCRIPTION");
    assert_eq!(second.rows[0].values["DESCRIPTION"], "SHEET TWO BRACKET");
    assert!(drawing.entities().any(|entity| matches!(
        &entity.geometry,
        SemanticGeometry::Text { text, .. } if text == "SHEET TWO NOTE"
    )));
}
