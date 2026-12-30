//! `SHEETFORMAT <format> ALL` context boundaries: the single-token command
//! still targets only the active layout; `ALL` needs no active paper sheet,
//! refuses a document with no layout, and keeps every sheet's viewport.

use super::sheet_format_all::{
    assert_template_no_residue, drawing, execute, make_with_format, multi_layout_app, paper_lines,
    rectangle, revision, sheet_app, sheetformat, sheetformat_all, template, text_at, undo_depth,
    viewport_clips,
};
use super::*;
use crate::app_drawing_sheet::sheet_size;
use crate::tests::inquiry::app_from_builder;
use cad_db::{DrawingDatabaseBuilder, Layer};
use cad_domain::{DatabaseId, LayerId, LayoutId, Revision, SpaceId};

#[test]
fn single_format_sheetformat_still_targets_only_the_active_layout() {
    let active = LayoutId(1);
    let other = LayoutId(2);
    let (mut app, mut session) = multi_layout_app(&[
        (1, "Active", template(SheetFormat::A4)),
        (2, "Other", template(SheetFormat::A3)),
    ]);
    let other_lines_before = paper_lines(&app, other);
    let before_revision = revision(&app);
    let before_undo = undo_depth(&app);

    let outcome = sheetformat(&mut app, &mut session, SheetFormat::A2).expect("single A2");

    assert_eq!(outcome.objects.len(), 14, "only the active sheet's lines");
    assert_eq!(revision(&app), Revision(before_revision.0 + 1));
    assert_eq!(undo_depth(&app), before_undo + 1);
    assert!(outcome.diagnostics.iter().any(|diagnostic| {
        diagnostic.code == "drawing.sheet_format"
            && diagnostic.message.contains("A4 -> A2 on layout 1")
    }));
    assert_template_no_residue(&app, active, SheetFormat::A2);
    assert_eq!(
        paper_lines(&app, other),
        other_lines_before,
        "the non-active layout is untouched"
    );
    assert_eq!(
        crate::current_sheet_format(drawing(&app), other),
        Some(SheetFormat::A3)
    );
    assert_eq!(
        session.active_space,
        SpaceId::Paper(active),
        "the active layout is still the active sheet"
    );
}

#[test]
fn all_runs_without_an_active_paper_sheet_and_leaves_model_space_active() {
    let (mut app, mut session) = multi_layout_app(&[
        (1, "Sheet1", template(SheetFormat::A4)),
        (2, "Sheet2", template(SheetFormat::A3)),
    ]);
    session.active_space = SpaceId::Model;
    let before_revision = revision(&app);
    let before_undo = undo_depth(&app);

    let outcome =
        sheetformat_all(&mut app, &mut session, SheetFormat::A2).expect("ALL from model space");

    assert_eq!(outcome.objects.len(), 28, "2 x 14 target lines");
    assert_eq!(revision(&app), Revision(before_revision.0 + 1));
    assert_eq!(undo_depth(&app), before_undo + 1);
    assert_eq!(
        session.active_space,
        SpaceId::Model,
        "the active space is not switched to a sheet"
    );
    assert_template_no_residue(&app, LayoutId(1), SheetFormat::A2);
    assert_template_no_residue(&app, LayoutId(2), SheetFormat::A2);

    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("undo");
    assert_eq!(undo_depth(&app), before_undo);
    assert_eq!(revision(&app), Revision(before_revision.0 + 2));
    assert_eq!(session.active_space, SpaceId::Model);
    assert_template_no_residue(&app, LayoutId(1), SheetFormat::A4);
    assert_template_no_residue(&app, LayoutId(2), SheetFormat::A3);
}

#[test]
fn all_refuses_a_document_with_no_layout_without_writing() {
    let mut b = DrawingDatabaseBuilder::new(DatabaseId(1));
    b.insert_layer(Layer {
        id: LayerId(0),
        name: "0".into(),
        visible: true,
    })
    .unwrap();
    let (mut app, mut session, _) = app_from_builder(b);
    assert_eq!(drawing(&app).layouts().count(), 0);
    let before_revision = revision(&app);
    let before_undo = undo_depth(&app);
    let before_entities = drawing(&app).entity_count();

    let error = sheetformat_all(&mut app, &mut session, SheetFormat::A2).expect_err("no layout");
    let text = format!("{error}");
    assert!(text.contains("drawing.no_sheet"), "{text}");
    assert!(
        text.contains("at least one drawing layout"),
        "layout-free refusal message: {text}"
    );
    assert_eq!(revision(&app), before_revision, "zero writes");
    assert_eq!(undo_depth(&app), before_undo, "no undo record");
    assert_eq!(drawing(&app).entity_count(), before_entities);
}

#[test]
fn all_migrates_makedrawing_sheets_and_keeps_every_viewport() {
    let (mut app, mut session) = sheet_app(rectangle(10));
    make_with_format(&mut app, &mut session, SheetFormat::A4);
    execute(
        &mut app,
        &mut session,
        CommandId::NewSheet,
        CommandPayload::SheetFormat(SheetFormat::A3),
    )
    .expect("NEWSHEET A3");
    let layout_ids: Vec<LayoutId> = drawing(&app).layouts().map(|layout| layout.id).collect();
    assert_eq!(layout_ids.len(), 2, "two sheets");
    let first = layout_ids[0];
    let second = layout_ids[1];
    assert_eq!(
        session.active_space,
        SpaceId::Paper(second),
        "NEWSHEET switches to the new sheet"
    );
    assert_eq!(
        crate::current_sheet_format(drawing(&app), first),
        Some(SheetFormat::A4)
    );
    assert_eq!(
        crate::current_sheet_format(drawing(&app), second),
        Some(SheetFormat::A3)
    );
    let viewports1 = viewport_clips(&app, first);
    let viewports2 = viewport_clips(&app, second);
    assert_eq!(viewports1.len(), 1, "MAKEDRAWING viewport");
    assert_eq!(viewports2.len(), 1, "NEWSHEET viewport");
    let fields_before: Vec<Vec<(String, String)>> = layout_ids
        .iter()
        .map(|layout| {
            crate::drawing_title_fields(drawing(&app), *layout)
                .iter()
                .map(|field| (field.field.clone(), field.value.clone()))
                .collect()
        })
        .collect();
    let before_revision = revision(&app);
    let before_undo = undo_depth(&app);
    let before_entities = drawing(&app).entity_count();

    let outcome = sheetformat_all(&mut app, &mut session, SheetFormat::A2).expect("ALL A2");

    assert!(outcome.changes.is_some());
    assert_eq!(
        outcome.objects.len(),
        44,
        "2 x 14 lines plus 2 x 8 moved default title texts"
    );
    assert_eq!(revision(&app), Revision(before_revision.0 + 1));
    assert_eq!(undo_depth(&app), before_undo + 1);
    assert_eq!(
        session.active_space,
        SpaceId::Paper(second),
        "the active sheet is not switched"
    );
    for (layout, before) in layout_ids.iter().zip(&fields_before) {
        assert_template_no_residue(&app, *layout, SheetFormat::A2);
        assert_eq!(sheet_size(drawing(&app), *layout), (594.0, 420.0));
        let fields: Vec<(String, String)> = crate::drawing_title_fields(drawing(&app), *layout)
            .iter()
            .map(|field| (field.field.clone(), field.value.clone()))
            .collect();
        assert_eq!(&fields, before, "title text values are preserved");
    }
    assert_eq!(
        viewport_clips(&app, first),
        viewports1,
        "the first sheet's viewport keeps its coordinates"
    );
    assert_eq!(
        viewport_clips(&app, second),
        viewports2,
        "the second sheet's viewport keeps its coordinates"
    );
    assert_eq!(
        text_at(&app, first, 467.0, 33.0).as_deref(),
        Some("YACR DRAWING"),
        "the default title moved to the A2 anchor"
    );
    assert_eq!(
        text_at(&app, second, 467.0, 33.0).as_deref(),
        Some("YACR DRAWING"),
        "the default title moved to the A2 anchor"
    );
    for layout in [first, second] {
        assert_eq!(
            text_at(&app, layout, 530.0, 15.0).as_deref(),
            Some("PROJECT"),
            "the default project moved to the A2 anchor"
        );
        assert_eq!(
            text_at(&app, layout, 530.0, 24.0).as_deref(),
            Some("AUTHOR"),
            "the default author moved to the A2 anchor"
        );
        assert_eq!(
            text_at(&app, layout, 467.0, 42.0).as_deref(),
            Some("PROJECT NO."),
            "the default project number moved to the A2 anchor"
        );
        assert_eq!(
            text_at(&app, layout, 467.0, 24.0).as_deref(),
            Some("CLIENT"),
            "the default client moved to the A2 anchor"
        );
        assert_eq!(
            text_at(&app, layout, 530.0, 42.0).as_deref(),
            Some("ISSUE DATE"),
            "the default issue date moved to the A2 anchor"
        );
    }

    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("undo");
    assert_eq!(undo_depth(&app), before_undo);
    assert_eq!(revision(&app), Revision(before_revision.0 + 2));
    assert_eq!(drawing(&app).entity_count(), before_entities);
    assert_template_no_residue(&app, first, SheetFormat::A4);
    assert_template_no_residue(&app, second, SheetFormat::A3);
    assert_eq!(viewport_clips(&app, first), viewports1);
    assert_eq!(viewport_clips(&app, second), viewports2);
    assert_eq!(session.active_space, SpaceId::Paper(second));
}
