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

fn curve_circle(id: u128, cx: f64, cy: f64, radius: f64) -> DbEntity {
    DbEntity {
        object: DbObject {
            id: ObjectId(id),
            type_key: "AcDbCircle".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(id),
        layer: LayerId(0),
        space: SpaceId::Model,
        geometry: SemanticGeometry::Circle {
            center: Point3 {
                x: cx,
                y: cy,
                z: 0.0,
            },
            normal: Point3 {
                x: 0.0,
                y: 0.0,
                z: 1.0,
            },
            radius,
        },
        draw_order: id as i64,
    }
}

fn curve_point(id: u128, x: f64, y: f64) -> DbEntity {
    DbEntity {
        object: DbObject {
            id: ObjectId(id),
            type_key: "AcDbPoint".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(id),
        layer: LayerId(0),
        space: SpaceId::Model,
        geometry: SemanticGeometry::Point(Point3 { x, y, z: 0.0 }),
        draw_order: id as i64,
    }
}

fn curve_arc(id: u128, cx: f64, cy: f64, radius: f64, start: f64, sweep: f64) -> DbEntity {
    DbEntity {
        object: DbObject {
            id: ObjectId(id),
            type_key: "AcDbArc".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(id),
        layer: LayerId(0),
        space: SpaceId::Model,
        geometry: SemanticGeometry::Arc {
            center: Point3 {
                x: cx,
                y: cy,
                z: 0.0,
            },
            normal: Point3 {
                x: 0.0,
                y: 0.0,
                z: 1.0,
            },
            radius,
            start,
            sweep,
        },
        draw_order: id as i64,
    }
}

fn curve_ellipse(
    id: u128,
    cx: f64,
    cy: f64,
    major: [f64; 3],
    ratio: f64,
    start: f64,
    sweep: f64,
) -> DbEntity {
    DbEntity {
        object: DbObject {
            id: ObjectId(id),
            type_key: "AcDbEllipse".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(id),
        layer: LayerId(0),
        space: SpaceId::Model,
        geometry: SemanticGeometry::Ellipse {
            center: Point3 {
                x: cx,
                y: cy,
                z: 0.0,
            },
            normal: Point3 {
                x: 0.0,
                y: 0.0,
                z: 1.0,
            },
            major_axis: Point3 {
                x: major[0],
                y: major[1],
                z: major[2],
            },
            ratio,
            start,
            sweep,
        },
        draw_order: id as i64,
    }
}

/// A line crossing the boundary, a fully inside circle, an inside point and a
/// fully inside arc.
fn curves_database() -> cad_db::DrawingDatabase {
    let mut b = DrawingDatabaseBuilder::new(DatabaseId(1));
    b.insert_layer(Layer {
        id: LayerId(0),
        name: "0".into(),
        visible: true,
    })
    .unwrap();
    b.insert_entity(line(1, [20.0, 30.0], [80.0, 30.0]))
        .unwrap();
    b.insert_entity(curve_circle(2, 50.0, 30.0, 10.0)).unwrap();
    b.insert_entity(curve_point(3, 50.0, 30.0)).unwrap();
    b.insert_entity(curve_arc(
        4,
        50.0,
        30.0,
        5.0,
        0.0,
        std::f64::consts::FRAC_PI_2,
    ))
    .unwrap();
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
            scale: None,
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
fn a_detail_after_a_projected_view_survives_save_and_reinstall_without_copy_duplicates() {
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
        CommandPayload::DrawingView(cad_app::DrawingViewInput {
            direction: "FRONT".into(),
            scale: 1.0,
            rotate: None,
            hidden: false,
        }),
    );
    run(
        &mut source,
        CommandId::DetailView,
        CommandPayload::DetailView(cad_app::DetailViewInput::Circle {
            center: [75.0, 40.0],
            radius: 10.0,
            scale: None,
        }),
    );
    let snapshot = source.snapshot_document().expect("snapshot");
    let mut reopened = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    reopened
        .install_snapshot(
            &snapshot,
            PersistenceState::untitled(),
            Some("detail-source".into()),
        )
        .expect("install");
    let drawing = reopened.drawing().expect("drawing");
    let sheet = drawing.layouts().next().expect("sheet");
    assert_eq!(
        sheet.viewports.len(),
        3,
        "base + projected view + detail viewports"
    );
    let detail = drawing
        .layers()
        .find(|layer| layer.name.starts_with("DETAIL_"))
        .expect("detail layer");
    let rows: Vec<&DbEntity> = drawing
        .entities()
        .filter(|entity| entity.layer == detail.id)
        .collect();
    let lines: Vec<&DbEntity> = rows
        .iter()
        .filter(|entity| matches!(entity.geometry, SemanticGeometry::Line { .. }))
        .copied()
        .collect();
    assert_eq!(
        lines.len(),
        4,
        "the four inner-square model lines are copied once; VIEW_TOP copies add nothing"
    );
    for entity in &lines {
        let SemanticGeometry::Line { start, end } = &entity.geometry else {
            panic!("expected LINE, got {:?}", entity.geometry);
        };
        for point in [start, end] {
            let distance = ((point.x - 75.0).powi(2) + (point.y - 40.0).powi(2)).sqrt();
            assert!(distance <= 10.0 + 1e-6, "clipped point outside the disc");
        }
    }
    assert_eq!(
        rows.iter()
            .filter(|entity| matches!(entity.geometry, SemanticGeometry::Circle { .. }))
            .count(),
        1,
        "only the detail boundary circle"
    );
}

#[test]
fn a_detail_view_copies_clipped_curves_and_points_across_save_and_reinstall() {
    let mut source = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    let document = source.document_id;
    source
        .application
        .workspace
        .documents
        .get_mut(&document)
        .expect("document")
        .drawing = Arc::new(curves_database());
    run(&mut source, CommandId::MakeDrawing, CommandPayload::None);
    run(
        &mut source,
        CommandId::DetailView,
        CommandPayload::DetailView(cad_app::DetailViewInput::Circle {
            center: [50.0, 30.0],
            radius: 15.0,
            scale: None,
        }),
    );
    let snapshot = source.snapshot_document().expect("snapshot");
    let mut reopened = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    reopened
        .install_snapshot(
            &snapshot,
            PersistenceState::untitled(),
            Some("detail-curves".into()),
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
    // The r=10 circle and the r=5 arc lie wholly inside the r=15 boundary, so
    // they are copied as exact CIRCLE/ARC entities; only the clipped y=30 line
    // (35,30)-(65,30) stays a LINE entity.
    let lines: Vec<&DbEntity> = rows
        .iter()
        .copied()
        .filter(|entity| matches!(entity.geometry, SemanticGeometry::Line { .. }))
        .collect();
    assert_eq!(lines.len(), 1, "1 clipped line");
    for entity in &lines {
        if let SemanticGeometry::Line { start, end } = &entity.geometry {
            for point in [start, end] {
                let distance = ((point.x - 50.0).powi(2) + (point.y - 30.0).powi(2)).sqrt();
                assert!(
                    distance <= 15.0 + 1e-6,
                    "clipped point outside the disc: {distance}"
                );
            }
        }
    }
    assert!(
        lines.iter().any(|entity| match &entity.geometry {
            SemanticGeometry::Line { start, end } => {
                (start.x - 35.0).abs() < 1e-9
                    && (start.y - 30.0).abs() < 1e-9
                    && (end.x - 65.0).abs() < 1e-9
                    && (end.y - 30.0).abs() < 1e-9
            }
            _ => false,
        }),
        "the clipped model line persists"
    );
    let points: Vec<(f64, f64)> = rows
        .iter()
        .filter_map(|entity| match &entity.geometry {
            SemanticGeometry::Point(position) => Some((position.x, position.y)),
            _ => None,
        })
        .collect();
    assert_eq!(points, vec![(50.0, 30.0)], "the inside POINT copy persists");
    let mut circles: Vec<(f64, f64, f64)> = rows
        .iter()
        .filter_map(|entity| match &entity.geometry {
            SemanticGeometry::Circle { center, radius, .. } => Some((center.x, center.y, *radius)),
            _ => None,
        })
        .collect();
    circles.sort_by(|left, right| left.2.total_cmp(&right.2));
    assert_eq!(
        circles,
        vec![(50.0, 30.0, 10.0), (50.0, 30.0, 15.0)],
        "the exact model CIRCLE copy and the boundary CIRCLE persist"
    );
    let exact_circle = rows
        .iter()
        .find_map(|entity| match &entity.geometry {
            SemanticGeometry::Circle {
                center,
                normal,
                radius,
            } if (*radius - 10.0).abs() < 1e-12 => Some((entity, *center, *normal, *radius)),
            _ => None,
        })
        .expect("the exact CIRCLE copy persists");
    assert_eq!(exact_circle.0.object.type_key, "AcDbCircle");
    assert_eq!(exact_circle.0.layer, detail.id);
    assert_eq!(exact_circle.0.space, SpaceId::Model);
    assert_eq!(
        (exact_circle.1.x, exact_circle.1.y, exact_circle.1.z),
        (50.0, 30.0, 0.0)
    );
    assert_eq!(
        (exact_circle.2.x, exact_circle.2.y, exact_circle.2.z),
        (0.0, 0.0, 1.0)
    );
    assert_eq!(exact_circle.3, 10.0);
    let exact_arc = rows
        .iter()
        .find_map(|entity| match &entity.geometry {
            SemanticGeometry::Arc {
                center,
                normal,
                radius,
                start,
                sweep,
            } => Some((entity, *center, *normal, *radius, *start, *sweep)),
            _ => None,
        })
        .expect("the exact ARC copy persists");
    assert_eq!(exact_arc.0.object.type_key, "AcDbArc");
    assert_eq!(exact_arc.0.layer, detail.id);
    assert_eq!(exact_arc.0.space, SpaceId::Model);
    assert_eq!(
        (exact_arc.1.x, exact_arc.1.y, exact_arc.1.z),
        (50.0, 30.0, 0.0)
    );
    assert_eq!(
        (exact_arc.2.x, exact_arc.2.y, exact_arc.2.z),
        (0.0, 0.0, 1.0)
    );
    assert_eq!(exact_arc.3, 5.0);
    assert_eq!(exact_arc.4, 0.0);
    assert_eq!(exact_arc.5, std::f64::consts::FRAC_PI_2);
    assert!(drawing.entities().any(|entity| matches!(
        &entity.geometry,
        SemanticGeometry::Text { text, .. } if text == "DETAIL A"
    )));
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
            scale: None,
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
            scale: None,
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

#[test]
fn a_scaled_detail_view_transform_survives_save_and_reinstall() {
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
            radius: 10.0,
            scale: Some(2.0),
        }),
    );
    let before_matrix = source
        .drawing()
        .expect("drawing")
        .layouts()
        .next()
        .expect("sheet")
        .viewports[1]
        .model_to_paper
        .matrix;
    let snapshot = source.snapshot_document().expect("snapshot");
    let mut reopened = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    reopened
        .install_snapshot(
            &snapshot,
            PersistenceState::untitled(),
            Some("detail-scale".into()),
        )
        .expect("install");
    let drawing = reopened.drawing().expect("drawing");
    let sheet = drawing.layouts().next().expect("sheet");
    assert_eq!(sheet.viewports.len(), 2, "base + detail viewports");
    assert_eq!(
        sheet.viewports[1].model_to_paper.matrix, before_matrix,
        "the scaled detail viewport transform persists through save and reopen"
    );
}

#[test]
fn an_exact_ellipse_source_copy_survives_save_and_reinstall() {
    let mut b = DrawingDatabaseBuilder::new(DatabaseId(1));
    b.insert_layer(Layer {
        id: LayerId(0),
        name: "0".into(),
        visible: true,
    })
    .unwrap();
    b.insert_entity(curve_ellipse(
        1,
        50.0,
        30.0,
        [8.0, 0.0, 0.0],
        0.5,
        0.0,
        std::f64::consts::TAU,
    ))
    .unwrap();
    let database = b.finish().unwrap();
    let mut source = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    let document = source.document_id;
    source
        .application
        .workspace
        .documents
        .get_mut(&document)
        .expect("document")
        .drawing = Arc::new(database);
    run(&mut source, CommandId::MakeDrawing, CommandPayload::None);
    run(
        &mut source,
        CommandId::DetailView,
        CommandPayload::DetailView(cad_app::DetailViewInput::Circle {
            center: [50.0, 30.0],
            radius: 15.0,
            scale: None,
        }),
    );
    let snapshot = source.snapshot_document().expect("snapshot");
    let mut reopened = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    reopened
        .install_snapshot(
            &snapshot,
            PersistenceState::untitled(),
            Some("detail-ellipse-source".into()),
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
    assert_eq!(rows.len(), 2, "exact ELLIPSE + boundary CIRCLE");
    assert!(
        rows.iter().all(|entity| matches!(
            entity.geometry,
            SemanticGeometry::Ellipse { .. }
                | SemanticGeometry::Circle { .. }
                | SemanticGeometry::Text { .. }
        )),
        "no sampled LINE copies persist for the exact ellipse"
    );
    let exact = rows
        .iter()
        .find_map(|entity| match &entity.geometry {
            SemanticGeometry::Ellipse {
                center,
                normal,
                major_axis,
                ratio,
                start,
                sweep,
            } => Some((
                entity,
                *center,
                *normal,
                *major_axis,
                *ratio,
                *start,
                *sweep,
            )),
            _ => None,
        })
        .expect("the exact ELLIPSE source copy persists");
    assert_eq!(exact.0.object.type_key, "AcDbEllipse");
    assert_eq!(exact.0.layer, detail.id);
    assert_eq!(exact.0.space, SpaceId::Model);
    assert_eq!((exact.1.x, exact.1.y, exact.1.z), (50.0, 30.0, 0.0));
    assert_eq!((exact.2.x, exact.2.y, exact.2.z), (0.0, 0.0, 1.0));
    assert_eq!((exact.3.x, exact.3.y, exact.3.z), (8.0, 0.0, 0.0));
    assert_eq!(exact.4, 0.5);
    assert_eq!(exact.5, 0.0);
    assert_eq!(exact.6, std::f64::consts::TAU);
    let boundary_circle = rows
        .iter()
        .find_map(|entity| match &entity.geometry {
            SemanticGeometry::Circle { radius, .. } => Some(*radius),
            _ => None,
        })
        .expect("the boundary CIRCLE persists");
    assert_eq!(boundary_circle, 15.0);
}
