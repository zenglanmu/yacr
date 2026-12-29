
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
