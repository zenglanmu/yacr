
#[test]
fn rect_detail_refuses_degenerate_rectangles_and_empty_areas_without_writing() {
    let (mut app, mut session) = rect_app();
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
    for (x1, y1, x2, y2) in [
        (60.0, 10.0, 20.0, 40.0),
        (20.0, 40.0, 60.0, 10.0),
        (20.0, 10.0, 20.0, 40.0),
        (20.0, 10.0, 60.0, 10.0),
        (20.0, 10.0, 20.0, 10.0),
        (f64::NAN, 10.0, 60.0, 40.0),
        (20.0, 10.0, f64::INFINITY, 40.0),
    ] {
        let error = detail_rect(&mut app, &mut session, x1, y1, x2, y2).expect_err("refused");
        assert!(
            format!("{error}").contains("drawing.detail_rect"),
            "{error}"
        );
        let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
        assert_eq!(
            drawing.revision(),
            before,
            "no write for ({x1}, {y1}, {x2}, {y2})"
        );
        assert_eq!(drawing.entities().count(), entities_before);
        assert_eq!(drawing.layers().count(), layers_before);
        assert_eq!(drawing.layout(layout_id).expect("sheet").viewports.len(), 1);
    }
    let error = detail_rect(&mut app, &mut session, 200.0, 200.0, 300.0, 300.0)
        .expect_err("empty rectangle");
    assert!(
        format!("{error}").contains("drawing.detail_empty"),
        "{error}"
    );
    let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
    assert_eq!(
        drawing.revision(),
        before,
        "an empty rectangle writes nothing"
    );
    assert!(!drawing
        .layers()
        .any(|layer| layer.name.starts_with("DETAIL_")));
}

#[test]
fn rect_detail_requires_an_active_paper_sheet() {
    let (mut app, mut session) = rect_app();
    let error = detail_rect(&mut app, &mut session, 20.0, 10.0, 60.0, 40.0).expect_err("no sheet");
    assert!(format!("{error}").contains("drawing.no_sheet"), "{error}");
}

#[test]
fn rect_and_circle_details_coexist_and_the_circle_message_is_unchanged() {
    let (mut app, mut session) = rect_app();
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
    // A rectangular detail still fits as the third view; a further detail is
    // refused by the shared three-view limit.
    detail_rect(&mut app, &mut session, 20.0, 10.0, 60.0, 40.0).expect("rect detail");
    let drawing = app.workspace.documents[&DocumentId(1)].drawing.clone();
    let (layout_id, _) = sheet(&app);
    assert_eq!(drawing.layout(layout_id).expect("sheet").viewports.len(), 3);
    assert_eq!(
        drawing
            .layers()
            .filter(|layer| layer.name.starts_with("DETAIL_"))
            .count(),
        2
    );
    assert_eq!(
        drawing
            .layers()
            .filter(|layer| layer.name.starts_with("DETAILMARK_"))
            .count(),
        2
    );
    let error =
        detail_rect(&mut app, &mut session, 20.0, 10.0, 60.0, 40.0).expect_err("fourth view");
    assert!(
        format!("{error}").contains("drawing.detail_limit"),
        "{error}"
    );
}
