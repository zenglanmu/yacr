
#[test]
fn clean_sheet_with_missing_title_fields_or_off_anchor_text_is_unchanged() {
    let layout = LayoutId(1);
    // No title text at all: a clean frame, missing fields are allowed.
    let (mut app, mut session) = layout_app(&template(SheetFormat::A4));
    let before_revision = revision(&app);
    let before_undo = undo_depth(&app);
    let before_entities = drawing(&app).entity_count();
    let outcome = sheetformat(&mut app, &mut session, SheetFormat::A4).expect("clean A4");
    assert_unchanged_noop(
        &outcome,
        &app,
        SheetFormat::A4,
        before_revision,
        before_undo,
        before_entities,
    );
    assert!(texts_of(&app, layout).is_empty());
    assert_only_template(&app, layout, SheetFormat::A4);

    // One title field present at the target anchor and a note dragged off every
    // standard anchor: still clean.
    add_title_text(
        &mut app,
        layout,
        DrawingTitleField::Title,
        297.0,
        "ONLY TITLE",
    );
    add_text_at(&mut app, layout, 20.0, 20.0, "NOTE");
    let before_revision = revision(&app);
    let before_undo = undo_depth(&app);
    let before_entities = drawing(&app).entity_count();
    let outcome = sheetformat(&mut app, &mut session, SheetFormat::A4).expect("clean A4");
    assert_unchanged_noop(
        &outcome,
        &app,
        SheetFormat::A4,
        before_revision,
        before_undo,
        before_entities,
    );
    assert_eq!(texts_of(&app, layout).len(), 2);
    assert_eq!(
        text_at(&app, layout, 170.0, 33.0).as_deref(),
        Some("ONLY TITLE")
    );
    assert_eq!(text_at(&app, layout, 20.0, 20.0).as_deref(), Some("NOTE"));
    assert_only_template(&app, layout, SheetFormat::A4);
}

#[test]
fn overlapping_same_format_frame_is_cleaned_preserving_custom_geometry() {
    let mut lines = template(SheetFormat::A4);
    lines.extend(template(SheetFormat::A3));
    let (mut app, mut session) = layout_app(&lines);
    let layout = LayoutId(1);
    add_titles(
        &mut app,
        layout,
        SheetFormat::A4,
        ["A4 TITLE", "A4 SHEET", "A4 SCALE"],
    );
    add_titles(
        &mut app,
        layout,
        SheetFormat::A3,
        ["A3 TITLE", "A3 SHEET", "A3 SCALE"],
    );
    let custom: Seg = ((60.0, 120.0), (100.0, 140.0));
    add_line(&mut app, 0, SpaceId::Paper(layout), custom);
    let layered: Seg = template(SheetFormat::A3)[0];
    add_line(&mut app, 1, SpaceId::Paper(layout), layered);
    let model: Seg = template(SheetFormat::A3)[1];
    add_line(&mut app, 0, SpaceId::Model, model);
    add_text_at(&mut app, layout, 20.0, 20.0, "NOTE");
    let model_before = model_lines(&app);
    assert_eq!(
        crate::current_sheet_format(drawing(&app), layout),
        Some(SheetFormat::A4),
        "A4 is first in SheetFormat::ALL"
    );
    assert_eq!(
        paper_lines(&app, layout).len(),
        29,
        "28 plus the custom line"
    );
    assert_eq!(
        texts_of(&app, layout).len(),
        7,
        "6 title texts plus the note"
    );
    let before_revision = revision(&app);
    let before_undo = undo_depth(&app);

    let outcome = sheetformat(&mut app, &mut session, SheetFormat::A4).expect("clean A4");

    assert!(outcome.changes.is_some(), "one validated transaction");
    assert_eq!(
        outcome.objects.len(),
        14,
        "14 target lines; the A4 source texts already sit at the target anchors"
    );
    assert_eq!(
        revision(&app),
        Revision(before_revision.0 + 1),
        "one revision"
    );
    assert_eq!(undo_depth(&app), before_undo + 1, "one undo step");
    assert!(outcome.diagnostics.iter().any(|diagnostic| {
        diagnostic.code == "drawing.sheet_format"
            && diagnostic.message.contains("A4 -> A4")
            && diagnostic
                .message
                .contains("14 border, view-frame and title-block lines replaced")
            && diagnostic.message.contains("0 title text rows moved")
    }));

    let target = template(SheetFormat::A4);
    all_present(&app, layout, &target);
    for seg in &target {
        assert_eq!(count_segment(&app, layout, *seg), 1, "{seg:?}");
    }
    for other in SheetFormat::ALL {
        if other != SheetFormat::A4 {
            none_present(&app, layout, &template(other));
        }
    }
    assert_eq!(
        paper_lines(&app, layout).len(),
        15,
        "14 target lines plus the custom layer-0 paper line"
    );
    assert!(has_segment(&app, layout, custom), "custom paper line kept");
    assert_eq!(
        lines_on(&app, layout, LayerId(1)),
        vec![layered],
        "the non-layer-0 line at a template coordinate is untouched"
    );
    assert_eq!(
        model_lines(&app),
        model_before,
        "model-space lines at template coordinates are untouched"
    );
    assert_eq!(
        texts_of(&app, layout).len(),
        4,
        "3 A4 title texts plus the off-anchor note"
    );
    assert_titles_at(
        &app,
        layout,
        SheetFormat::A4,
        ["A4 TITLE", "A4 SHEET", "A4 SCALE"],
    );
    assert_eq!(text_at(&app, layout, 20.0, 20.0).as_deref(), Some("NOTE"));
    assert_eq!(text_at(&app, layout, 293.0, 33.0), None);
    assert_eq!(text_at(&app, layout, 356.0, 33.0), None);
    assert_eq!(text_at(&app, layout, 293.0, 15.0), None);

    // Repeating the command after the cleanup is a zero-write no-op.
    let clean_revision = revision(&app);
    let clean_undo = undo_depth(&app);
    let clean_entities = drawing(&app).entity_count();
    let clean = sheetformat(&mut app, &mut session, SheetFormat::A4).expect("unchanged A4");
    assert_unchanged_noop(
        &clean,
        &app,
        SheetFormat::A4,
        clean_revision,
        clean_undo,
        clean_entities,
    );
    assert_eq!(texts_of(&app, layout).len(), 4);
}

#[test]
fn same_format_overlap_of_a_makedrawing_sheet_keeps_its_viewport() {
    let (mut app, mut session) = sheet_app(rectangle(10));
    make_with_format(&mut app, &mut session, SheetFormat::A4);
    let layout = active_layout(&session);
    for seg in template(SheetFormat::A3) {
        add_line(&mut app, 0, SpaceId::Paper(layout), seg);
    }
    add_titles(
        &mut app,
        layout,
        SheetFormat::A3,
        ["A3 TITLE", "A3 SHEET", "A3 SCALE"],
    );
    let viewports_before = viewport_clips(&app, layout);
    assert_eq!(viewports_before.len(), 1, "MAKEDRAWING writes one viewport");
    assert_eq!(paper_lines(&app, layout).len(), 28);
    assert_eq!(texts_of(&app, layout).len(), 11);

    let outcome = sheetformat(&mut app, &mut session, SheetFormat::A4).expect("clean A4");

    assert_eq!(
        outcome.objects.len(),
        14,
        "14 target lines; the default A4 title texts already sit at the target anchors"
    );
    assert!(outcome.changes.is_some(), "one validated transaction");
    assert_only_template(&app, layout, SheetFormat::A4);
    assert_eq!(
        viewport_clips(&app, layout),
        viewports_before,
        "viewports keep their coordinates"
    );
    assert_eq!(texts_of(&app, layout).len(), 8);
    assert_eq!(
        text_at(&app, layout, 170.0, 33.0).as_deref(),
        Some("YACR DRAWING"),
        "the A4 default title is kept"
    );
    assert_eq!(
        text_at(&app, layout, 233.0, 33.0).as_deref(),
        Some("SHEET 1/1"),
        "the maintained page number is kept"
    );
    assert!(text_at(&app, layout, 170.0, 15.0)
        .as_deref()
        .is_some_and(|text| text.starts_with("SCALE 1:")));
    assert_eq!(
        text_at(&app, layout, 170.0, 42.0).as_deref(),
        Some("PROJECT NO.")
    );
    assert_eq!(
        text_at(&app, layout, 170.0, 24.0).as_deref(),
        Some("CLIENT")
    );
    assert_eq!(
        text_at(&app, layout, 233.0, 42.0).as_deref(),
        Some("ISSUE DATE")
    );
    assert_eq!(text_at(&app, layout, 293.0, 33.0), None);
    assert_eq!(text_at(&app, layout, 356.0, 33.0), None);
    assert_eq!(text_at(&app, layout, 293.0, 15.0), None);

    let before_undo_of_cleanup = undo_depth(&app);
    let clean_revision = revision(&app);
    let clean_entities = drawing(&app).entity_count();
    let clean = sheetformat(&mut app, &mut session, SheetFormat::A4).expect("unchanged A4");
    assert_unchanged_noop(
        &clean,
        &app,
        SheetFormat::A4,
        clean_revision,
        before_undo_of_cleanup,
        clean_entities,
    );

    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("undo");
    assert_eq!(paper_lines(&app, layout).len(), 28, "both frames restored");
    assert_eq!(texts_of(&app, layout).len(), 11, "both title sets restored");
    assert_eq!(
        text_at(&app, layout, 170.0, 33.0).as_deref(),
        Some("YACR DRAWING")
    );
    assert_eq!(
        text_at(&app, layout, 233.0, 33.0).as_deref(),
        Some("SHEET 1/1")
    );
    assert!(text_at(&app, layout, 170.0, 15.0)
        .as_deref()
        .is_some_and(|text| text.starts_with("SCALE 1:")));
    assert_titles_at(
        &app,
        layout,
        SheetFormat::A3,
        ["A3 TITLE", "A3 SHEET", "A3 SCALE"],
    );
}

#[test]
fn missing_same_format_border_is_repaired_and_idempotent() {
    let (mut app, mut session) = sheet_app(rectangle(10));
    make_with_format(&mut app, &mut session, SheetFormat::A3);
    let layout = active_layout(&session);
    let missing = border(SheetFormat::A3)[0];
    delete_lines(&mut app, layout, &[missing]);
    let before_revision = revision(&app);
    let before_undo = undo_depth(&app);
    let before_entities = drawing(&app).entity_count();
    assert_eq!(
        crate::current_sheet_format(drawing(&app), layout),
        Some(SheetFormat::A3),
        "the remaining A3 border edges still identify A3"
    );
    assert_eq!(paper_lines(&app, layout).len(), 13);

    let outcome = sheetformat(&mut app, &mut session, SheetFormat::A3).expect("repair A3");

    assert!(outcome.changes.is_some(), "the partial frame is completed");
    assert_eq!(
        outcome.objects.len(),
        14,
        "14 target lines; the eight title texts already sit at the A3 anchors"
    );
    assert_eq!(
        revision(&app),
        Revision(before_revision.0 + 1),
        "one revision"
    );
    assert_eq!(undo_depth(&app), before_undo + 1, "one undo step");
    assert!(outcome.diagnostics.iter().any(|diagnostic| {
        diagnostic.code == "drawing.sheet_format"
            && diagnostic.message.contains("A3 -> A3")
            && diagnostic
                .message
                .contains("14 border, view-frame and title-block lines replaced")
            && diagnostic.message.contains("0 title text rows moved")
    }));
    assert!(
        has_segment(&app, layout, missing),
        "the missing border line is restored"
    );
    assert_only_template(&app, layout, SheetFormat::A3);
    assert_eq!(texts_of(&app, layout).len(), 8);
    assert_eq!(
        text_at(&app, layout, 293.0, 33.0).as_deref(),
        Some("YACR DRAWING")
    );
    assert_eq!(drawing(&app).entity_count(), before_entities + 1);

    let clean_revision = revision(&app);
    let clean_undo = undo_depth(&app);
    let clean_entities = drawing(&app).entity_count();
    let clean = sheetformat(&mut app, &mut session, SheetFormat::A3).expect("unchanged A3");
    assert_unchanged_noop(
        &clean,
        &app,
        SheetFormat::A3,
        clean_revision,
        clean_undo,
        clean_entities,
    );
    assert_only_template(&app, layout, SheetFormat::A3);

    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("undo");
    assert!(
        !has_segment(&app, layout, missing),
        "undo restores the partial frame"
    );
    assert_eq!(paper_lines(&app, layout).len(), 13);
    assert_eq!(drawing(&app).entity_count(), before_entities);
    assert_eq!(texts_of(&app, layout).len(), 8);
}

#[test]
fn duplicate_template_line_and_duplicate_title_are_cleaned() {
    let (mut app, mut session) = layout_app(&template(SheetFormat::A4));
    let layout = LayoutId(1);
    add_titles(
        &mut app,
        layout,
        SheetFormat::A4,
        ["TITLE", "SHEET 1/1", "SCALE 1:1"],
    );
    let duplicated = template(SheetFormat::A4)[0];
    add_line(&mut app, 0, SpaceId::Paper(layout), duplicated);
    add_title_text(
        &mut app,
        layout,
        DrawingTitleField::Title,
        297.0,
        "DUP TITLE",
    );
    assert_eq!(paper_lines(&app, layout).len(), 15, "one duplicated line");
    assert_eq!(count_segment(&app, layout, duplicated), 2);
    assert_eq!(texts_of(&app, layout).len(), 4, "one duplicated title text");
    let before_revision = revision(&app);
    let before_undo = undo_depth(&app);
    let before_entities = drawing(&app).entity_count();

    let outcome = sheetformat(&mut app, &mut session, SheetFormat::A4).expect("clean A4");

    assert!(outcome.changes.is_some());
    assert_eq!(
        outcome.objects.len(),
        14,
        "14 target lines; the first title copy already sits at the target anchor"
    );
    assert_eq!(revision(&app), Revision(before_revision.0 + 1));
    assert_eq!(undo_depth(&app), before_undo + 1);
    assert!(outcome.diagnostics.iter().any(|diagnostic| {
        diagnostic.code == "drawing.sheet_format"
            && diagnostic.message.contains("A4 -> A4")
            && diagnostic.message.contains("0 title text rows moved")
    }));
    assert_only_template(&app, layout, SheetFormat::A4);
    assert_eq!(count_segment(&app, layout, duplicated), 1);
    assert_eq!(texts_of(&app, layout).len(), 3);
    assert_eq!(
        text_at(&app, layout, 170.0, 33.0).as_deref(),
        Some("TITLE"),
        "the first title text is the kept source"
    );
    assert_titles_at(
        &app,
        layout,
        SheetFormat::A4,
        ["TITLE", "SHEET 1/1", "SCALE 1:1"],
    );

    let clean_revision = revision(&app);
    let clean_undo = undo_depth(&app);
    let clean_entities = drawing(&app).entity_count();
    let clean = sheetformat(&mut app, &mut session, SheetFormat::A4).expect("unchanged A4");
    assert_unchanged_noop(
        &clean,
        &app,
        SheetFormat::A4,
        clean_revision,
        clean_undo,
        clean_entities,
    );

    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("undo");
    assert_eq!(
        paper_lines(&app, layout).len(),
        15,
        "duplicate line restored"
    );
    assert_eq!(texts_of(&app, layout).len(), 4, "duplicate title restored");
    assert_eq!(drawing(&app).entity_count(), before_entities);
}
