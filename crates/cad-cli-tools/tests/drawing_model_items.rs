//! `DRAWMODELITEMS` through the public host controller: after `MAKEDRAWING`, the
//! command writes one dimension per visible model line and undo removes them.

use std::sync::Arc;

use cad_app::host::HostController;
use cad_app::{Command, CommandId, CommandPayload};
use cad_db::{DbEntity, DbObject, DrawingDatabaseBuilder, Layer};
use cad_domain::{
    DatabaseId, EntityId, LayerId, ObjectId, Point3, Revision, SemanticGeometry, SpaceId,
};

fn line(id: u128, start: Point3, end: Point3) -> DbEntity {
    DbEntity {
        object: DbObject {
            id: ObjectId(id),
            type_key: "AcDbLine".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(id),
        layer: LayerId(0),
        space: SpaceId::Model,
        geometry: SemanticGeometry::Line { start, end },
        draw_order: id as i64,
    }
}

fn p(x: f64, y: f64) -> Point3 {
    Point3 { x, y, z: 0.0 }
}

#[test]
fn model_items_writes_dimensions_on_the_active_sheet_and_undo_restores() {
    let mut controller = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    let document = controller.document_id;
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    for (id, (a, b)) in [
        (p(0.0, 0.0), p(100.0, 0.0)),
        (p(100.0, 0.0), p(100.0, 60.0)),
        (p(100.0, 60.0), p(0.0, 60.0)),
        (p(0.0, 60.0), p(0.0, 0.0)),
    ]
    .into_iter()
    .enumerate()
    {
        builder.insert_entity(line(10 + id as u128, a, b)).unwrap();
    }
    controller
        .application
        .workspace
        .documents
        .get_mut(&document)
        .expect("document")
        .drawing = Arc::new(builder.finish().unwrap());
    let run = |controller: &mut HostController, id: CommandId| {
        controller.application.execute(
            &mut controller.session,
            Command {
                schema_version: 1,
                id,
                document,
                viewport: controller.viewport_id,
                payload: CommandPayload::None,
            },
        )
    };
    run(&mut controller, CommandId::MakeDrawing).expect("MAKEDRAWING");
    let before = controller.drawing().unwrap().entity_count();
    let outcome = run(&mut controller, CommandId::DrawModelItems).expect("DRAWMODELITEMS");
    assert_eq!(outcome.objects.len(), 16, "four lines x four entities");
    let texts: Vec<String> = controller
        .drawing()
        .unwrap()
        .entities()
        .filter(|entity| matches!(entity.space, SpaceId::Paper(_)))
        .filter_map(|entity| match &entity.geometry {
            SemanticGeometry::Text { text, .. } => Some(text.clone()),
            _ => None,
        })
        .collect();
    assert_eq!(
        texts
            .iter()
            .filter(|text| text.parse::<f64>().is_ok())
            .count(),
        4
    );
    assert!(texts.iter().any(|text| text == "100.00"), "{texts:?}");
    assert!(texts.iter().any(|text| text == "60.00"), "{texts:?}");
    run(&mut controller, CommandId::Undo).expect("undo");
    assert_eq!(controller.drawing().unwrap().entity_count(), before);
}
