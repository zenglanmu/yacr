
#[test]
fn drawview_with_only_a_display_body_and_section_copies_refuses_as_empty_without_writing() {
    let (mut app, mut session) = sheet_app(vec![box_body(10)]);
    make_sheet(&mut app, &mut session);
    section_view(&mut app, &mut session, [0.0, 30.0], [100.0, 30.0]).expect("SECTIONVIEW");
    let with_section = drawing(&app).clone();
    let section_layer = with_section
        .layers()
        .find(|layer| layer.name.starts_with("SECTION_"))
        .expect("section layer")
        .id;
    let cutmark_layer = with_section
        .layers()
        .find(|layer| layer.name.starts_with("CUTMARK_"))
        .expect("cutmark layer")
        .id;
    assert!(
        with_section
            .entities()
            .filter(|entity| entity.layer == section_layer && entity.space == SpaceId::Model)
            .count()
            >= 8,
        "SECTION_ model rows would have been projected before the copy-layer filter"
    );
    assert_eq!(
        with_section
            .entities()
            .filter(|entity| entity.layer == cutmark_layer && entity.space == SpaceId::Model)
            .count(),
        5,
        "CUTMARK_ model rows would have been projected before the copy-layer filter"
    );
    let first_sheet = with_section.layouts().next().expect("first sheet").id;

    new_sheet(&mut app, &mut session);
    let SpaceId::Paper(second_sheet) = session.active_space else {
        panic!("NEWSHEET must activate a paper sheet");
    };
    let before = drawing(&app).clone();
    let before_revision = before.revision();
    let before_entities = before.entities().count();
    let before_layers = before.layers().count();

    let error = run(
        &mut app,
        &mut session,
        CommandId::DrawView,
        drawview("FRONT"),
    )
    .expect_err("a display-only body (no exact B-rep) plus section copies has no top-model source");
    let text = format!("{error}");
    assert!(
        text.contains("drawing.view_empty"),
        "refusal code unchanged: {text}"
    );

    let after = drawing(&app).clone();
    assert_eq!(
        after.revision(),
        before_revision,
        "the empty-projection refusal writes nothing"
    );
    assert_eq!(after.entities().count(), before_entities);
    assert_eq!(after.layers().count(), before_layers);
    assert!(
        !after.layers().any(|layer| layer.name.starts_with("VIEW_")),
        "no projected-view layer is created on refusal"
    );
    assert_eq!(
        after
            .layout(second_sheet)
            .expect("second sheet")
            .viewports
            .len(),
        1,
        "the second sheet keeps its single model viewport"
    );
    assert_eq!(
        after
            .layout(first_sheet)
            .expect("first sheet")
            .viewports
            .len(),
        2,
        "the first sheet keeps its model and section viewports"
    );
}
