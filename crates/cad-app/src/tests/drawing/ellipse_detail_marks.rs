
#[test]
fn ellipse_detail_marks_the_parent_view_with_the_ellipse_and_an_a_label() {
    let (mut app, mut session) = ellipse_app();
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    let (layout_id, _) = sheet(&app);
    detail_ellipse(&mut app, &mut session, 50.0, 30.0, 30.0, 20.0).expect("ellipse detail");
    let drawing = app.workspace.documents[&DocumentId(1)].drawing.clone();
    let mark = drawing
        .layers()
        .find(|layer| layer.name.starts_with("DETAILMARK_"))
        .expect("detail marker layer")
        .clone();
    assert_eq!(mark.name, format!("DETAILMARK_{}", mark.id.0));
    let rows: Vec<DbEntity> = drawing
        .entities()
        .filter(|entity| entity.layer == mark.id)
        .cloned()
        .collect();
    assert_eq!(rows.len(), 2, "one boundary ELLIPSE + paper A label");
    let border = rows
        .iter()
        .find(|entity| matches!(entity.geometry, SemanticGeometry::Ellipse { .. }))
        .expect("marker ellipse");
    match &border.geometry {
        SemanticGeometry::Ellipse {
            center,
            normal,
            major_axis,
            ratio,
            start,
            sweep,
        } => {
            assert_eq!((center.x, center.y, center.z), (50.0, 30.0, 0.0));
            assert_eq!((normal.x, normal.y, normal.z), (0.0, 0.0, 1.0));
            assert_eq!((major_axis.x, major_axis.y, major_axis.z), (30.0, 0.0, 0.0));
            assert!((*ratio - 20.0 / 30.0).abs() < 1e-12);
            assert_eq!(*start, 0.0);
            assert_eq!(*sweep, std::f64::consts::TAU);
        }
        other => panic!("expected the marker ELLIPSE, got {other:?}"),
    }
    assert_eq!(border.space, SpaceId::Model);
    assert_eq!(border.draw_order, 9600);
    let label = rows
        .iter()
        .find_map(|entity| match &entity.geometry {
            SemanticGeometry::Text { position, text, .. } => {
                Some((entity.clone(), *position, text.clone()))
            }
            _ => None,
        })
        .expect("marker label");
    assert_eq!(label.2, "A");
    assert_eq!(label.0.space, SpaceId::Paper(layout_id));
    assert_eq!(label.0.layer, mark.id);
    assert_eq!(label.0.draw_order, 9610);
    // Parent viewport maps model bounds (0,0)-(100,60) into the left band
    // (30,60)-(150,190): paper = (90,125) + (model - (50,30)) * 1.08. The
    // ellipse's 45° rim point (50 + 30/sqrt(2), 30 + 20/sqrt(2)) maps to
    // (112.91026, 140.27351), then the A label moves 2 mm out along the 45°
    // diagonal.
    assert!(
        (label.1.x - 114.32447327281724).abs() < 1e-6
            && (label.1.y - 141.68772003600253).abs() < 1e-6,
        "{:?}",
        label.1
    );
    let layout = drawing.layout(layout_id).expect("sheet");
    assert_eq!(layout.viewports[0].layer_overrides.get(&mark.id), None);
    assert_eq!(
        layout.viewports[1].layer_overrides.get(&mark.id),
        Some(&true)
    );
    execute(&mut app, &mut session, CommandId::Undo);
    let drawing = app.workspace.documents[&DocumentId(1)].drawing.clone();
    assert!(!drawing
        .layers()
        .any(|layer| layer.name.starts_with("DETAILMARK_")));
}

#[test]
fn ellipse_detail_after_a_side_view_takes_the_right_bottom_band() {
    let (mut app, mut session) = ellipse_app();
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    app.execute(
        &mut session,
        Command {
            schema_version: 1,
            id: CommandId::DrawView,
            document: DocumentId(1),
            viewport: ViewportId(1),
            payload: CommandPayload::DrawingView(crate::DrawingViewInput {
                direction: "FRONT".into(),
                scale: 1.0,
                rotate: None,
                hidden: false,
            }),
        },
    )
    .expect("side view");
    detail_ellipse(&mut app, &mut session, 50.0, 30.0, 30.0, 20.0).expect("ellipse detail");
    let drawing = app.workspace.documents[&DocumentId(1)].drawing.clone();
    let (layout_id, _) = sheet(&app);
    let layout = drawing.layout(layout_id).expect("sheet");
    assert_eq!(layout.viewports.len(), 3, "base + side + detail viewports");
    assert!(layout.viewports[1]
        .clip
        .iter()
        .all(|point| point.y >= 128.0 - 1e-9));
    let detail_layer = drawing
        .layers()
        .find(|layer| layer.name.starts_with("DETAIL_"))
        .expect("detail layer");
    let mark_layer = drawing
        .layers()
        .find(|layer| layer.name.starts_with("DETAILMARK_"))
        .expect("marker layer");
    assert_eq!(
        layout.viewports[2].layer_overrides.get(&detail_layer.id),
        None
    );
    assert_eq!(
        layout.viewports[1].layer_overrides.get(&detail_layer.id),
        Some(&true)
    );
    assert_eq!(
        layout.viewports[0].layer_overrides.get(&mark_layer.id),
        None
    );
    assert_eq!(
        layout.viewports[1].layer_overrides.get(&mark_layer.id),
        Some(&true)
    );
    assert_eq!(
        layout.viewports[2].layer_overrides.get(&mark_layer.id),
        Some(&true)
    );
    assert!(layout.viewports[2]
        .clip
        .iter()
        .all(|point| point.y <= 120.0 + 1e-9));
}

#[test]
fn ellipse_detail_refuses_invalid_axes_and_empty_areas_without_writing() {
    let (mut app, mut session) = ellipse_app();
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    let (layout_id, _) = sheet(&app);
    let before = app.workspace.documents[&DocumentId(1)].drawing.revision();
    let entities_before = app.workspace.documents[&DocumentId(1)]
        .drawing
        .entities()
        .count();
    let layers_before = app.workspace.documents[&DocumentId(1)]
        .drawing
        .layers()
        .count();
    let invalid = [
        (50.0, 30.0, 0.0, 20.0, "drawing.detail_ellipse"),
        (50.0, 30.0, 30.0, 0.0, "drawing.detail_ellipse"),
        (50.0, 30.0, -30.0, 20.0, "drawing.detail_ellipse"),
        (50.0, 30.0, 30.0, -20.0, "drawing.detail_ellipse"),
        (50.0, 30.0, f64::NAN, 20.0, "drawing.detail_ellipse"),
        (50.0, 30.0, 30.0, f64::INFINITY, "drawing.detail_ellipse"),
        (50.0, 30.0, 10_000.5, 20.0, "drawing.detail_ellipse"),
        (f64::NAN, 30.0, 30.0, 20.0, "drawing.detail_center"),
        (50.0, f64::INFINITY, 30.0, 20.0, "drawing.detail_center"),
    ];
    for (cx, cy, rx, ry, code) in invalid {
        let error = detail_ellipse(&mut app, &mut session, cx, cy, rx, ry)
            .expect_err("invalid ellipse refused");
        let text = format!("{error}");
        assert!(text.contains(code), "{text}");
        let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
        assert_eq!(
            drawing.revision(),
            before,
            "no write for {cx} {cy} {rx} {ry}"
        );
        assert_eq!(drawing.entities().count(), entities_before);
        assert_eq!(drawing.layers().count(), layers_before);
        assert_eq!(drawing.layout(layout_id).expect("sheet").viewports.len(), 1);
    }
    // A valid ellipse that contains no model geometry is an empty area.
    let error =
        detail_ellipse(&mut app, &mut session, 500.0, 500.0, 5.0, 5.0).expect_err("empty ellipse");
    let text = format!("{error}");
    assert!(text.contains("drawing.detail_empty"), "{text}");
    assert!(
        text.contains(
            "the detail ellipse contains no model LINE/POLYLINE/CIRCLE/ARC/ELLIPSE/SPLINE/POINT geometry"
        ),
        "{text}"
    );
    let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
    assert_eq!(
        drawing.revision(),
        before,
        "an empty ellipse writes nothing"
    );
    assert!(!drawing
        .layers()
        .any(|layer| layer.name.starts_with("DETAIL_")));
}

#[test]
fn ellipse_detail_requires_an_active_paper_sheet() {
    let (mut app, mut session) = ellipse_app();
    let error =
        detail_ellipse(&mut app, &mut session, 50.0, 30.0, 30.0, 20.0).expect_err("no sheet");
    assert!(format!("{error}").contains("drawing.no_sheet"), "{error}");
}

#[test]
fn ellipse_detail_takes_a_view_slot_and_keeps_the_shared_three_view_limit() {
    let (mut app, mut session) = ellipse_app();
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    let (layout_id, _) = sheet(&app);
    detail_ellipse(&mut app, &mut session, 50.0, 30.0, 30.0, 20.0).expect("ellipse detail");
    detail_rect(&mut app, &mut session, 20.0, 10.0, 60.0, 40.0).expect("rect detail");
    let drawing = app.workspace.documents[&DocumentId(1)].drawing.clone();
    assert_eq!(drawing.layout(layout_id).expect("sheet").viewports.len(), 3);
    let error = detail_circle(&mut app, &mut session, 75.0, 40.0, 18.0).expect_err("fourth view");
    assert!(
        format!("{error}").contains("drawing.detail_limit"),
        "{error}"
    );
    // Undoing the two details returns to a single viewport and removes both
    // detail and marker layers.
    execute(&mut app, &mut session, CommandId::Undo);
    execute(&mut app, &mut session, CommandId::Undo);
    let drawing = app.workspace.documents[&DocumentId(1)].drawing.clone();
    assert_eq!(drawing.layout(layout_id).expect("sheet").viewports.len(), 1);
    assert!(!drawing
        .layers()
        .any(|layer| layer.name.starts_with("DETAIL_") || layer.name.starts_with("DETAILMARK_")));
}
