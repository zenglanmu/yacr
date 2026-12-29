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
