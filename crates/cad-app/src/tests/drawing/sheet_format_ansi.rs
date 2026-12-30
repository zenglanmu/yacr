//! ANSI sheet formats: `ANSI_A`..`ANSI_E` added to
//! `MAKEDRAWING`/`NEWSHEET`/`SHEETFORMAT`. The host enum carries the exact
//! landscape millimetre sizes, `SheetFormat::ALL` keeps the five ISO formats
//! first and appends the five ANSI formats, and the shared template geometry
//! (border, view frame and the deterministic 120 x 38 mm title block) is
//! generated from each format's width and height. Old A4-A0 coordinates and
//! diagnostics stay verbatim.

use super::sheet_format_all as all;
use super::sheet_format_clean as clean;
use super::*;
use crate::app_drawing_sheet::{sheet_size, view_region};
use cad_domain::{DocumentIdentity, LayoutId, Revision, SpaceId};

fn active_layout(session: &SessionState) -> LayoutId {
    match &session.active_space {
        SpaceId::Paper(layout) => *layout,
        other => panic!("expected an active paper sheet, got {other:?}"),
    }
}

fn paper_text_rows(app: &Application, layout: LayoutId) -> Vec<(f64, f64, String)> {
    all::drawing(app)
        .entities()
        .filter(|entity| entity.space == SpaceId::Paper(layout))
        .filter_map(|entity| match &entity.geometry {
            SemanticGeometry::Text { position, text, .. } => {
                Some((position.x, position.y, text.clone()))
            }
            _ => None,
        })
        .collect()
}

fn same_segment(actual: ((f64, f64), (f64, f64)), expected: ((f64, f64), (f64, f64))) -> bool {
    let point =
        |a: (f64, f64), b: (f64, f64)| (a.0 - b.0).abs() <= 1e-9 && (a.1 - b.1).abs() <= 1e-9;
    (point(actual.0, expected.0) && point(actual.1, expected.1))
        || (point(actual.0, expected.1) && point(actual.1, expected.0))
}

#[test]
fn ansi_formats_have_exact_tokens_sizes_and_parse_case_insensitively() {
    use crate::SheetFormat;
    assert_eq!(SheetFormat::ALL.len(), 10);
    assert_eq!(
        SheetFormat::ALL.map(|format| format.token()),
        ["A4", "A3", "A2", "A1", "A0", "ANSI_A", "ANSI_B", "ANSI_C", "ANSI_D", "ANSI_E"],
        "old ISO order first, ANSI appends last"
    );
    for (token, width, height) in [
        ("A4", 297.0, 210.0),
        ("A3", 420.0, 297.0),
        ("A2", 594.0, 420.0),
        ("A1", 841.0, 594.0),
        ("A0", 1189.0, 841.0),
        ("ANSI_A", 279.4, 215.9),
        ("ANSI_B", 431.8, 279.4),
        ("ANSI_C", 558.8, 431.8),
        ("ANSI_D", 863.6, 558.8),
        ("ANSI_E", 1117.6, 863.6),
    ] {
        let format = SheetFormat::parse(token).expect("format token");
        assert_eq!(format.token(), token);
        assert_eq!(format.width(), width, "{token} width");
        assert_eq!(format.height(), height, "{token} height");
        assert_eq!(
            SheetFormat::parse(&token.to_ascii_lowercase()),
            Some(format),
            "{token} is case-insensitive"
        );
        assert_eq!(SheetFormat::parse(&format!(" {token} ")), Some(format));
    }
    for refused in [
        "", "ANSI", "ANSI_F", "ANSI A", "ANSI_", "ANSI_AA", "ANSI_A A", "A", "A5", "A40", "A4,A3",
        "4", "A03",
    ] {
        assert_eq!(SheetFormat::parse(refused), None, "{refused:?}");
    }
    let a4 = SheetFormat::AnsiA;
    assert!(a4.width() > a4.height(), "ANSI A is landscape");
    assert_ne!(
        (a4.width(), a4.height()),
        (SheetFormat::A4.width(), SheetFormat::A4.height()),
        "ANSI A differs from ISO A4"
    );
}

#[test]
fn makedrawing_ansi_c_writes_its_exact_frame_view_region_and_title_block() {
    let (mut app, mut session) = all::sheet_app(all::rectangle(10));
    all::make_with_format(&mut app, &mut session, SheetFormat::AnsiC);
    let layout = active_layout(&session);
    let drawing = all::drawing(&app);
    assert_eq!(
        crate::current_sheet_format(drawing, layout),
        Some(SheetFormat::AnsiC)
    );
    assert_eq!(sheet_size(drawing, layout), (558.8, 431.8));
    assert_eq!(view_region(558.8, 431.8), ((30.0, 60.0), (538.8, 411.8)));
    let w = SheetFormat::AnsiC.width();
    let h = SheetFormat::AnsiC.height();
    let left = w - 130.0;
    let right = w - 10.0;
    let divider = left + 63.0;
    assert_eq!(
        all::viewport_clips(&app, layout),
        vec![vec![
            (30.0, 60.0),
            (538.8, 60.0),
            (538.8, 411.8),
            (30.0, 411.8)
        ]],
        "the projected view clips to the ANSI C view region"
    );
    clean::assert_only_template(&app, layout, SheetFormat::AnsiC);
    let lines = all::paper_lines(&app, layout);
    for (a, b) in [
        ((10.0, 10.0), (w - 10.0, 10.0)),
        ((w - 10.0, 10.0), (w - 10.0, h - 10.0)),
        ((w - 10.0, h - 10.0), (10.0, h - 10.0)),
        ((10.0, h - 10.0), (10.0, 10.0)),
        ((30.0, 60.0), (w - 20.0, 60.0)),
        ((w - 20.0, 60.0), (w - 20.0, h - 20.0)),
        ((w - 20.0, h - 20.0), (30.0, h - 20.0)),
        ((30.0, h - 20.0), (30.0, 60.0)),
        // Title block: left = width - 130, right = width - 10,
        // divider = left + 63 (120 x 38 mm on every format).
        ((left, 10.0), (right, 10.0)),
        ((right, 10.0), (right, 48.0)),
        ((right, 48.0), (left, 48.0)),
        ((left, 48.0), (left, 10.0)),
        ((left, 29.0), (right, 29.0)),
        ((divider, 10.0), (divider, 48.0)),
    ] {
        assert!(lines.contains(&(a, b)), "missing line {a:?}->{b:?}");
    }
    let texts = paper_text_rows(&app, layout);
    assert_eq!(texts.len(), 8);
    assert_eq!(texts[0], (left + 3.0, 33.0, "YACR DRAWING".to_string()));
    assert_eq!(texts[1], (left + 66.0, 33.0, "SHEET 1/1".to_string()));
    assert_eq!((texts[2].0, texts[2].1), (left + 3.0, 15.0));
    assert!(texts[2].2.starts_with("SCALE 1:"), "{}", texts[2].2);
    assert_eq!(texts[3], (left + 66.0, 15.0, "PROJECT".to_string()));
    assert_eq!(texts[4], (left + 66.0, 24.0, "AUTHOR".to_string()));
    assert_eq!(texts[5], (left + 3.0, 42.0, "PROJECT NO.".to_string()));
    assert_eq!(texts[6], (left + 3.0, 24.0, "CLIENT".to_string()));
    assert_eq!(texts[7], (left + 66.0, 42.0, "ISSUE DATE".to_string()));
}

#[test]
fn newsheet_ansi_a_appends_a_second_sheet_and_keeps_the_first_a4() {
    let (mut app, mut session) = all::sheet_app(all::rectangle(10));
    all::make_with_format(&mut app, &mut session, SheetFormat::A4);
    let first = active_layout(&session);
    let outcome = all::execute(
        &mut app,
        &mut session,
        CommandId::NewSheet,
        CommandPayload::SheetFormat(SheetFormat::AnsiA),
    )
    .expect("NEWSHEET ANSI_A");
    assert!(outcome.changes.is_some());
    let second = active_layout(&session);
    assert_ne!(first, second, "NEWSHEET appends and activates a new sheet");
    let drawing = all::drawing(&app);
    assert_eq!(
        crate::current_sheet_format(drawing, first),
        Some(SheetFormat::A4)
    );
    assert_eq!(
        crate::current_sheet_format(drawing, second),
        Some(SheetFormat::AnsiA)
    );
    assert_eq!(sheet_size(drawing, second), (279.4, 215.9));
    clean::assert_only_template(&app, second, SheetFormat::AnsiA);
    let left = SheetFormat::AnsiA.width() - 130.0;
    let texts = paper_text_rows(&app, second);
    assert_eq!(texts.len(), 8);
    assert_eq!(texts[0], (left + 3.0, 33.0, "YACR DRAWING".to_string()));
    assert_eq!(texts[1], (left + 66.0, 33.0, "SHEET 2/2".to_string()));
    assert_eq!((texts[2].0, texts[2].1), (left + 3.0, 15.0));
    assert_eq!(texts[3], (left + 66.0, 15.0, "PROJECT".to_string()));
    assert_eq!(texts[4], (left + 66.0, 24.0, "AUTHOR".to_string()));
    assert_eq!(texts[5], (left + 3.0, 42.0, "PROJECT NO.".to_string()));
    assert_eq!(texts[6], (left + 3.0, 24.0, "CLIENT".to_string()));
    assert_eq!(texts[7], (left + 66.0, 42.0, "ISSUE DATE".to_string()));
    // The first sheet keeps its A4 template and is renumbered as sheet 1/2.
    assert_eq!(all::paper_lines(&app, first).len(), 14);
    assert!(paper_text_rows(&app, first)
        .iter()
        .any(|(_, _, text)| text == "SHEET 1/2"));
}

#[test]
fn sheetformat_migrates_a4_to_ansi_b_moves_titles_is_idempotent_and_undos() {
    let (mut app, mut session) = clean::layout_app(&clean::template(SheetFormat::A4));
    let layout = LayoutId(1);
    clean::add_titles(
        &mut app,
        layout,
        SheetFormat::A4,
        ["ISO TITLE", "SHEET 1/1", "SCALE 1:2"],
    );
    let before_revision = clean::revision(&app);
    let before_undo = clean::undo_depth(&app);
    let outcome =
        clean::sheetformat(&mut app, &mut session, SheetFormat::AnsiB).expect("SHEETFORMAT ANSI_B");

    assert!(outcome.changes.is_some(), "one validated transaction");
    assert_eq!(
        outcome.objects.len(),
        17,
        "14 target lines plus 3 moved title texts"
    );
    assert_eq!(
        clean::revision(&app),
        Revision(before_revision.0 + 1),
        "one revision"
    );
    assert_eq!(clean::undo_depth(&app), before_undo + 1, "one undo step");
    assert!(outcome.diagnostics.iter().any(|diagnostic| {
        diagnostic.code == "drawing.sheet_format"
            && diagnostic.message.contains("A4 -> ANSI_B")
            && diagnostic
                .message
                .contains("14 border, view-frame and title-block lines replaced")
            && diagnostic.message.contains("3 title text rows moved")
    }));
    clean::assert_only_template(&app, layout, SheetFormat::AnsiB);
    clean::assert_titles_at(
        &app,
        layout,
        SheetFormat::AnsiB,
        ["ISO TITLE", "SHEET 1/1", "SCALE 1:2"],
    );
    for (x, y) in [(170.0, 33.0), (233.0, 33.0), (170.0, 15.0)] {
        assert_eq!(
            clean::text_at(&app, layout, x, y),
            None,
            "A4 anchor ({x},{y}) is cleared"
        );
    }
    assert_eq!(sheet_size(all::drawing(&app), layout), (431.8, 279.4));

    // Re-running the command on the clean ANSI_B sheet is a zero-write no-op.
    let clean_revision = clean::revision(&app);
    let clean_undo = clean::undo_depth(&app);
    let clean_entities = all::drawing(&app).entity_count();
    let clean_outcome =
        clean::sheetformat(&mut app, &mut session, SheetFormat::AnsiB).expect("unchanged ANSI_B");
    clean::assert_unchanged_noop(
        &clean_outcome,
        &app,
        SheetFormat::AnsiB,
        clean_revision,
        clean_undo,
        clean_entities,
    );

    // One undo restores the A4 template and its title anchors.
    all::execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("undo");
    clean::assert_only_template(&app, layout, SheetFormat::A4);
    clean::assert_titles_at(
        &app,
        layout,
        SheetFormat::A4,
        ["ISO TITLE", "SHEET 1/1", "SCALE 1:2"],
    );
}

#[test]
fn sheetformat_all_migrates_mixed_a4_ansi_a_and_ansi_e_layouts() {
    let (layout1, layout2, layout3) = (LayoutId(1), LayoutId(2), LayoutId(3));
    let (mut app, mut session) = all::multi_layout_app(&[
        (1, "A4", all::template(SheetFormat::A4)),
        (2, "ANSI A", all::template(SheetFormat::AnsiA)),
        (3, "ANSI E", all::template(SheetFormat::AnsiE)),
    ]);
    clean::add_titles(
        &mut app,
        layout1,
        SheetFormat::A4,
        ["L1 TITLE", "SHEET 1/3", "SCALE 1:1"],
    );
    clean::add_titles(
        &mut app,
        layout2,
        SheetFormat::AnsiA,
        ["L2 TITLE", "SHEET 2/3", "SCALE 1:2"],
    );
    clean::add_titles(
        &mut app,
        layout3,
        SheetFormat::AnsiE,
        ["L3 TITLE", "SHEET 3/3", "SCALE 1:3"],
    );
    let before_revision = clean::revision(&app);
    let before_undo = clean::undo_depth(&app);
    let layout3_before = all::paper_lines(&app, layout3);

    let outcome = all::sheetformat_all(&mut app, &mut session, SheetFormat::AnsiE)
        .expect("SHEETFORMAT ANSI_E ALL");

    assert!(outcome.changes.is_some(), "one validated transaction");
    assert_eq!(
        outcome.objects.len(),
        34,
        "2 x 14 target lines plus 2 x 3 moved title texts"
    );
    assert_eq!(
        clean::revision(&app),
        Revision(before_revision.0 + 1),
        "one revision for both migrated layouts"
    );
    assert_eq!(
        clean::undo_depth(&app),
        before_undo + 1,
        "one undo step for both migrated layouts"
    );
    let diagnostic = outcome
        .diagnostics
        .iter()
        .find(|diagnostic| diagnostic.code == "drawing.sheet_format")
        .expect("one summary diagnostic");
    for part in [
        "SHEETFORMAT ANSI_E ALL",
        "migrated 2 of 3 layout(s) to ANSI_E",
        "28 border, view-frame and title-block lines replaced",
        "6 title text rows moved",
        "layout 1 A4 -> ANSI_E",
        "layout 2 ANSI_A -> ANSI_E",
    ] {
        assert!(
            diagnostic.message.contains(part),
            "missing {part:?} in {}",
            diagnostic.message
        );
    }
    assert!(
        !diagnostic.message.contains("layout 3"),
        "the clean ANSI_E layout is skipped: {}",
        diagnostic.message
    );
    for layout in [layout1, layout2, layout3] {
        clean::assert_only_template(&app, layout, SheetFormat::AnsiE);
        assert_eq!(sheet_size(all::drawing(&app), layout), (1117.6, 863.6));
    }
    assert_eq!(
        all::paper_lines(&app, layout3),
        layout3_before,
        "the already-clean target layout keeps its line ids and coordinates"
    );
    clean::assert_titles_at(
        &app,
        layout1,
        SheetFormat::AnsiE,
        ["L1 TITLE", "SHEET 1/3", "SCALE 1:1"],
    );
    clean::assert_titles_at(
        &app,
        layout2,
        SheetFormat::AnsiE,
        ["L2 TITLE", "SHEET 2/3", "SCALE 1:2"],
    );
    clean::assert_titles_at(
        &app,
        layout3,
        SheetFormat::AnsiE,
        ["L3 TITLE", "SHEET 3/3", "SCALE 1:3"],
    );
}

#[test]
fn snapshot_reopen_keeps_ansi_c_format_template_and_title_texts() {
    let (mut app, mut session) = clean::layout_app(&clean::template(SheetFormat::A4));
    let layout = LayoutId(1);
    clean::add_titles(
        &mut app,
        layout,
        SheetFormat::A4,
        ["ANSI TITLE", "SHEET 1/1", "SCALE 1:4"],
    );
    clean::sheetformat(&mut app, &mut session, SheetFormat::AnsiC).expect("SHEETFORMAT ANSI_C");
    let document = &app.workspace.documents[&DocumentId(1)];
    let snapshot = document
        .drawing
        .snapshot(
            document.units.clone(),
            DocumentIdentity::Temporary(1),
            Vec::new(),
            document.drawing.revision(),
        )
        .expect("snapshot");
    let reopened = cad_db::DrawingDatabase::from_snapshot(&snapshot).expect("reopen");
    assert_eq!(
        crate::current_sheet_format(&reopened, layout),
        Some(SheetFormat::AnsiC)
    );
    assert_eq!(sheet_size(&reopened, layout), (558.8, 431.8));
    let fields = crate::drawing_title_fields(&reopened, layout);
    assert_eq!(fields.len(), 3);
    assert_eq!(fields[0].value, "ANSI TITLE");
    assert_eq!(fields[1].value, "SHEET 1/1");
    assert_eq!(fields[2].value, "SCALE 1:4");
    let lines: Vec<((f64, f64), (f64, f64))> = reopened
        .entities()
        .filter(|entity| entity.space == SpaceId::Paper(layout))
        .filter_map(|entity| match &entity.geometry {
            SemanticGeometry::Line { start, end } => Some(((start.x, start.y), (end.x, end.y))),
            _ => None,
        })
        .collect();
    assert_eq!(
        lines.len(),
        14,
        "the reopened sheet keeps its 14 template lines"
    );
    for expected in clean::template(SheetFormat::AnsiC) {
        assert!(
            lines.iter().any(|actual| same_segment(*actual, expected)),
            "reopened ANSI_C sheet is missing {expected:?}"
        );
    }
}

#[test]
fn current_sheet_format_recognises_ansi_b_from_a_partial_border() {
    let mut lines = clean::template(SheetFormat::AnsiB);
    lines.remove(0);
    let (mut app, mut session) = clean::layout_app(&lines);
    let layout = LayoutId(1);
    assert_eq!(
        crate::current_sheet_format(all::drawing(&app), layout),
        Some(SheetFormat::AnsiB),
        "three remaining ANSI_B border edges still identify the format"
    );
    assert_eq!(all::paper_lines(&app, layout).len(), 13);
    let outcome =
        clean::sheetformat(&mut app, &mut session, SheetFormat::AnsiB).expect("repair ANSI_B");
    assert!(outcome.changes.is_some(), "the partial frame is completed");
    clean::assert_only_template(&app, layout, SheetFormat::AnsiB);
    assert_eq!(
        crate::current_sheet_format(all::drawing(&app), layout),
        Some(SheetFormat::AnsiB)
    );
}

#[test]
fn sheetformat_a4_keeps_the_exact_old_template_and_unchanged_diagnostic() {
    let (mut app, mut session) = clean::layout_app(&clean::template(SheetFormat::A4));
    let layout = LayoutId(1);
    let expected = vec![
        ((10.0, 10.0), (287.0, 10.0)),
        ((287.0, 10.0), (287.0, 200.0)),
        ((287.0, 200.0), (10.0, 200.0)),
        ((10.0, 200.0), (10.0, 10.0)),
        ((30.0, 60.0), (277.0, 60.0)),
        ((277.0, 60.0), (277.0, 190.0)),
        ((277.0, 190.0), (30.0, 190.0)),
        ((30.0, 190.0), (30.0, 60.0)),
        ((167.0, 10.0), (287.0, 10.0)),
        ((287.0, 10.0), (287.0, 48.0)),
        ((287.0, 48.0), (167.0, 48.0)),
        ((167.0, 48.0), (167.0, 10.0)),
        ((167.0, 29.0), (287.0, 29.0)),
        ((230.0, 10.0), (230.0, 48.0)),
    ];
    assert_eq!(all::paper_lines(&app, layout), expected);
    let before_revision = clean::revision(&app);
    let before_undo = clean::undo_depth(&app);
    let before_entities = all::drawing(&app).entity_count();
    let outcome =
        clean::sheetformat(&mut app, &mut session, SheetFormat::A4).expect("unchanged A4");
    clean::assert_unchanged_noop(
        &outcome,
        &app,
        SheetFormat::A4,
        before_revision,
        before_undo,
        before_entities,
    );
    assert_eq!(all::paper_lines(&app, layout), expected);
    let diagnostic = &outcome.diagnostics[0];
    assert_eq!(diagnostic.code, "drawing.sheet_format_unchanged");
    assert!(diagnostic.message.contains("already A4"));

    // Invalid ANSI spellings never become a `SheetFormat`, so no payload can
    // dispatch them to the host command and no write can follow.
    for token in ["ANSI", "ANSI_F", "ANSI A", "ANSI_", "ANSI_AA"] {
        assert_eq!(crate::SheetFormat::parse(token), None, "{token:?}");
    }
}
