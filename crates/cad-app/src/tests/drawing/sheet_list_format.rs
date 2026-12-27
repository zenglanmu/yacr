//! `SHEETLIST <x> <y>`: the static sheet index carries a fourth `FORMAT`
//! column derived from each layout's drawn standard frame
//! (`current_sheet_format` → `SheetFormat::token()`), with an empty TEXT cell
//! when the layout has no recognisable standard border.
//!
//! Columns are `[15, 60, 20, 15]` mm from the typed anchor, so from `(10, 10)`
//! the dividers sit at `x = 10 / 25 / 85 / 105 / 120` and the `FORMAT` text
//! cells start at `x = 106.2` (`105 + 1.2` padding). The table still owns
//! `draw_order = 910` on the active sheet, one transaction / one undo step.

use super::sheet_format_all::{
    drawing, make_with_format, multi_layout_app, rectangle, revision, sheet_app, template,
    undo_depth, Seg,
};
use super::*;
use cad_db::{DbEntity, DrawingDatabaseBuilder, Layer};
use cad_domain::{DatabaseId, LayoutId, SpaceId};

const SHEET_LIST_ORDER: i64 = crate::app_drawing_paper_tables::SHEET_LIST_ORDER;

fn sheet_list(
    app: &mut Application,
    session: &mut SessionState,
    x: f64,
    y: f64,
) -> CadResult<CommandOutcome> {
    execute(
        app,
        session,
        CommandId::SheetList,
        CommandPayload::PaperTable(crate::PaperTablePayload::SheetList(
            crate::PaperTableInput { x, y },
        )),
    )
}

fn sheet_table(app: &Application, layout: LayoutId) -> Vec<DbEntity> {
    app.workspace.documents[&DocumentId(1)]
        .drawing
        .layout_entities(layout)
        .into_iter()
        .filter(|entity| entity.draw_order == SHEET_LIST_ORDER)
        .cloned()
        .collect()
}

fn text_at(app: &Application, layout: LayoutId, x: f64, y: f64) -> Option<String> {
    app.workspace.documents[&DocumentId(1)]
        .drawing
        .layout_entities(layout)
        .into_iter()
        .filter(|entity| entity.draw_order == SHEET_LIST_ORDER)
        .find_map(|entity| match &entity.geometry {
            SemanticGeometry::Text { text, position, .. }
                if (position.x - x).abs() <= 1e-9 && (position.y - y).abs() <= 1e-9 =>
            {
                Some(text.clone())
            }
            _ => None,
        })
}

fn has_line(rows: &[DbEntity], a: (f64, f64), b: (f64, f64)) -> bool {
    rows.iter().any(|entity| match &entity.geometry {
        SemanticGeometry::Line { start, end } => {
            let forward = (start.x - a.0).abs() <= 1e-9
                && (start.y - a.1).abs() <= 1e-9
                && (end.x - b.0).abs() <= 1e-9
                && (end.y - b.1).abs() <= 1e-9;
            let reverse = (start.x - b.0).abs() <= 1e-9
                && (start.y - b.1).abs() <= 1e-9
                && (end.x - a.0).abs() <= 1e-9
                && (end.y - a.1).abs() <= 1e-9;
            forward || reverse
        }
        _ => false,
    })
}

fn line_count(rows: &[DbEntity]) -> usize {
    rows.iter()
        .filter(|entity| matches!(&entity.geometry, SemanticGeometry::Line { .. }))
        .count()
}

fn text_count(rows: &[DbEntity]) -> usize {
    rows.iter()
        .filter(|entity| matches!(&entity.geometry, SemanticGeometry::Text { .. }))
        .count()
}

#[test]
fn sheetlist_single_a4_sheet_writes_four_columns_and_undo_removes_it() {
    let (mut app, mut session) = sheet_app(rectangle(10));
    make_with_format(&mut app, &mut session, SheetFormat::A4);
    let SpaceId::Paper(layout) = session.active_space else {
        panic!("MAKEDRAWING must activate its paper sheet");
    };
    let name = drawing(&app).layout(layout).expect("layout").name.clone();
    // The row counts the layout's entities before the table itself is written.
    let entities_before = drawing(&app).layout_entities(layout).len().to_string();
    let before_revision = revision(&app);
    let before_undo = undo_depth(&app);

    let outcome = sheet_list(&mut app, &mut session, 10.0, 10.0).expect("SHEETLIST");
    assert!(
        outcome
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == "drawing.tables.written"),
        "{:?}",
        outcome.diagnostics
    );
    assert_eq!(revision(&app).0, before_revision.0 + 1, "one revision");
    assert_eq!(undo_depth(&app), before_undo + 1, "one undo step");

    let rows = sheet_table(&app, layout);
    assert!(rows
        .iter()
        .all(|entity| entity.draw_order == SHEET_LIST_ORDER));
    assert!(rows.iter().all(|entity| entity.layer == LayerId(0)));
    assert!(rows
        .iter()
        .all(|entity| entity.space == SpaceId::Paper(layout)));

    // Header text row: y = (10 + 8) + 1.2 = 19.2 for one data row.
    for (x, header) in [
        (11.2, "SHEET"),
        (26.2, "NAME"),
        (86.2, "ENTITIES"),
        (106.2, "FORMAT"),
    ] {
        assert_eq!(
            text_at(&app, layout, x, 19.2).as_deref(),
            Some(header),
            "header at x={x}"
        );
    }
    // Data text row: y = 10 + 1.2 = 11.2.
    assert_eq!(text_at(&app, layout, 11.2, 11.2).as_deref(), Some("1"));
    assert_eq!(
        text_at(&app, layout, 26.2, 11.2).as_deref(),
        Some(name.as_str())
    );
    assert_eq!(
        text_at(&app, layout, 86.2, 11.2).as_deref(),
        Some(entities_before.as_str())
    );
    assert_eq!(
        text_at(&app, layout, 106.2, 11.2).as_deref(),
        Some("A4"),
        "the FORMAT column reports the recognised A4 frame"
    );

    // Three horizontal rules (bottom / header separator / top) and five
    // vertical dividers for the four columns.
    assert_eq!(line_count(&rows), 8);
    for (a, b) in [
        ((10.0, 10.0), (120.0, 10.0)),
        ((10.0, 18.0), (120.0, 18.0)),
        ((10.0, 26.0), (120.0, 26.0)),
        ((10.0, 10.0), (10.0, 26.0)),
        ((25.0, 10.0), (25.0, 26.0)),
        ((85.0, 10.0), (85.0, 26.0)),
        ((105.0, 10.0), (105.0, 26.0)),
        ((120.0, 10.0), (120.0, 26.0)),
    ] {
        assert!(has_line(&rows, a, b), "missing table line {a:?}-{b:?}");
    }
    assert_eq!(text_count(&rows), 8, "four headers and four cells");
    assert_eq!(rows.len(), 16, "8 lines + 8 text cells");

    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("undo");
    assert!(
        sheet_table(&app, layout).is_empty(),
        "one undo removes the sheet list"
    );
}

#[test]
fn sheetlist_rerun_replaces_only_its_own_band() {
    let (mut app, mut session) = sheet_app(rectangle(10));
    make_with_format(&mut app, &mut session, SheetFormat::A4);
    let SpaceId::Paper(layout) = session.active_space else {
        panic!("MAKEDRAWING must activate its paper sheet");
    };
    let base_entities = drawing(&app).layout_entities(layout).len();
    let template_lines = line_count(
        &drawing(&app)
            .layout_entities(layout)
            .into_iter()
            .cloned()
            .collect::<Vec<_>>(),
    );

    sheet_list(&mut app, &mut session, 10.0, 10.0).expect("first");
    let first = sheet_table(&app, layout);
    assert_eq!(first.len(), 16);
    sheet_list(&mut app, &mut session, 20.0, 30.0).expect("second");
    let second = sheet_table(&app, layout);
    assert_eq!(second.len(), first.len(), "the table is stable in size");
    for old in &first {
        assert!(
            second.iter().all(|current| current.id != old.id),
            "the previous entity {} is gone",
            old.id.0
        );
    }
    // The re-run swapped exactly its own 16 entities and kept every other
    // layout entity (template lines, title texts, view) untouched.
    assert_eq!(
        drawing(&app).layout_entities(layout).len(),
        base_entities + 16,
        "a re-run never doubles the table"
    );
    let lines_now = line_count(
        &drawing(&app)
            .layout_entities(layout)
            .into_iter()
            .cloned()
            .collect::<Vec<_>>(),
    );
    assert_eq!(
        lines_now,
        template_lines + 8,
        "only the table's 8 lines joined the layout's lines"
    );
    assert_eq!(text_at(&app, layout, 116.2, 31.2).as_deref(), Some("A4"));
}

#[test]
fn sheetlist_lists_each_sheet_format_and_an_empty_cell_without_a_standard_frame() {
    let (mut app, mut session) = multi_layout_app(&[
        (1, "A4 Sheet", template(SheetFormat::A4)),
        (2, "A3 Sheet", template(SheetFormat::A3)),
        (3, "Blank Sheet", Vec::new()),
    ]);
    let first = LayoutId(1);
    let second = LayoutId(2);
    let blank = LayoutId(3);
    assert_eq!(
        crate::current_sheet_format(drawing(&app), first),
        Some(SheetFormat::A4)
    );
    assert_eq!(
        crate::current_sheet_format(drawing(&app), second),
        Some(SheetFormat::A3)
    );
    assert_eq!(
        crate::current_sheet_format(drawing(&app), blank),
        None,
        "a layout without standard border lines has no recognised format"
    );

    sheet_list(&mut app, &mut session, 10.0, 10.0).expect("SHEETLIST");

    // Three data rows: top y = 42, header separator y = 34, header text y =
    // 35.2; data rows y = 26 / 18 / 10 with text at 27.2 / 19.2 / 11.2.
    for (x, header) in [
        (11.2, "SHEET"),
        (26.2, "NAME"),
        (86.2, "ENTITIES"),
        (106.2, "FORMAT"),
    ] {
        assert_eq!(
            text_at(&app, first, x, 35.2).as_deref(),
            Some(header),
            "header at x={x}"
        );
    }
    // 1-based index column.
    assert_eq!(text_at(&app, first, 11.2, 27.2).as_deref(), Some("1"));
    assert_eq!(text_at(&app, first, 11.2, 19.2).as_deref(), Some("2"));
    assert_eq!(text_at(&app, first, 11.2, 11.2).as_deref(), Some("3"));
    // Name column.
    assert_eq!(
        text_at(&app, first, 26.2, 27.2).as_deref(),
        Some("A4 Sheet")
    );
    assert_eq!(
        text_at(&app, first, 26.2, 19.2).as_deref(),
        Some("A3 Sheet")
    );
    assert_eq!(
        text_at(&app, first, 26.2, 11.2).as_deref(),
        Some("Blank Sheet")
    );
    // Entity-count column: 14 template lines each, 0 for the blank sheet.
    assert_eq!(text_at(&app, first, 86.2, 27.2).as_deref(), Some("14"));
    assert_eq!(text_at(&app, first, 86.2, 19.2).as_deref(), Some("14"));
    assert_eq!(text_at(&app, first, 86.2, 11.2).as_deref(), Some("0"));
    // FORMAT column: the recognised tokens, then an empty TEXT cell.
    assert_eq!(text_at(&app, first, 106.2, 27.2).as_deref(), Some("A4"));
    assert_eq!(text_at(&app, first, 106.2, 19.2).as_deref(), Some("A3"));
    assert_eq!(
        text_at(&app, first, 106.2, 11.2).as_deref(),
        Some(""),
        "the blank sheet still gets a FORMAT cell, written as empty text"
    );

    let rows = sheet_table(&app, first);
    assert_eq!(
        text_count(&rows),
        16,
        "four headers + three rows × four cells (including the empty one)"
    );
    assert_eq!(line_count(&rows), 8);
    assert!(
        rows.iter().any(|entity| matches!(
            &entity.geometry,
            SemanticGeometry::Text { text, position, .. }
                if text.is_empty() && (position.x - 106.2).abs() <= 1e-9
                    && (position.y - 11.2).abs() <= 1e-9
        )),
        "the empty FORMAT cell is an AcDbText at the FORMAT column"
    );
}

#[test]
fn sheetlist_reports_a_format_recognized_from_an_incomplete_border() {
    // Drop the bottom border edge of an A3 template: the remaining three
    // standard edges still identify A3.
    let mut lines = template(SheetFormat::A3);
    lines.remove(0);
    let (mut app, mut session) = multi_layout_app(&[(1, "Partial A3", lines)]);
    let layout = LayoutId(1);
    assert_eq!(
        crate::current_sheet_format(drawing(&app), layout),
        Some(SheetFormat::A3),
        "premise: an incomplete A3 border is recognised"
    );

    sheet_list(&mut app, &mut session, 10.0, 10.0).expect("SHEETLIST");

    assert_eq!(text_at(&app, layout, 11.2, 11.2).as_deref(), Some("1"));
    assert_eq!(
        text_at(&app, layout, 26.2, 11.2).as_deref(),
        Some("Partial A3")
    );
    assert_eq!(text_at(&app, layout, 86.2, 11.2).as_deref(), Some("13"));
    assert_eq!(
        text_at(&app, layout, 106.2, 11.2).as_deref(),
        Some("A3"),
        "the FORMAT column agrees with current_sheet_format"
    );
}

#[test]
fn sheetlist_refuses_a_layout_free_document() {
    let mut b = DrawingDatabaseBuilder::new(DatabaseId(1));
    b.insert_layer(Layer {
        id: LayerId(0),
        name: "0".into(),
        visible: true,
    })
    .unwrap();
    let (mut app, mut session, _) = crate::tests::inquiry::app_from_builder(b);
    session.active_space = SpaceId::Paper(LayoutId(1));
    assert_eq!(drawing(&app).layouts().count(), 0);
    let before_revision = revision(&app);
    let before_undo = undo_depth(&app);

    let error = sheet_list(&mut app, &mut session, 10.0, 10.0).expect_err("no layouts");
    assert!(
        format!("{error}").contains("drawing.tables.no_sheets"),
        "{error}"
    );
    assert_eq!(revision(&app), before_revision, "zero writes");
    assert_eq!(undo_depth(&app), before_undo, "no undo record");
}

fn layouts_with(names: &[String]) -> Vec<(u128, &str, Vec<Seg>)> {
    names
        .iter()
        .enumerate()
        .map(|(index, name)| (index as u128 + 1, name.as_str(), Vec::new()))
        .collect()
}

#[test]
fn sheetlist_accepts_twenty_four_layouts_and_refuses_the_next() {
    let names: Vec<String> = (1..=24).map(|index| format!("Sheet {index}")).collect();
    let (mut app, mut session) = multi_layout_app(&layouts_with(&names));
    sheet_list(&mut app, &mut session, 10.0, 10.0).expect("24 rows fit the cap");
    let rows = sheet_table(&app, LayoutId(1));
    // 24 data rows + header: 3 horizontal rules + 5 dividers, 4 headers + 96
    // cells; top = 10 + 25 × 8 = 210.
    assert_eq!(line_count(&rows), 8);
    assert_eq!(text_count(&rows), 100);
    assert!(has_line(&rows, (10.0, 210.0), (120.0, 210.0)));
    assert_eq!(
        text_at(&app, LayoutId(1), 11.2, 203.2).as_deref(),
        Some("SHEET"),
        "header text sits below the top rule"
    );
    assert_eq!(
        text_at(&app, LayoutId(1), 26.2, 195.2).as_deref(),
        Some("Sheet 1")
    );
    assert_eq!(
        text_at(&app, LayoutId(1), 26.2, 11.2).as_deref(),
        Some("Sheet 24")
    );

    let names: Vec<String> = (1..=25).map(|index| format!("Sheet {index}")).collect();
    let (mut app, mut session) = multi_layout_app(&layouts_with(&names));
    let before_revision = revision(&app);
    let error = sheet_list(&mut app, &mut session, 10.0, 10.0).expect_err("25 rows over cap");
    assert!(format!("{error}").contains("drawing.tables.cap"), "{error}");
    assert!(
        sheet_table(&app, LayoutId(1)).is_empty(),
        "no table written"
    );
    assert_eq!(revision(&app), before_revision, "zero writes");
    assert_eq!(undo_depth(&app), 0, "no undo record");
}
