
#[test]
fn drawview_standard_scale_scales_all_three_viewports_and_keeps_centering() {
    let mut base = controller_with_drawing();
    run(&mut base, CommandId::DrawView, drawview("STANDARD", 1.0));
    let base_drawing = base.drawing().expect("drawing");
    let base_layout = base_drawing.layouts().next().expect("sheet").clone();
    let mut base_geometry: Vec<_> = base_drawing
        .entities()
        .filter(|entity| entity.layer.0 != 0)
        .map(|entity| (entity.id, entity.geometry.clone()))
        .collect();
    base_geometry.sort_by_key(|(id, _)| id.0);

    let mut scaled = controller_with_drawing();
    run(&mut scaled, CommandId::DrawView, drawview("STANDARD", 2.0));
    let drawing = scaled.drawing().expect("drawing");
    let layout = drawing.layouts().next().expect("sheet");
    assert_eq!(layout.viewports.len(), 3, "top + front + right");
    let centers = [(50.0, 30.0), (50.0, 20.0), (30.0, 20.0)];
    for (index, center) in centers.iter().enumerate() {
        let base_matrix = base_layout.viewports[index].model_to_paper.matrix;
        let scaled_matrix = layout.viewports[index].model_to_paper.matrix;
        assert!(
            (scaled_matrix[0][0] - base_matrix[0][0] * 0.5).abs() < 1e-12,
            "viewport {index}: x scale {} vs {}",
            scaled_matrix[0][0],
            base_matrix[0][0] * 0.5
        );
        assert!(
            (scaled_matrix[1][1] - base_matrix[1][1] * 0.5).abs() < 1e-12,
            "viewport {index}: y scale {} vs {}",
            scaled_matrix[1][1],
            base_matrix[1][1] * 0.5
        );
        assert!(
            centred_on_clip(&layout.viewports[index], *center),
            "viewport {index}: the view stays centred on its clip"
        );
    }
    let mut geometry: Vec<_> = drawing
        .entities()
        .filter(|entity| entity.layer.0 != 0)
        .map(|entity| (entity.id, entity.geometry.clone()))
        .collect();
    geometry.sort_by_key(|(id, _)| id.0);
    assert_eq!(
        geometry, base_geometry,
        "STANDARD SCALE 2: the projected copies keep their model-space coordinates"
    );
}

#[test]
fn drawview_refuses_an_out_of_range_scale_by_name() {
    for scale in [0.0, -1.0, f64::NAN, f64::INFINITY, 1000.5] {
        let mut controller = controller_with_drawing();
        let document = controller.document_id;
        let error = controller
            .application
            .execute(
                &mut controller.session,
                Command {
                    schema_version: 1,
                    id: CommandId::DrawView,
                    document,
                    viewport: controller.viewport_id,
                    payload: drawview("FRONT", scale),
                },
            )
            .expect_err("out-of-range scale");
        assert!(
            format!("{error}").contains("drawing.view_scale"),
            "scale {scale}: {error}"
        );
        let drawing = controller.drawing().expect("drawing");
        let layout = drawing.layouts().next().expect("sheet");
        assert_eq!(
            layout.viewports.len(),
            1,
            "scale {scale}: the sheet view is left alone"
        );
    }
    // The upper bound itself is accepted.
    let mut controller = controller_with_drawing();
    run(
        &mut controller,
        CommandId::DrawView,
        drawview("FRONT", 1000.0),
    );
    let drawing = controller.drawing().expect("drawing");
    let layout = drawing.layouts().next().expect("sheet");
    assert_eq!(layout.viewports.len(), 2, "SCALE 1000 is within range");
}

/// One XY-plane circle and one XY-plane arc: the projected copies are a top
/// CIRCLE/ARC pair and an edge-on FRONT LINE pair.
fn curved_database() -> cad_db::DrawingDatabase {
    let mut b = DrawingDatabaseBuilder::new(DatabaseId(1));
    b.insert_layer(Layer {
        id: LayerId(0),
        name: "0".into(),
        visible: true,
    })
    .unwrap();
    b.insert_entity(DbEntity {
        object: DbObject {
            id: ObjectId(1),
            type_key: "AcDbCircle".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(1),
        layer: LayerId(0),
        space: SpaceId::Model,
        geometry: SemanticGeometry::Circle {
            center: Point3 {
                x: 10.0,
                y: 20.0,
                z: 0.0,
            },
            normal: Point3 {
                x: 0.0,
                y: 0.0,
                z: 1.0,
            },
            radius: 5.0,
        },
        draw_order: 1,
    })
    .unwrap();
    b.insert_entity(DbEntity {
        object: DbObject {
            id: ObjectId(2),
            type_key: "AcDbArc".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(2),
        layer: LayerId(0),
        space: SpaceId::Model,
        geometry: SemanticGeometry::Arc {
            center: Point3 {
                x: 0.0,
                y: 0.0,
                z: 0.0,
            },
            normal: Point3 {
                x: 0.0,
                y: 0.0,
                z: 1.0,
            },
            radius: 3.0,
            start: 0.0,
            sweep: std::f64::consts::FRAC_PI_2,
        },
        draw_order: 2,
    })
    .unwrap();
    b.finish().unwrap()
}

#[test]
fn drawview_projects_circles_and_arcs_and_survives_reopen() {
    let mut source = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    let document = source.document_id;
    source
        .application
        .workspace
        .documents
        .get_mut(&document)
        .expect("document")
        .drawing = Arc::new(curved_database());
    run(&mut source, CommandId::MakeDrawing, CommandPayload::None);
    run(&mut source, CommandId::DrawView, drawview("FRONT", 1.0));
    let drawing = source.drawing().expect("drawing");
    let layout = drawing.layouts().next().expect("sheet");
    assert_eq!(layout.viewports.len(), 2, "top + front viewports");
    let top_layer = drawing
        .layers()
        .find(|layer| layer.name == "VIEW_TOP")
        .expect("top layer");
    let front_layer = drawing
        .layers()
        .find(|layer| layer.name == "VIEW_FRONT")
        .expect("front layer");

    let mut top_rows: Vec<_> = drawing
        .entities()
        .filter(|entity| entity.layer == top_layer.id)
        .cloned()
        .collect();
    top_rows.sort_by_key(|entity| entity.id.0);
    assert_eq!(top_rows.len(), 2, "top CIRCLE + top ARC");
    assert!(matches!(
        &top_rows[0].geometry,
        SemanticGeometry::Circle {
            center,
            normal,
            radius
        } if (center.x - 10.0).abs() < 1e-9
            && (center.y - 20.0).abs() < 1e-9
            && normal.z.abs() > 1.0 - 1e-9
            && (*radius - 5.0).abs() < 1e-9
    ));
    assert!(matches!(
        &top_rows[1].geometry,
        SemanticGeometry::Arc {
            center,
            normal,
            radius,
            start,
            sweep
        } if center.x.abs() < 1e-9
            && center.y.abs() < 1e-9
            && normal.z.abs() > 1.0 - 1e-9
            && (*radius - 3.0).abs() < 1e-9
            && start.abs() < 1e-9
            && (*sweep - std::f64::consts::FRAC_PI_2).abs() < 1e-9
    ));

    let front_lines: Vec<((f64, f64), (f64, f64))> = drawing
        .entities()
        .filter(|entity| entity.layer == front_layer.id)
        .map(|entity| match &entity.geometry {
            SemanticGeometry::Line { start, end } => ((start.x, start.y), (end.x, end.y)),
            other => panic!("front copy is not a LINE: {other:?}"),
        })
        .collect();
    assert_eq!(front_lines.len(), 2, "two edge-on LINE copies");
    let has_segment = |a: (f64, f64), b: (f64, f64)| {
        front_lines.iter().any(|(start, end)| {
            let forward = (start.0 - a.0).abs() < 1e-9
                && (start.1 - a.1).abs() < 1e-9
                && (end.0 - b.0).abs() < 1e-9
                && (end.1 - b.1).abs() < 1e-9;
            let backward = (start.0 - b.0).abs() < 1e-9
                && (start.1 - b.1).abs() < 1e-9
                && (end.0 - a.0).abs() < 1e-9
                && (end.1 - a.1).abs() < 1e-9;
            forward || backward
        })
    };
    assert!(
        has_segment((5.0, 0.0), (15.0, 0.0)),
        "circle diameter line: {front_lines:?}"
    );
    assert!(
        has_segment((0.0, 0.0), (3.0, 0.0)),
        "arc span line: {front_lines:?}"
    );

    let snapshot = source.snapshot_document().expect("snapshot");
    let mut reopened = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    reopened
        .install_snapshot(
            &snapshot,
            PersistenceState::untitled(),
            Some("view-curves".into()),
        )
        .expect("install");
    let drawing = reopened.drawing().expect("drawing");
    let layout = drawing.layouts().next().expect("sheet");
    assert_eq!(layout.viewports.len(), 2);
    let top_layer = drawing
        .layers()
        .find(|layer| layer.name == "VIEW_TOP")
        .expect("reopened top layer");
    let front_layer = drawing
        .layers()
        .find(|layer| layer.name == "VIEW_FRONT")
        .expect("reopened front layer");
    assert!(drawing
        .entities()
        .filter(|entity| entity.layer == top_layer.id)
        .any(|entity| matches!(
            &entity.geometry,
            SemanticGeometry::Circle { radius, .. } if (*radius - 5.0).abs() < 1e-9
        )));
    assert!(drawing
        .entities()
        .filter(|entity| entity.layer == top_layer.id)
        .any(|entity| matches!(
            &entity.geometry,
            SemanticGeometry::Arc { radius, .. } if (*radius - 3.0).abs() < 1e-9
        )));
    assert_eq!(
        drawing
            .entities()
            .filter(|entity| entity.layer == front_layer.id)
            .count(),
        2,
        "the two projected LINE copies survive the round trip"
    );
}

/// One XY-plane full ellipse: the projected copies are a top ELLIPSE and an
/// edge-on FRONT LINE.
fn ellipse_database() -> cad_db::DrawingDatabase {
    let mut b = DrawingDatabaseBuilder::new(DatabaseId(1));
    b.insert_layer(Layer {
        id: LayerId(0),
        name: "0".into(),
        visible: true,
    })
    .unwrap();
    b.insert_entity(DbEntity {
        object: DbObject {
            id: ObjectId(1),
            type_key: "AcDbEllipse".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(1),
        layer: LayerId(0),
        space: SpaceId::Model,
        geometry: SemanticGeometry::Ellipse {
            center: Point3 {
                x: 10.0,
                y: 20.0,
                z: 0.0,
            },
            normal: Point3 {
                x: 0.0,
                y: 0.0,
                z: 1.0,
            },
            major_axis: Point3 {
                x: 8.0,
                y: 0.0,
                z: 0.0,
            },
            ratio: 0.5,
            start: 0.0,
            sweep: std::f64::consts::TAU,
        },
        draw_order: 1,
    })
    .unwrap();
    b.finish().unwrap()
}

#[test]
fn drawview_projects_an_ellipse_and_survives_reopen() {
    let mut source = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    let document = source.document_id;
    source
        .application
        .workspace
        .documents
        .get_mut(&document)
        .expect("document")
        .drawing = Arc::new(ellipse_database());
    run(&mut source, CommandId::MakeDrawing, CommandPayload::None);
    run(&mut source, CommandId::DrawView, drawview("FRONT", 1.0));
    let drawing = source.drawing().expect("drawing");
    let layout = drawing.layouts().next().expect("sheet");
    assert_eq!(layout.viewports.len(), 2, "top + front viewports");
    let top_layer = drawing
        .layers()
        .find(|layer| layer.name == "VIEW_TOP")
        .expect("top layer");
    let front_layer = drawing
        .layers()
        .find(|layer| layer.name == "VIEW_FRONT")
        .expect("front layer");
    let top: Vec<&DbEntity> = drawing
        .entities()
        .filter(|entity| entity.layer == top_layer.id)
        .collect();
    assert_eq!(top.len(), 1, "top ellipse copy");
    assert_eq!(top[0].object.type_key, "AcDbEllipse");
    match &top[0].geometry {
        SemanticGeometry::Ellipse {
            center,
            normal,
            major_axis,
            ratio,
            start,
            sweep,
        } => {
            assert!(
                (center.x - 10.0).abs() < 1e-9
                    && (center.y - 20.0).abs() < 1e-9
                    && center.z.abs() < 1e-9,
                "top center {center:?}"
            );
            assert!(
                normal.x.abs() < 1e-9 && normal.y.abs() < 1e-9 && normal.z.abs() > 1.0 - 1e-9,
                "top normal {normal:?}"
            );
            assert!(
                (major_axis.x - 8.0).abs() < 1e-9
                    && major_axis.y.abs() < 1e-9
                    && major_axis.z.abs() < 1e-9,
                "top major axis {major_axis:?}"
            );
            assert!((*ratio - 0.5).abs() < 1e-9, "top ratio {ratio}");
            assert!(
                start.abs() < 1e-9 && (*sweep - std::f64::consts::TAU).abs() < 1e-9,
                "top parameter range {start} {sweep}"
            );
        }
        other => panic!("top copy is not an ELLIPSE: {other:?}"),
    }
    let front: Vec<&DbEntity> = drawing
        .entities()
        .filter(|entity| entity.layer == front_layer.id)
        .collect();
    assert_eq!(front.len(), 1, "front line copy");
    assert_eq!(front[0].object.type_key, "AcDbLine");
    match &front[0].geometry {
        SemanticGeometry::Line { start, end } => {
            let mut xs = [start.x, end.x];
            xs.sort_by(|a, b| a.partial_cmp(b).unwrap());
            assert!(
                (xs[0] - 2.0).abs() < 1e-9
                    && (xs[1] - 18.0).abs() < 1e-9
                    && start.y.abs() < 1e-9
                    && end.y.abs() < 1e-9,
                "front line {start:?} {end:?}"
            );
        }
        other => panic!("front copy is not a LINE: {other:?}"),
    }

    let snapshot = source.snapshot_document().expect("snapshot");
    let mut reopened = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    reopened
        .install_snapshot(
            &snapshot,
            PersistenceState::untitled(),
            Some("view-ellipse".into()),
        )
        .expect("install");
    let drawing = reopened.drawing().expect("drawing");
    let layout = drawing.layouts().next().expect("sheet");
    assert_eq!(layout.viewports.len(), 2);
    let top_layer = drawing
        .layers()
        .find(|layer| layer.name == "VIEW_TOP")
        .expect("reopened top layer");
    let front_layer = drawing
        .layers()
        .find(|layer| layer.name == "VIEW_FRONT")
        .expect("reopened front layer");
    let top_rows: Vec<&DbEntity> = drawing
        .entities()
        .filter(|entity| entity.layer == top_layer.id)
        .collect();
    assert_eq!(top_rows.len(), 1, "one projected ellipse survives reopen");
    assert_eq!(top_rows[0].object.type_key, "AcDbEllipse");
    assert!(matches!(
        &top_rows[0].geometry,
        SemanticGeometry::Ellipse { .. }
    ));
    let front_rows: Vec<&DbEntity> = drawing
        .entities()
        .filter(|entity| entity.layer == front_layer.id)
        .collect();
    assert_eq!(front_rows.len(), 1, "one projected LINE survives reopen");
    assert_eq!(front_rows[0].object.type_key, "AcDbLine");
}
