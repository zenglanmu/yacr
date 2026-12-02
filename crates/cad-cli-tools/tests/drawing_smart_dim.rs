//! `DRAWSMARTDIM` through the public host controller: after `MAKEDRAWING` and a
//! one-line selection, the command writes one dimension and undo removes it.

use std::sync::Arc;

use cad_app::host::HostController;
use cad_app::{Command, CommandId, CommandPayload};
use cad_db::{DbEntity, DbObject, DrawingDatabaseBuilder, Layer};
use cad_domain::{
    DatabaseId, EntityId, InstancePath, LayerId, ObjectId, Point3, Revision, SelectionRef,
    SemanticGeometry, SpaceId,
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
fn smart_dim_writes_one_dimension_for_the_selected_line_and_undo_restores() {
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
    controller.session.selection.replace(vec![SelectionRef {
        document,
        entity: EntityId(10),
        instance: InstancePath::default(),
        sub_element: None,
    }]);
    let before = controller.drawing().unwrap().entity_count();
    let outcome = run(&mut controller, CommandId::DrawSmartDim).expect("DRAWSMARTDIM");
    assert_eq!(
        outcome.objects.len(),
        4,
        "dimension line, two ticks, value text"
    );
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
    assert!(texts.iter().any(|text| text == "100.00"), "{texts:?}");
    run(&mut controller, CommandId::Undo).expect("undo");
    assert_eq!(controller.drawing().unwrap().entity_count(), before);
}
