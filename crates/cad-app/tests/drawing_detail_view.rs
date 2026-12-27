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

#[test]
fn an_ellipse_detail_view_survives_save_and_reinstall() {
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
        CommandPayload::DetailView(cad_app::DetailViewInput::Ellipse {
            center: [50.0, 30.0],
            rx: 30.0,
            ry: 20.0,
            angle_deg: 0.0,
        }),
    );
    let snapshot = source.snapshot_document().expect("snapshot");
    let mut reopened = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    reopened
        .install_snapshot(
            &snapshot,
            PersistenceState::untitled(),
            Some("detail-ellipse".into()),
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
    // The exact boundary ELLIPSE persists with its center, plane, axes,
    // ratio and full sweep.
    let border = rows
        .iter()
        .find_map(|entity| match &entity.geometry {
            SemanticGeometry::Ellipse {
                center,
                normal,
                major_axis,
                ratio,
                start,
                sweep,
            } => Some((center, normal, major_axis, ratio, start, sweep)),
            _ => None,
        })
        .expect("the detail border ellipse persists");
    assert_eq!((border.0.x, border.0.y, border.0.z), (50.0, 30.0, 0.0));
    assert_eq!((border.1.x, border.1.y, border.1.z), (0.0, 0.0, 1.0));
    assert_eq!((border.2.x, border.2.y, border.2.z), (30.0, 0.0, 0.0));
    assert!((*border.3 - 20.0 / 30.0).abs() < 1e-12);
    assert_eq!(*border.4, 0.0);
    assert_eq!(*border.5, std::f64::consts::TAU);
    for entity in &rows {
        if let SemanticGeometry::Line { start, end } = &entity.geometry {
            for point in [start, end] {
                let u = (point.x - 50.0) / 30.0;
                let v = (point.y - 30.0) / 20.0;
                assert!(
                    u * u + v * v <= 1.0 + 1e-6,
                    "clipped point outside the ellipse"
                );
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
    assert_eq!(mark_rows.len(), 2, "boundary ellipse + A label");
    assert!(
        mark_rows
            .iter()
            .any(|entity| matches!(entity.geometry, SemanticGeometry::Ellipse { .. })),
        "the parent detail ellipse persists"
    );
    assert_eq!(sheet.viewports[0].layer_overrides.get(&mark.id), None);
    assert_eq!(
        sheet.viewports[1].layer_overrides.get(&mark.id),
        Some(&true),
        "the detail viewport persists the hidden parent marker"
    );
}

#[test]
fn a_rotated_ellipse_detail_view_survives_save_and_reinstall() {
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
        CommandPayload::DetailView(cad_app::DetailViewInput::Ellipse {
            center: [50.0, 30.0],
            rx: 30.0,
            ry: 20.0,
            angle_deg: 45.0,
        }),
    );
    let snapshot = source.snapshot_document().expect("snapshot");
    let mut reopened = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    reopened
        .install_snapshot(
            &snapshot,
            PersistenceState::untitled(),
            Some("detail-ellipse-rotated".into()),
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
    // The exact boundary ELLIPSE persists with its rotated major axis
    // (30 cos 45, 30 sin 45, 0), ratio 20/30 and full sweep.
    let border = rows
        .iter()
        .find_map(|entity| match &entity.geometry {
            SemanticGeometry::Ellipse {
                center,
                normal,
                major_axis,
                ratio,
                start,
                sweep,
            } => Some((center, normal, major_axis, ratio, start, sweep)),
            _ => None,
        })
        .expect("the rotated detail border ellipse persists");
    assert_eq!((border.0.x, border.0.y, border.0.z), (50.0, 30.0, 0.0));
    assert_eq!((border.1.x, border.1.y, border.1.z), (0.0, 0.0, 1.0));
    let axis = 30.0 * std::f64::consts::FRAC_1_SQRT_2;
    assert!((border.2.x - axis).abs() < 1e-9, "{:?}", border.2);
    assert!((border.2.y - axis).abs() < 1e-9, "{:?}", border.2);
    assert_eq!(border.2.z, 0.0);
    assert!((*border.3 - 20.0 / 30.0).abs() < 1e-12);
    assert_eq!(*border.4, 0.0);
    assert_eq!(*border.5, std::f64::consts::TAU);
    let angle = 45.0_f64.to_radians();
    let (sin, cos) = angle.sin_cos();
    for entity in &rows {
        if let SemanticGeometry::Line { start, end } = &entity.geometry {
            for point in [start, end] {
                let dx = point.x - 50.0;
                let dy = point.y - 30.0;
                let u = (dx * cos + dy * sin) / 30.0;
                let v = (-dx * sin + dy * cos) / 20.0;
                assert!(
                    u * u + v * v <= 1.0 + 1e-6,
                    "clipped point outside the rotated ellipse"
                );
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
    assert_eq!(mark_rows.len(), 2, "boundary ellipse + A label");
    let mark_border = mark_rows
        .iter()
        .find(|entity| matches!(entity.geometry, SemanticGeometry::Ellipse { .. }))
        .expect("the parent rotated detail ellipse persists");
    match &mark_border.geometry {
        SemanticGeometry::Ellipse {
            major_axis, ratio, ..
        } => {
            assert!((major_axis.x - axis).abs() < 1e-9, "{major_axis:?}");
            assert!((major_axis.y - axis).abs() < 1e-9, "{major_axis:?}");
            assert!((*ratio - 20.0 / 30.0).abs() < 1e-12);
        }
        other => panic!("expected the marker ELLIPSE, got {other:?}"),
    }
    assert_eq!(sheet.viewports[0].layer_overrides.get(&mark.id), None);
    assert_eq!(
        sheet.viewports[1].layer_overrides.get(&mark.id),
        Some(&true),
        "the detail viewport persists the hidden parent marker"
    );
}
