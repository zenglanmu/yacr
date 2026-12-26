//! `DETAILVIEW`: the detail layer, circle and viewport persist and restore.

use std::sync::Arc;

use cad_app::host::HostController;
use cad_app::{Command, CommandId, CommandPayload, PersistenceState};
use cad_db::{DbEntity, DbObject, DrawingDatabaseBuilder, Layer};
use cad_domain::{
    DatabaseId, EntityId, LayerId, ObjectId, Point3, Revision, SemanticGeometry, SpaceId,
};

fn line(id: u128, a: [f64; 2], b: [f64; 2]) -> DbEntity {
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

fn database() -> cad_db::DrawingDatabase {
    let mut b = DrawingDatabaseBuilder::new(DatabaseId(1));
    b.insert_layer(Layer {
        id: LayerId(0),
        name: "0".into(),
        visible: true,
    })
    .unwrap();
    for (index, (a, c)) in [
        ([0.0, 0.0], [100.0, 0.0]),
        ([100.0, 0.0], [100.0, 60.0]),
        ([100.0, 60.0], [0.0, 60.0]),
        ([0.0, 60.0], [0.0, 0.0]),
        ([70.0, 35.0], [80.0, 35.0]),
        ([80.0, 35.0], [80.0, 45.0]),
        ([80.0, 45.0], [70.0, 45.0]),
        ([70.0, 45.0], [70.0, 35.0]),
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
fn a_detail_view_survives_save_and_reinstall() {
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
        CommandId::DetailView,
        CommandPayload::DetailView(cad_app::DetailViewInput::Circle {
            center: [75.0, 40.0],
            radius: 18.0,
        }),
    );
    let snapshot = source.snapshot_document().expect("snapshot");
    let mut reopened = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    reopened
        .install_snapshot(
            &snapshot,
            PersistenceState::untitled(),
            Some("detail".into()),
        )
        .expect("install");
    let drawing = reopened.drawing().expect("drawing");
    let sheet = drawing.layouts().next().expect("sheet");
    assert_eq!(sheet.viewports.len(), 2, "base + detail viewports");
    let detail = drawing
        .layers()
        .find(|layer| layer.name.starts_with("DETAIL_"))
        .expect("detail layer");
    let rows: Vec<&DbEntity> = drawing
        .entities()
        .filter(|entity| entity.layer == detail.id)
        .collect();
    assert!(
        rows.iter()
            .any(|entity| matches!(entity.geometry, SemanticGeometry::Circle { .. })),
        "the detail border circle persists"
    );
    for entity in &rows {
        if let SemanticGeometry::Line { start, end } = &entity.geometry {
            for point in [start, end] {
                let distance = ((point.x - 75.0).powi(2) + (point.y - 40.0).powi(2)).sqrt();
                assert!(distance <= 18.0 + 1e-6, "clipped point outside the disc");
            }
        }
    }
    assert!(drawing.entities().any(|entity| matches!(
        &entity.geometry,
        SemanticGeometry::Text { text, .. } if text == "DETAIL A"
    )));
    let mark = drawing
        .layers()
        .find(|layer| layer.name.starts_with("DETAILMARK_"))
        .expect("detail marker layer");
    let mark_rows: Vec<&DbEntity> = drawing
        .entities()
        .filter(|entity| entity.layer == mark.id)
        .collect();
    assert_eq!(mark_rows.len(), 2, "boundary circle + A label");
    assert!(
        mark_rows
            .iter()
            .any(|entity| matches!(entity.geometry, SemanticGeometry::Circle { .. })),
        "the parent detail circle persists"
    );
    assert_eq!(sheet.viewports[0].layer_overrides.get(&mark.id), None);
    assert_eq!(
        sheet.viewports[1].layer_overrides.get(&mark.id),
        Some(&true),
        "the detail viewport persists the hidden parent marker"
    );
}
