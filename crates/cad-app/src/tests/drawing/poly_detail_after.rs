
#[test]
fn poly_detail_after_a_side_view_takes_the_right_bottom_band() {
    let (mut app, mut session) = poly_app();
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
    detail_poly(&mut app, &mut session, triangle()).expect("poly detail");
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
fn poly_detail_refuses_invalid_polygons_and_empty_areas_without_writing() {
    let (mut app, mut session) = poly_app();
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
    let invalid: Vec<Vec<[f64; 2]>> = vec![
        // fewer than three vertices
        vec![[0.0, 0.0], [10.0, 0.0]],
        // non-finite coordinate
        vec![[0.0, 0.0], [10.0, f64::NAN], [0.0, 10.0]],
        // repeated adjacent vertex
        vec![[0.0, 0.0], [10.0, 0.0], [10.0, 0.0], [0.0, 10.0]],
        // closing edge repeats the first vertex
        vec![[0.0, 0.0], [10.0, 0.0], [0.0, 10.0], [0.0, 0.0]],
        // zero area (collinear)
        vec![[0.0, 0.0], [10.0, 0.0], [20.0, 0.0]],
        // self-intersecting bowtie with nonzero signed area
        vec![[0.0, 0.0], [40.0, 0.0], [10.0, 40.0], [40.0, 40.0]],
        // adjacent edges fold back and overlap past the shared vertex
        vec![[0.0, 0.0], [20.0, 0.0], [10.0, 0.0], [10.0, 10.0]],
    ];
    for vertices in invalid {
        let error = detail_poly(&mut app, &mut session, vertices.clone())
            .expect_err("invalid polygon refused");
        let text = format!("{error}");
        assert!(text.contains("drawing.detail_poly"), "{text}");
        assert!(text.contains("not a simple polygon"), "{text}");
        let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
        assert_eq!(drawing.revision(), before, "no write for {vertices:?}");
        assert_eq!(drawing.entities().count(), entities_before);
        assert_eq!(drawing.layers().count(), layers_before);
        assert_eq!(drawing.layout(layout_id).expect("sheet").viewports.len(), 1);
    }
    // A valid triangle that contains no model geometry is an empty area.
    let outside = vec![[200.0, 200.0], [260.0, 200.0], [200.0, 250.0]];
    let error = detail_poly(&mut app, &mut session, outside).expect_err("empty polygon");
    assert!(
        format!("{error}").contains("drawing.detail_empty"),
        "{error}"
    );
    let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
    assert_eq!(
        drawing.revision(),
        before,
        "an empty polygon writes nothing"
    );
    assert!(!drawing
        .layers()
        .any(|layer| layer.name.starts_with("DETAIL_")));
}

#[test]
fn poly_detail_requires_an_active_paper_sheet() {
    let (mut app, mut session) = poly_app();
    let error = detail_poly(&mut app, &mut session, triangle()).expect_err("no sheet");
    assert!(format!("{error}").contains("drawing.no_sheet"), "{error}");
}

#[test]
fn circle_and_rect_details_keep_their_messages_and_share_the_three_view_limit() {
    let (mut app, mut session) = poly_app();
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    let outcome = detail_circle(&mut app, &mut session, 75.0, 40.0, 18.0).expect("circle detail");
    let drawing = app.workspace.documents[&DocumentId(1)].drawing.clone();
    let detail_layer = drawing
        .layers()
        .find(|layer| layer.name.starts_with("DETAIL_"))
        .expect("circle detail layer")
        .clone();
    let mark_layer = drawing
        .layers()
        .find(|layer| layer.name.starts_with("DETAILMARK_"))
        .expect("circle marker layer")
        .clone();
    let detail_rows = drawing
        .entities()
        .filter(|entity| entity.layer == detail_layer.id)
        .count()
        + 1;
    let mark_rows = drawing
        .entities()
        .filter(|entity| entity.layer == mark_layer.id)
        .count();
    assert_eq!(
        outcome.diagnostics[0].message,
        format!(
            "DETAILVIEW: added a {} detail view ({} rows) from the top model projected into the \
             circle and a {} parent detail marker ({} rows: boundary circle and A label); \
             non-circular boundaries, side-view details and associative updates are NOT \
             IMPLEMENTED",
            detail_layer.name, detail_rows, mark_layer.name, mark_rows
        )
    );
    // A rectangular detail still fits as the third view.
    let outcome = detail_rect(&mut app, &mut session, 20.0, 10.0, 60.0, 40.0).expect("rect detail");
    let drawing = app.workspace.documents[&DocumentId(1)].drawing.clone();
    let rect_detail_layer = drawing
        .layers()
        .find(|layer| layer.name.starts_with("DETAIL_") && layer.id != detail_layer.id)
        .expect("rect detail layer")
        .clone();
    let rect_mark_layer = drawing
        .layers()
        .find(|layer| layer.name.starts_with("DETAILMARK_") && layer.id != mark_layer.id)
        .expect("rect marker layer")
        .clone();
    let rect_detail_rows = drawing
        .entities()
        .filter(|entity| entity.layer == rect_detail_layer.id)
        .count()
        + 1;
    let rect_mark_rows = drawing
        .entities()
        .filter(|entity| entity.layer == rect_mark_layer.id)
        .count();
    assert_eq!(
        outcome.diagnostics[0].message,
        format!(
            "DETAILVIEW RECT: added a {} detail view ({} rows) from the top model projected into \
             the rectangle and a {} parent detail marker ({} rows: boundary rectangle and B label); \
             rotated or rounded boundaries, side-view details and associative updates are NOT \
             IMPLEMENTED",
            rect_detail_layer.name, rect_detail_rows, rect_mark_layer.name, rect_mark_rows
        )
    );
    let (layout_id, _) = sheet(&app);
    assert_eq!(drawing.layout(layout_id).expect("sheet").viewports.len(), 3);
    // A polygon detail is refused by the shared three-view limit.
    let error = detail_poly(&mut app, &mut session, triangle()).expect_err("fourth view");
    assert!(
        format!("{error}").contains("drawing.detail_limit"),
        "{error}"
    );
}
