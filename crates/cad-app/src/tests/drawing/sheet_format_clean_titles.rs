//! `SHEETFORMAT` title-rule tests: stale standard-anchor texts and the
//! absent-source fallback that keeps the cleanup idempotent.
//!
//! Each field keeps one TEXT, moved to the target anchor when needed: the
//! first at the old anchor wins, else the first already at the target anchor,
//! else the first at any standard anchor; every other standard-anchor TEXT
//! for that field is deleted.

use super::sheet_format_clean::{
    add_title_text, add_titles, assert_only_template, assert_titles_at, assert_unchanged_noop,
    drawing, execute, layout_app, revision, sheetformat, template, text_at, texts_of, undo_depth,
};
use super::*;
use crate::drawing_title::DrawingTitleField;
use cad_domain::{LayoutId, Revision};

#[test]
fn same_format_absent_source_moves_stale_other_anchor_title_to_target() {
    let (mut app, mut session) = layout_app(&template(SheetFormat::A4));
    let layout = LayoutId(1);
    add_title_text(
        &mut app,
        layout,
        DrawingTitleField::Title,
        594.0,
        "A2 TITLE",
    );
    assert_eq!(
        text_at(&app, layout, 467.0, 33.0).as_deref(),
        Some("A2 TITLE")
    );
    assert_eq!(
        crate::current_sheet_format(drawing(&app), layout),
        Some(SheetFormat::A4)
    );
    let before_revision = revision(&app);
    let before_undo = undo_depth(&app);
    let before_entities = drawing(&app).entity_count();

    let outcome = sheetformat(&mut app, &mut session, SheetFormat::A4).expect("clean A4");

    assert!(
        outcome.changes.is_some(),
        "the stale anchor text is cleaned"
    );
    assert_eq!(
        outcome.objects.len(),
        15,
        "14 target lines plus the moved title text"
    );
    assert_eq!(revision(&app), Revision(before_revision.0 + 1));
    assert_eq!(undo_depth(&app), before_undo + 1);
    assert!(outcome.diagnostics.iter().any(|diagnostic| {
        diagnostic.code == "drawing.sheet_format"
            && diagnostic.message.contains("A4 -> A4")
            && diagnostic.message.contains("1 title text rows moved")
    }));
    assert_only_template(&app, layout, SheetFormat::A4);
    assert_eq!(texts_of(&app, layout).len(), 1);
    assert_eq!(
        text_at(&app, layout, 170.0, 33.0).as_deref(),
        Some("A2 TITLE"),
        "the absent-source field moves its standard-anchor text to the target"
    );
    assert_eq!(text_at(&app, layout, 467.0, 33.0), None);
    assert_eq!(drawing(&app).entity_count(), before_entities);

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
    assert_only_template(&app, layout, SheetFormat::A4);

    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("undo");
    assert_eq!(
        text_at(&app, layout, 467.0, 33.0).as_deref(),
        Some("A2 TITLE"),
        "undo restores the old standard anchor"
    );
    assert_eq!(text_at(&app, layout, 170.0, 33.0), None);
    assert_only_template(&app, layout, SheetFormat::A4);
}

#[test]
fn same_format_target_title_is_kept_and_other_anchor_stale_is_deleted() {
    let (mut app, mut session) = layout_app(&template(SheetFormat::A4));
    let layout = LayoutId(1);
    add_title_text(
        &mut app,
        layout,
        DrawingTitleField::Title,
        297.0,
        "A4 TITLE",
    );
    add_title_text(
        &mut app,
        layout,
        DrawingTitleField::Title,
        594.0,
        "A2 STALE",
    );
    add_title_text(
        &mut app,
        layout,
        DrawingTitleField::Title,
        420.0,
        "A3 STALE",
    );
    assert_eq!(texts_of(&app, layout).len(), 3);

    let outcome = sheetformat(&mut app, &mut session, SheetFormat::A4).expect("clean A4");

    assert!(outcome.changes.is_some());
    assert_eq!(
        outcome.objects.len(),
        14,
        "14 target lines; the target-anchor source is kept in place"
    );
    assert!(outcome.diagnostics.iter().any(|diagnostic| {
        diagnostic.code == "drawing.sheet_format"
            && diagnostic.message.contains("A4 -> A4")
            && diagnostic.message.contains("0 title text rows moved")
    }));
    assert_only_template(&app, layout, SheetFormat::A4);
    assert_eq!(texts_of(&app, layout).len(), 1);
    assert_eq!(
        text_at(&app, layout, 170.0, 33.0).as_deref(),
        Some("A4 TITLE")
    );
    assert_eq!(text_at(&app, layout, 467.0, 33.0), None);
    assert_eq!(text_at(&app, layout, 293.0, 33.0), None);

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
}

#[test]
fn cross_format_absent_source_moves_first_other_anchor_title_to_target() {
    let (mut app, mut session) = layout_app(&template(SheetFormat::A4));
    let layout = LayoutId(1);
    add_title_text(
        &mut app,
        layout,
        DrawingTitleField::Title,
        594.0,
        "A2 TITLE",
    );

    let outcome = sheetformat(&mut app, &mut session, SheetFormat::A3).expect("SHEETFORMAT A3");

    assert_eq!(
        outcome.objects.len(),
        15,
        "14 target lines plus the moved title text"
    );
    assert!(outcome.diagnostics.iter().any(|diagnostic| {
        diagnostic.code == "drawing.sheet_format"
            && diagnostic.message.contains("A4 -> A3")
            && diagnostic.message.contains("1 title text rows moved")
    }));
    assert_only_template(&app, layout, SheetFormat::A3);
    assert_eq!(texts_of(&app, layout).len(), 1);
    assert_eq!(
        text_at(&app, layout, 293.0, 33.0).as_deref(),
        Some("A2 TITLE"),
        "the first standard-anchor text moves to the new target anchor"
    );
    assert_eq!(text_at(&app, layout, 467.0, 33.0), None);
    assert_eq!(text_at(&app, layout, 170.0, 33.0), None);
    let fields = crate::drawing_title_fields(drawing(&app), layout);
    assert_eq!(
        fields
            .iter()
            .map(|field| (field.field.as_str(), field.value.as_str()))
            .collect::<Vec<_>>(),
        vec![("title", "A2 TITLE")]
    );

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
}

#[test]
fn cross_format_absent_source_keeps_target_title_and_deletes_other_anchor_stale() {
    let (mut app, mut session) = layout_app(&template(SheetFormat::A4));
    let layout = LayoutId(1);
    add_title_text(
        &mut app,
        layout,
        DrawingTitleField::Title,
        420.0,
        "A3 TITLE",
    );
    add_title_text(
        &mut app,
        layout,
        DrawingTitleField::Title,
        594.0,
        "A2 STALE",
    );
    let before_revision = revision(&app);

    let outcome = sheetformat(&mut app, &mut session, SheetFormat::A3).expect("SHEETFORMAT A3");

    assert!(outcome.changes.is_some());
    assert_eq!(
        outcome.objects.len(),
        14,
        "14 target lines; the target-anchor title text is kept in place"
    );
    assert_eq!(revision(&app), Revision(before_revision.0 + 1));
    assert!(outcome.diagnostics.iter().any(|diagnostic| {
        diagnostic.code == "drawing.sheet_format"
            && diagnostic.message.contains("A4 -> A3")
            && diagnostic.message.contains("0 title text rows moved")
    }));
    assert_only_template(&app, layout, SheetFormat::A3);
    assert_eq!(texts_of(&app, layout).len(), 1);
    assert_eq!(
        text_at(&app, layout, 293.0, 33.0).as_deref(),
        Some("A3 TITLE"),
        "the title already at the target anchor wins over other standard anchors"
    );
    assert_eq!(text_at(&app, layout, 467.0, 33.0), None);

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
}

#[test]
fn multiple_complete_frames_clean_to_either_target_format() {
    // Target A3 (the recognised format is A4, not the target): the A4 source
    // texts move to A3 and the stale A3 texts are deleted.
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
    assert_eq!(
        crate::current_sheet_format(drawing(&app), layout),
        Some(SheetFormat::A4)
    );

    let outcome = sheetformat(&mut app, &mut session, SheetFormat::A3).expect("SHEETFORMAT A3");

    assert_eq!(
        outcome.objects.len(),
        17,
        "14 target lines plus 3 moved title texts"
    );
    assert_only_template(&app, layout, SheetFormat::A3);
    assert_eq!(texts_of(&app, layout).len(), 3);
    assert_titles_at(
        &app,
        layout,
        SheetFormat::A3,
        ["A4 TITLE", "A4 SHEET", "A4 SCALE"],
    );

    // Target A4 (the recognised format, but the sheet is not clean): the A3
    // overlay is cleared and only the A4 frame and A4 title texts remain.
    let (mut app, mut session) = layout_app(&lines);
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

    let outcome = sheetformat(&mut app, &mut session, SheetFormat::A4).expect("clean A4");

    assert!(outcome.changes.is_some());
    assert_eq!(
        outcome.objects.len(),
        14,
        "14 target lines; the A4 source texts stay at the target anchors"
    );
    assert!(outcome.diagnostics.iter().any(|diagnostic| {
        diagnostic.code == "drawing.sheet_format"
            && diagnostic.message.contains("A4 -> A4")
            && diagnostic.message.contains("0 title text rows moved")
    }));
    assert_only_template(&app, layout, SheetFormat::A4);
    assert_eq!(texts_of(&app, layout).len(), 3);
    assert_titles_at(
        &app,
        layout,
        SheetFormat::A4,
        ["A4 TITLE", "A4 SHEET", "A4 SCALE"],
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
}
