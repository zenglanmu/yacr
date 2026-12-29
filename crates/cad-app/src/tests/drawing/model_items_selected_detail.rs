
#[test]
fn model_items_with_a_selected_detail_copy_use_the_detail_viewport_clip() {
    let entities = detail_fixture_entities();
    let (mut app, mut session) = detail_sheet(entities.clone());
    let detail_layer = layer_id(&app, "DETAIL_");
    let layout = active_layout(&session);
    {
        let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
        let row = drawing.layout(layout).expect("layout");
        assert_eq!(row.viewports.len(), 2, "MAKEDRAWING + DETAILVIEW");
        assert_eq!(
            row.viewports[0].layer_overrides.get(&detail_layer),
            Some(&true),
            "precondition: the parent viewport freezes the detail copy layer"
        );
        assert_eq!(
            row.viewports[1].layer_overrides.get(&detail_layer),
            None,
            "precondition: the detail viewport is the one showing DETAIL_*"
        );
        assert_eq!(
            row.viewports[1].layer_overrides.get(&LayerId(0)),
            Some(&true),
            "precondition: the detail viewport freezes the model layer"
        );
    }
    let copy = copy_line_id(&app, "DETAIL_");
    select(&mut session, &[copy]);
    let before_count = app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity_count();
    let before_revision = app.workspace.documents[&DocumentId(1)].drawing.revision();
    let outcome =
        execute(&mut app, &mut session, CommandId::DrawModelItems).expect("DRAWMODELITEMS");
    assert_eq!(
        outcome.objects.len(),
        16,
        "the four inner-rectangle lines x four rows"
    );
    assert_eq!(
        app.workspace.documents[&DocumentId(1)]
            .drawing
            .entity_count(),
        before_count + 16
    );
    assert_eq!(
        app.workspace.documents[&DocumentId(1)].drawing.revision(),
        Revision(before_revision.0 + 1),
        "one transaction"
    );

    let written = written_entities(&app, &outcome);
    let texts = written_texts(&written);
    assert_eq!(texts.len(), 4, "one value text per visible model line");
    for text in &texts {
        assert_eq!(text, "10.00", "inner rectangle true model length");
    }
    let detail = viewport_transform(&app, &session, 1);
    let points = written_points(&written);
    assert_inside_viewport(&points, &detail, "detail viewport clip");
    let left = viewport_transform(&app, &session, 0).paper_bounds();
    for (x, _) in &points {
        assert!(
            *x > left.1[0] + 1e-9,
            "written x {x} must be right of the parent view's clip"
        );
    }
    let ((ax, ay), (bx, by), (tx, ty)) =
        expected_dimension_line(&detail, p3(70.0, 35.0, 0.0), p3(80.0, 35.0, 0.0));
    assert_has_line(
        &written,
        (ax, ay),
        (bx, by),
        "inner bottom edge projected through the detail viewport",
    );
    assert_has_text(&written, "10.00", (tx, ty), "detail value anchor");

    let diagnostic = &outcome.diagnostics[0];
    assert_eq!(diagnostic.code, "drawing.model_items");
    assert!(
        diagnostic.message.contains("wrote 4 linear dimension(s)"),
        "{}",
        diagnostic.message
    );
    assert!(
        diagnostic.message.contains("visible model lines"),
        "{}",
        diagnostic.message
    );

    // Without a selection the first (parent) viewport covers the whole model:
    // the outer rectangle, the inner rectangle and the crossing line all fit
    // its left band, so nine lines are dimensioned.
    let (mut base_app, mut base_session) = detail_sheet(entities);
    let baseline = execute(&mut base_app, &mut base_session, CommandId::DrawModelItems)
        .expect("baseline DRAWMODELITEMS");
    assert_eq!(
        baseline.objects.len(),
        36,
        "nine model lines x four rows under the first viewport"
    );
    let base_written = written_entities(&base_app, &baseline);
    let base_texts = written_texts(&base_written);
    assert_eq!(base_texts.len(), 9);
    assert_eq!(count_text(&base_texts, "10.00"), 4);
    assert_eq!(count_text(&base_texts, "100.00"), 3);
    assert_eq!(count_text(&base_texts, "60.00"), 2);
    assert!(
        baseline.diagnostics[0]
            .message
            .contains("wrote 9 linear dimension(s)"),
        "{}",
        baseline.diagnostics[0].message
    );
}

#[test]
fn model_items_with_a_selected_section_copy_use_the_section_viewport_projection() {
    let entities = section_fixture_entities();
    let (mut app, mut session) = section_sheet(entities.clone());
    let section_layer = layer_id(&app, "SECTION_");
    let layout = active_layout(&session);
    {
        let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
        let row = drawing.layout(layout).expect("layout");
        assert_eq!(row.viewports.len(), 2, "MAKEDRAWING + SECTIONVIEW");
        assert_eq!(
            row.viewports[0].layer_overrides.get(&section_layer),
            Some(&true),
            "precondition: the parent viewport freezes the section copy layer"
        );
        assert_eq!(
            row.viewports[1].layer_overrides.get(&section_layer),
            None,
            "precondition: the section viewport is the one showing SECTION_*"
        );
        assert_eq!(
            row.viewports[1].layer_overrides.get(&LayerId(0)),
            Some(&true),
            "precondition: the section viewport freezes the model layer"
        );
    }
    let copy = copy_line_id(&app, "SECTION_");
    select(&mut session, &[copy]);
    let before_count = app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity_count();
    let before_revision = app.workspace.documents[&DocumentId(1)].drawing.revision();
    let outcome =
        execute(&mut app, &mut session, CommandId::DrawModelItems).expect("DRAWMODELITEMS");
    assert_eq!(
        outcome.objects.len(),
        16,
        "the four body-height rectangle lines x four rows; the y = 120 line \
         lies above the section viewport clip"
    );
    assert_eq!(
        app.workspace.documents[&DocumentId(1)]
            .drawing
            .entity_count(),
        before_count + 16
    );
    assert_eq!(
        app.workspace.documents[&DocumentId(1)].drawing.revision(),
        Revision(before_revision.0 + 1),
        "one transaction"
    );
    let written = written_entities(&app, &outcome);
    let texts = written_texts(&written);
    assert_eq!(texts.len(), 4);
    assert_eq!(count_text(&texts, "100.00"), 2);
    assert_eq!(count_text(&texts, "60.00"), 2);
    let section = viewport_transform(&app, &session, 1);
    let points = written_points(&written);
    assert_inside_viewport(&points, &section, "section viewport clip");
    let left = viewport_transform(&app, &session, 0).paper_bounds();
    for (x, _) in &points {
        assert!(
            *x > left.1[0] + 1e-9,
            "written x {x} must be right of the parent view's clip"
        );
    }
    let ((ax, ay), (bx, by), (tx, ty)) =
        expected_dimension_line(&section, p3(0.0, 0.0, 0.0), p3(100.0, 0.0, 0.0));
    assert_has_line(
        &written,
        (ax, ay),
        (bx, by),
        "bottom model edge projected through the section viewport",
    );
    assert_has_text(&written, "100.00", (tx, ty), "section value anchor");
    let diagnostic = &outcome.diagnostics[0];
    assert_eq!(diagnostic.code, "drawing.model_items");
    assert!(
        diagnostic.message.contains("wrote 4 linear dimension(s)"),
        "{}",
        diagnostic.message
    );
    assert!(
        diagnostic.message.contains("visible model lines"),
        "{}",
        diagnostic.message
    );

    // Without a selection the default first viewport fits the whole model
    // bounds, including the y = 120 line: all five lines are dimensioned.
    let (mut base_app, mut base_session) = section_sheet(entities);
    let baseline = execute(&mut base_app, &mut base_session, CommandId::DrawModelItems)
        .expect("baseline DRAWMODELITEMS");
    assert_eq!(
        baseline.objects.len(),
        20,
        "five model lines x four rows under the first viewport"
    );
    let base_written = written_entities(&base_app, &baseline);
    let base_texts = written_texts(&base_written);
    assert_eq!(base_texts.len(), 5);
    assert_eq!(count_text(&base_texts, "100.00"), 3);
    assert_eq!(count_text(&base_texts, "60.00"), 2);
    assert!(
        baseline.diagnostics[0]
            .message
            .contains("wrote 5 linear dimension(s)"),
        "{}",
        baseline.diagnostics[0].message
    );
}

#[test]
fn detail_copy_selection_falls_back_for_model_or_mixed_selection() {
    let entities = detail_fixture_entities();
    let (mut base_app, mut base_session) = detail_sheet(entities.clone());
    let baseline = execute(&mut base_app, &mut base_session, CommandId::DrawModelItems)
        .expect("baseline DRAWMODELITEMS");
    assert_eq!(baseline.objects.len(), 36);
    let baseline_rows = written_rows(&base_app, &baseline);

    // A top-level model entity selection keeps the first-view behavior.
    let (mut model_app, mut model_session) = detail_sheet(entities.clone());
    select(&mut model_session, &[1]);
    let model_outcome = execute(
        &mut model_app,
        &mut model_session,
        CommandId::DrawModelItems,
    )
    .expect("model selection DRAWMODELITEMS");
    assert_eq!(model_outcome.objects.len(), 36);
    assert_eq!(written_rows(&model_app, &model_outcome), baseline_rows);
    assert_eq!(
        model_outcome.diagnostics[0].message,
        baseline.diagnostics[0].message
    );

    // A detail copy mixed with a model entity declines the copy mapping.
    let (mut mixed_app, mut mixed_session) = detail_sheet(entities);
    let detail_copy = copy_line_id(&mixed_app, "DETAIL_");
    select(&mut mixed_session, &[detail_copy, 1]);
    let mixed_outcome = execute(
        &mut mixed_app,
        &mut mixed_session,
        CommandId::DrawModelItems,
    )
    .expect("mixed selection DRAWMODELITEMS");
    assert_eq!(mixed_outcome.objects.len(), 36);
    assert_eq!(written_rows(&mixed_app, &mixed_outcome), baseline_rows);
    assert_eq!(
        mixed_outcome.diagnostics[0].message,
        baseline.diagnostics[0].message
    );
}
