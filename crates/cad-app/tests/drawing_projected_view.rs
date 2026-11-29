//! `DRAWVIEW FRONT`: a second paper viewport plus its projected layer copies,
//! persisted and restored on open.

use std::sync::Arc;

use cad_app::host::HostController;
use cad_app::{Command, CommandId, CommandPayload, PersistenceState};
use cad_db::{DbEntity, DbObject, DrawingDatabaseBuilder, Layer};
use cad_domain::{
    DatabaseId, EntityId, LayerId, ObjectId, Point3, Revision, SemanticGeometry, SpaceId,
};

fn line(id: u128, a: [f64; 3], b: [f64; 3]) -> DbEntity {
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
        geometry: SemanticGeometry::Line {
            start: Point3 {
                x: a[0],
                y: a[1],
                z: a[2],
            },
            end: Point3 {
                x: b[0],
                y: b[1],
                z: b[2],
            },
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
    // A 100 x 60 x 40 wireframe box.
    for (index, (a, c)) in [
        ([0.0, 0.0, 0.0], [100.0, 0.0, 0.0]),
        ([100.0, 0.0, 0.0], [100.0, 60.0, 0.0]),
        ([100.0, 60.0, 0.0], [0.0, 60.0, 0.0]),
        ([0.0, 60.0, 0.0], [0.0, 0.0, 0.0]),
        ([0.0, 0.0, 40.0], [100.0, 0.0, 40.0]),
        ([100.0, 0.0, 40.0], [100.0, 60.0, 40.0]),
        ([100.0, 60.0, 40.0], [0.0, 60.0, 40.0]),
        ([0.0, 60.0, 40.0], [0.0, 0.0, 40.0]),
        ([0.0, 0.0, 0.0], [0.0, 0.0, 40.0]),
        ([100.0, 0.0, 0.0], [100.0, 0.0, 40.0]),
        ([100.0, 60.0, 0.0], [100.0, 60.0, 40.0]),
        ([0.0, 60.0, 0.0], [0.0, 60.0, 40.0]),
    ]
    .iter()
    .enumerate()
    {
        b.insert_entity(line(index as u128 + 1, *a, *c)).unwrap();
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
fn drawview_front_adds_a_second_viewport_and_projected_layer_and_survives_reopen() {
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
    run(
        &mut source,
        CommandId::DrawView,
        CommandPayload::DrawingView("FRONT".into()),
    );
    let drawing = source.drawing().expect("drawing");
    let layout = drawing.layouts().next().expect("sheet");
    assert_eq!(layout.viewports.len(), 2, "top + front viewports");
    assert!(!layout.viewports[1].layer_overrides.is_empty());
    let front_layer = drawing
        .layers()
        .find(|layer| layer.name == "VIEW_FRONT")
        .expect("projected layer");
    let top_layer = drawing
        .layers()
        .find(|layer| layer.name == "VIEW_TOP")
        .expect("top projection layer");
    assert_eq!(
        layout.viewports[1].layer_overrides.get(&front_layer.id),
        None
    );
    assert_eq!(
        layout.viewports[1].layer_overrides.get(&top_layer.id),
        Some(&true)
    );
    assert_eq!(layout.viewports[0].layer_overrides.get(&top_layer.id), None);
    assert_eq!(
        layout.viewports[0].layer_overrides.get(&front_layer.id),
        Some(&true)
    );
    let projected = drawing
        .entities()
        .filter(|entity| entity.layer == front_layer.id || entity.layer == top_layer.id)
        .count();
    assert_eq!(
        projected, 16,
        "8 top + 8 front lines (edge-on lines skipped)"
    );

    let snapshot = source.snapshot_document().expect("snapshot");
    let mut reopened = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    reopened
        .install_snapshot(
            &snapshot,
            PersistenceState::untitled(),
            Some("views".into()),
        )
        .expect("install");
    let drawing = reopened.drawing().expect("drawing");
    let layout = drawing.layouts().next().expect("sheet");
    assert_eq!(layout.viewports.len(), 2);
    assert!(drawing.layers().any(|layer| layer.name == "VIEW_FRONT"));
    assert!(drawing.layers().any(|layer| layer.name == "VIEW_TOP"));
    assert_eq!(
        drawing
            .entities()
            .filter(|entity| entity.layer.0 != 0)
            .count(),
        16
    );
}

#[test]
fn a_second_projected_view_is_refused_by_name() {
    let mut controller = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    let document = controller.document_id;
    controller
        .application
        .workspace
        .documents
        .get_mut(&document)
        .expect("document")
        .drawing = Arc::new(database());
    run(
        &mut controller,
        CommandId::MakeDrawing,
        CommandPayload::None,
    );
    run(
        &mut controller,
        CommandId::DrawView,
        CommandPayload::DrawingView("FRONT".into()),
    );
    let error = controller
        .application
        .execute(
            &mut controller.session,
            Command {
                schema_version: 1,
                id: CommandId::DrawView,
                document,
                viewport: controller.viewport_id,
                payload: CommandPayload::DrawingView("RIGHT".into()),
            },
        )
        .expect_err("only one projected view");
    assert!(format!("{error}").contains("drawing.view_limit"), "{error}");
}
