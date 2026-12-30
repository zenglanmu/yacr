
#[test]
fn overlapping_complete_frames_migrate_to_one_target_frame_and_undo_restores_both() {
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
    assert_eq!(paper_lines(&app, layout).len(), 28);
    assert_eq!(texts_of(&app, layout).len(), 6);
    assert_eq!(
        crate::current_sheet_format(drawing(&app), layout),
        Some(SheetFormat::A4),
        "A4 is first in SheetFormat::ALL"
    );
    let before_revision = revision(&app);
    let before_undo = undo_depth(&app);

    let outcome = sheetformat(&mut app, &mut session, SheetFormat::A3).expect("SHEETFORMAT A3");

    assert_eq!(
        outcome.objects.len(),
        17,
        "14 target lines plus 3 moved texts"
    );
    assert!(outcome.changes.is_some(), "one validated transaction");
    assert_eq!(
        revision(&app),
        Revision(before_revision.0 + 1),
        "one revision"
    );
    assert_eq!(undo_depth(&app), before_undo + 1, "one undo step");
    assert!(outcome.diagnostics.iter().any(|diagnostic| {
        diagnostic.code == "drawing.sheet_format"
            && diagnostic.message.contains("A4 -> A3")
            && diagnostic
                .message
                .contains("14 border, view-frame and title-block lines replaced")
            && diagnostic.message.contains("3 title text rows moved")
    }));
    // Every standard frame line is cleared and only the target's 14 remain,
    // each once: no A4 residue, no duplicate target line, no other format.
    assert_only_template(&app, layout, SheetFormat::A3);
    assert_eq!(sheet_size(drawing(&app), layout), (420.0, 297.0));
    // The old-anchor A4 texts moved to the A3 anchors; the A3 stale texts were
    // deleted, so each field has exactly one text at the target anchor.
    assert_eq!(texts_of(&app, layout).len(), 3);
    assert_titles_at(
        &app,
        layout,
        SheetFormat::A3,
        ["A4 TITLE", "A4 SHEET", "A4 SCALE"],
    );
    assert_eq!(text_at(&app, layout, 170.0, 33.0), None);
    assert_eq!(text_at(&app, layout, 233.0, 33.0), None);
    assert_eq!(text_at(&app, layout, 170.0, 15.0), None);

    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("undo");

    assert_eq!(
        revision(&app),
        Revision(before_revision.0 + 2),
        "SHEETFORMAT and its undo each advance the revision"
    );
    assert_eq!(paper_lines(&app, layout).len(), 28, "both frames restored");
    all_present(&app, layout, &template(SheetFormat::A4));
    all_present(&app, layout, &template(SheetFormat::A3));
    assert_eq!(texts_of(&app, layout).len(), 6, "both title sets restored");
    assert_titles_at(
        &app,
        layout,
        SheetFormat::A4,
        ["A4 TITLE", "A4 SHEET", "A4 SCALE"],
    );
    assert_titles_at(
        &app,
        layout,
        SheetFormat::A3,
        ["A3 TITLE", "A3 SHEET", "A3 SCALE"],
    );
}

#[test]
fn overlapping_frames_can_migrate_to_a_third_format() {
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

    let outcome = sheetformat(&mut app, &mut session, SheetFormat::A2).expect("SHEETFORMAT A2");

    assert_eq!(
        outcome.objects.len(),
        17,
        "14 target lines plus 3 moved texts"
    );
    assert_only_template(&app, layout, SheetFormat::A2);
    assert_eq!(sheet_size(drawing(&app), layout), (594.0, 420.0));
    assert_eq!(texts_of(&app, layout).len(), 3);
    assert_titles_at(
        &app,
        layout,
        SheetFormat::A2,
        ["A4 TITLE", "A4 SHEET", "A4 SCALE"],
    );
    assert_eq!(text_at(&app, layout, 293.0, 33.0), None);
    assert_eq!(text_at(&app, layout, 356.0, 33.0), None);
    assert_eq!(text_at(&app, layout, 293.0, 15.0), None);
}

#[test]
fn draw_order_of_the_overlapping_frames_does_not_change_the_result() {
    // A3 lines and texts are added first; A4 still wins recognition because it
    // is first in SheetFormat::ALL.
    let mut lines = template(SheetFormat::A3);
    lines.extend(template(SheetFormat::A4));
    let (mut app, mut session) = layout_app(&lines);
    let layout = LayoutId(1);
    add_titles(
        &mut app,
        layout,
        SheetFormat::A3,
        ["A3 TITLE", "A3 SHEET", "A3 SCALE"],
    );
    add_titles(
        &mut app,
        layout,
        SheetFormat::A4,
        ["A4 TITLE", "A4 SHEET", "A4 SCALE"],
    );
    assert_eq!(
        crate::current_sheet_format(drawing(&app), layout),
        Some(SheetFormat::A4)
    );

    sheetformat(&mut app, &mut session, SheetFormat::A3).expect("SHEETFORMAT A3");

    assert_only_template(&app, layout, SheetFormat::A3);
    assert_eq!(texts_of(&app, layout).len(), 3);
    assert_titles_at(
        &app,
        layout,
        SheetFormat::A3,
        ["A4 TITLE", "A4 SHEET", "A4 SCALE"],
    );
}

#[test]
fn same_format_overlap_is_cleaned_to_one_target_frame() {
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
    let before_revision = revision(&app);
    let before_undo = undo_depth(&app);

    let outcome = sheetformat(&mut app, &mut session, SheetFormat::A4).expect("clean A4");

    // The sheet is recognised as A4 but is not clean: the overlaid A3 frame is
    // residue and the A3 title texts are stale, so the same migration runs.
    assert!(outcome.changes.is_some(), "one validated transaction");
    assert_eq!(
        outcome.objects.len(),
        14,
        "14 target lines plus 3 source texts already at the A4 anchors"
    );
    assert_eq!(
        revision(&app),
        Revision(before_revision.0 + 1),
        "one revision"
    );
    assert_eq!(undo_depth(&app), before_undo + 1, "one undo step");
    assert_only_template(&app, layout, SheetFormat::A4);
    assert_eq!(texts_of(&app, layout).len(), 3);
    assert_titles_at(
        &app,
        layout,
        SheetFormat::A4,
        ["A4 TITLE", "A4 SHEET", "A4 SCALE"],
    );
    assert_eq!(text_at(&app, layout, 293.0, 33.0), None);
}

#[test]
fn complete_frame_plus_a_partial_target_edge_migrates_to_one_target_frame() {
    let mut lines = template(SheetFormat::A4);
    // Only the top border edge of A3 is already drawn (a partial frame).
    lines.push(template(SheetFormat::A3)[2]);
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
    assert_eq!(
        crate::current_sheet_format(drawing(&app), layout),
        Some(SheetFormat::A4)
    );
    assert!(
        has_segment(&app, layout, template(SheetFormat::A3)[2]),
        "the partial A3 target edge is present before migration"
    );
    assert_eq!(paper_lines(&app, layout).len(), 15);

    let outcome = sheetformat(&mut app, &mut session, SheetFormat::A3).expect("SHEETFORMAT A3");

    assert_eq!(
        outcome.objects.len(),
        17,
        "14 target lines plus 3 moved texts"
    );
    // The A4 frame, the partial A3 edge and the stale A3 texts are all gone;
    // the target writes 14 non-duplicated A3 lines.
    assert_only_template(&app, layout, SheetFormat::A3);
    assert_eq!(texts_of(&app, layout).len(), 3);
    assert_titles_at(
        &app,
        layout,
        SheetFormat::A3,
        ["A4 TITLE", "A4 SHEET", "A4 SCALE"],
    );
}

#[test]
fn a_field_without_old_anchor_source_moves_its_standard_anchor_text_to_the_target() {
    let (mut app, mut session) = layout_app(&template(SheetFormat::A4));
    let layout = LayoutId(1);
    // Title and Scale have A4 sources; Sheet has no A4 anchor text, only a
    // hand-placed A2-anchor text (a standard anchor, so not clean and moved).
    add_title_text(&mut app, layout, DrawingTitleField::Title, 297.0, "T");
    add_title_text(&mut app, layout, DrawingTitleField::Scale, 297.0, "S");
    add_title_text(
        &mut app,
        layout,
        DrawingTitleField::Sheet,
        594.0,
        "A2 SHEET",
    );
    assert_eq!(
        text_at(&app, layout, 530.0, 33.0).as_deref(),
        Some("A2 SHEET")
    );

    sheetformat(&mut app, &mut session, SheetFormat::A3).expect("SHEETFORMAT A3");

    assert_only_template(&app, layout, SheetFormat::A3);
    assert_eq!(
        texts_of(&app, layout).len(),
        3,
        "no text deleted or invented at the target anchors"
    );
    assert_eq!(text_at(&app, layout, 293.0, 33.0).as_deref(), Some("T"));
    assert_eq!(text_at(&app, layout, 293.0, 15.0).as_deref(), Some("S"));
    assert_eq!(
        text_at(&app, layout, 356.0, 33.0).as_deref(),
        Some("A2 SHEET"),
        "the field with no old-anchor source moves its standard-anchor text"
    );
    assert_eq!(text_at(&app, layout, 530.0, 33.0), None);
    assert_eq!(text_at(&app, layout, 233.0, 33.0), None);
    let fields = crate::drawing_title_fields(drawing(&app), layout);
    assert_eq!(
        fields
            .iter()
            .map(|field| (field.field.as_str(), field.value.as_str()))
            .collect::<Vec<_>>(),
        vec![("title", "T"), ("sheet", "A2 SHEET"), ("scale", "S")],
        "the Sheet field now has its text at the new anchor"
    );
}

#[test]
fn source_text_moves_and_target_and_other_standard_anchor_texts_are_deleted() {
    let (mut app, mut session) = layout_app(&template(SheetFormat::A4));
    let layout = LayoutId(1);
    add_title_text(
        &mut app,
        layout,
        DrawingTitleField::Title,
        297.0,
        "SRC TITLE",
    );
    add_title_text(
        &mut app,
        layout,
        DrawingTitleField::Title,
        420.0,
        "STALE A3",
    );
    add_title_text(
        &mut app,
        layout,
        DrawingTitleField::Title,
        594.0,
        "STALE A2",
    );
    assert_eq!(texts_of(&app, layout).len(), 3);

    sheetformat(&mut app, &mut session, SheetFormat::A3).expect("SHEETFORMAT A3");

    assert_only_template(&app, layout, SheetFormat::A3);
    assert_eq!(
        texts_of(&app, layout).len(),
        1,
        "the source moved and both stale standard-anchor texts were deleted"
    );
    assert_eq!(
        text_at(&app, layout, 293.0, 33.0).as_deref(),
        Some("SRC TITLE")
    );
    assert_eq!(text_at(&app, layout, 170.0, 33.0), None);
    assert_eq!(text_at(&app, layout, 356.0, 33.0), None);
    assert_eq!(text_at(&app, layout, 467.0, 33.0), None);
}

#[test]
fn non_template_lines_other_layers_models_and_off_anchor_texts_are_kept() {
    let mut lines = template(SheetFormat::A4);
    lines.extend(template(SheetFormat::A3));
    let (mut app, mut session) = layout_app(&lines);
    let layout = LayoutId(1);
    let custom: Seg = ((60.0, 120.0), (100.0, 140.0));
    add_line(&mut app, 0, SpaceId::Paper(layout), custom);
    // A non-layer-0 paper line and a model-space line sitting exactly on target
    // template coordinates are not standard template rows and stay.
    let layered: Seg = template(SheetFormat::A3)[0];
    add_line(&mut app, 1, SpaceId::Paper(layout), layered);
    let model: Seg = template(SheetFormat::A3)[1];
    add_line(&mut app, 0, SpaceId::Model, model);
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
    add_text_at(&mut app, layout, 20.0, 20.0, "NOTE");
    let model_before = model_lines(&app);
    assert_eq!(model_before.len(), 1);

    sheetformat(&mut app, &mut session, SheetFormat::A3).expect("SHEETFORMAT A3");

    let target = template(SheetFormat::A3);
    all_present(&app, layout, &target);
    for seg in &target {
        assert_eq!(count_segment(&app, layout, *seg), 1, "{seg:?}");
    }
    for other in SheetFormat::ALL {
        if other != SheetFormat::A3 {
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
        "the non-layer-0 line at a template coordinate is not a standard template row"
    );
    assert_eq!(
        model_lines(&app),
        model_before,
        "model-space lines at template coordinates are untouched"
    );
    assert_eq!(
        texts_of(&app, layout).len(),
        4,
        "3 moved title texts plus the off-anchor note"
    );
    assert_titles_at(
        &app,
        layout,
        SheetFormat::A3,
        ["A4 TITLE", "A4 SHEET", "A4 SCALE"],
    );
    assert_eq!(
        text_at(&app, layout, 20.0, 20.0).as_deref(),
        Some("NOTE"),
        "a text dragged off every standard anchor is left alone"
    );
}

#[test]
fn overlapping_frames_keep_viewports_and_default_title_texts() {
    let (mut app, mut session) = sheet_app(rectangle(10));
    make(&mut app, &mut session);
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

    let outcome = sheetformat(&mut app, &mut session, SheetFormat::A3).expect("SHEETFORMAT A3");

    assert_eq!(
        outcome.objects.len(),
        22,
        "14 target lines plus 8 moved texts"
    );
    assert_only_template(&app, layout, SheetFormat::A3);
    assert_eq!(
        viewport_clips(&app, layout),
        viewports_before,
        "viewports keep their coordinates"
    );
    assert_eq!(sheet_size(drawing(&app), layout), (420.0, 297.0));
    assert_eq!(texts_of(&app, layout).len(), 8);
    assert_eq!(
        text_at(&app, layout, 293.0, 33.0).as_deref(),
        Some("YACR DRAWING"),
        "the A4 default title moved to the A3 anchor"
    );
    assert_eq!(
        text_at(&app, layout, 356.0, 33.0).as_deref(),
        Some("SHEET 1/1"),
        "the maintained page number moved and the A3 stale text was deleted"
    );
    assert!(text_at(&app, layout, 293.0, 15.0)
        .as_deref()
        .is_some_and(|text| text.starts_with("SCALE 1:")));
    assert_eq!(text_at(&app, layout, 356.0, 15.0).as_deref(), Some("PROJECT"));
    assert_eq!(text_at(&app, layout, 356.0, 24.0).as_deref(), Some("AUTHOR"));
    assert_eq!(
        text_at(&app, layout, 293.0, 42.0).as_deref(),
        Some("PROJECT NO.")
    );
    assert_eq!(text_at(&app, layout, 293.0, 24.0).as_deref(), Some("CLIENT"));
    assert_eq!(
        text_at(&app, layout, 356.0, 42.0).as_deref(),
        Some("ISSUE DATE")
    );
}
