//! Automatic title-block page numbers: `MAKEDRAWING`/`NEWSHEET`,
//! `LAYOUT COPY` and `LAYOUT DELETE` keep every sheet's Sheet field at
//! `SHEET <position>/<total>`.
//!
//! The rewrite is a plain TEXT edit of the anchored title row, so it rides the
//! creating command's transaction and undo record; a user-defined title (any
//! text not shaped `SHEET <d>/<d>`) and a layout without a title block are left
//! alone. `LAYOUT RENAME` never changes the number (it is positional).

use super::*;
use crate::tests::inquiry::app_from_builder;

fn rectangle_lines(b: &mut DrawingDatabaseBuilder) {
    for (id, a, c) in [
        (1u128, (0.0, 0.0), (100.0, 0.0)),
        (2, (100.0, 0.0), (100.0, 60.0)),
        (3, (100.0, 60.0), (0.0, 60.0)),
        (4, (0.0, 60.0), (0.0, 0.0)),
    ] {
        b.insert_entity(ent(
            id,
            SemanticGeometry::Line {
                start: point(a.0, a.1),
                end: point(c.0, c.1),
            },
            id as i64,
        ))
        .unwrap();
    }
}

fn base_builder() -> DrawingDatabaseBuilder {
    let mut b = DrawingDatabaseBuilder::new(DatabaseId(1));
    b.insert_layer(Layer {
        id: LayerId(0),
        name: "0".into(),
        visible: true,
    })
    .unwrap();
    rectangle_lines(&mut b);
    b
}

fn run(
    app: &mut Application,
    session: &mut SessionState,
    id: CommandId,
    payload: CommandPayload,
) -> CadResult<CommandOutcome> {
    app.execute(session, command(id, payload))
}

fn layout_payload(payload: LayoutPayload) -> CommandPayload {
    CommandPayload::Layout(Box::new(payload))
}

fn command(id: CommandId, payload: CommandPayload) -> Command {
    Command {
        schema_version: 1,
        id,
        document: DocumentId(1),
        viewport: ViewportId(1),
        payload,
    }
}

fn drawing(app: &Application) -> &cad_db::DrawingDatabase {
    &app.workspace.documents[&DocumentId(1)].drawing
}

fn layout_ids(app: &Application) -> Vec<LayoutId> {
    drawing(app).layouts().map(|layout| layout.id).collect()
}

fn layout_named(app: &Application, name: &str) -> LayoutId {
    drawing(app)
        .layouts()
        .find(|layout| layout.name == name)
        .unwrap_or_else(|| panic!("missing layout {name}"))
        .id
}

fn sheet_text(app: &Application, layout: LayoutId) -> Option<String> {
    crate::drawing_title_fields(drawing(app), layout)
        .into_iter()
        .find(|field| field.field == "sheet")
        .map(|field| field.value)
}

fn sheet_text_entity(app: &Application, layout: LayoutId) -> Option<EntityId> {
    crate::drawing_title::field_entity(
        drawing(app),
        layout,
        crate::drawing_title::DrawingTitleField::Sheet,
    )
}

fn assert_sheet_numbers(app: &Application, expected: &[Option<&str>]) {
    let actual: Vec<Option<String>> = layout_ids(app)
        .into_iter()
        .map(|layout| sheet_text(app, layout))
        .collect();
    let expected: Vec<Option<String>> = expected
        .iter()
        .map(|text| text.map(str::to_string))
        .collect();
    assert_eq!(actual, expected);
}

fn sheet_text_position(app: &Application, layout: LayoutId) -> Option<(f64, f64)> {
    let database = drawing(app);
    let anchor = crate::drawing_title::DrawingTitleField::Sheet
        .anchor_on(crate::drawing_title::sheet_width(database, layout));
    database
        .entities()
        .filter(|entity| entity.space == SpaceId::Paper(layout))
        .find_map(|entity| match &entity.geometry {
            SemanticGeometry::Text { position, .. }
                if (position.x - anchor.x).abs() <= 1e-6
                    && (position.y - anchor.y).abs() <= 1e-6 =>
            {
                Some((position.x, position.y))
            }
            _ => None,
        })
}

fn undo_depth(app: &Application) -> usize {
    app.history
        .get(&DocumentId(1))
        .map(|history| history.undo_depth())
        .unwrap_or(0)
}

fn set_title(app: &mut Application, session: &mut SessionState, value: &str) {
    run(
        app,
        session,
        CommandId::DrawTitle,
        CommandPayload::DrawingTitle(crate::DrawingTitleInput {
            field: "sheet".into(),
            value: value.into(),
        }),
    )
    .expect("DRAWTITLE SHEET");
}

#[test]
fn sheet_number_helpers_recognize_only_the_default_shape() {
    assert_eq!(crate::drawing_title::sheet_number_text(2, 3), "SHEET 2/3");
    assert_eq!(
        crate::drawing_title::parse_sheet_number("SHEET 1/1"),
        Some((1, 1))
    );
    assert_eq!(
        crate::drawing_title::parse_sheet_number("SHEET 12/34"),
        Some((12, 34))
    );
    // Digits are allowed to have leading zeros; the renumbering writes the
    // canonical spelling without them.
    assert_eq!(
        crate::drawing_title::parse_sheet_number("SHEET 01/02"),
        Some((1, 2))
    );
    assert!(crate::drawing_title::is_default_sheet_number("SHEET 9/9"));
    for text in [
        "SHEET A/B",
        "SHEET 1/2 EXTRA",
        "sheet 1/2",
        "SHEET 1 / 2",
        "SHEET 1/2 ",
        " SHEET 1/2",
        "SHEET 1/2/3",
        "SHEET /2",
        "SHEET 1/",
        "SHEET 1",
        "YACR",
        "",
    ] {
        assert_eq!(
            crate::drawing_title::parse_sheet_number(text),
            None,
            "{text:?}"
        );
        assert!(
            !crate::drawing_title::is_default_sheet_number(text),
            "{text:?}"
        );
    }
}

#[test]
fn makedrawing_keeps_sheet_one_of_one_on_a4_and_a3() {
    let (mut app, mut session, _) = app_from_builder(base_builder());
    run(
        &mut app,
        &mut session,
        CommandId::MakeDrawing,
        CommandPayload::None,
    )
    .expect("A4 sheet");
    let sheet1 = layout_named(&app, "Sheet1");
    assert_sheet_numbers(&app, &[Some("SHEET 1/1")]);
    assert_eq!(sheet_text_position(&app, sheet1), Some((233.0, 33.0)));

    let (mut app, mut session, _) = app_from_builder(base_builder());
    run(
        &mut app,
        &mut session,
        CommandId::MakeDrawing,
        CommandPayload::SheetFormat(crate::SheetFormat::A3),
    )
    .expect("A3 sheet");
    let sheet1 = layout_named(&app, "Sheet1");
    assert_sheet_numbers(&app, &[Some("SHEET 1/1")]);
    assert_eq!(sheet_text_position(&app, sheet1), Some((356.0, 33.0)));
}

#[test]
fn newsheet_renumbers_every_sheet_and_one_undo_restores_the_previous_numbers() {
    let (mut app, mut session, _) = app_from_builder(base_builder());
    run(
        &mut app,
        &mut session,
        CommandId::MakeDrawing,
        CommandPayload::None,
    )
    .expect("first sheet");
    let first = layout_named(&app, "Sheet1");
    let before = drawing(&app).revision();
    let depth = undo_depth(&app);

    run(
        &mut app,
        &mut session,
        CommandId::NewSheet,
        CommandPayload::None,
    )
    .expect("second sheet");
    let second = layout_named(&app, "Sheet2");
    assert_eq!(layout_ids(&app), vec![first, second]);
    assert_sheet_numbers(&app, &[Some("SHEET 1/2"), Some("SHEET 2/2")]);
    assert!(matches!(session.active_space, SpaceId::Paper(id) if id == second));
    assert_eq!(
        drawing(&app).revision(),
        Revision(before.0 + 1),
        "the rewrite is in the same revision as the new sheet"
    );
    assert_eq!(undo_depth(&app), depth + 1, "one undo step");

    run(
        &mut app,
        &mut session,
        CommandId::NewSheet,
        CommandPayload::SheetFormat(crate::SheetFormat::A2),
    )
    .expect("third sheet on A2");
    let third = layout_named(&app, "Sheet3");
    assert_eq!(layout_ids(&app), vec![first, second, third]);
    assert_sheet_numbers(
        &app,
        &[Some("SHEET 1/3"), Some("SHEET 2/3"), Some("SHEET 3/3")],
    );
    assert_eq!(
        sheet_text_position(&app, first),
        Some((233.0, 33.0)),
        "the A4 anchor of sheet 1 is kept"
    );
    assert_eq!(
        sheet_text_position(&app, second),
        Some((233.0, 33.0)),
        "the A4 anchor of sheet 2 is kept"
    );
    assert_eq!(
        sheet_text_position(&app, third),
        Some((530.0, 33.0)),
        "the new A2 sheet uses its own frame width"
    );
    assert!(matches!(session.active_space, SpaceId::Paper(id) if id == third));

    app.execute(&mut session, command(CommandId::Undo, CommandPayload::None))
        .expect("undo the second NEWSHEET");
    assert_eq!(layout_ids(&app), vec![first, second]);
    assert_sheet_numbers(&app, &[Some("SHEET 1/2"), Some("SHEET 2/2")]);
    assert!(
        drawing(&app)
            .entities()
            .all(|entity| entity.space != SpaceId::Paper(third)),
        "undo removes the third sheet's entities"
    );

    app.execute(&mut session, command(CommandId::Undo, CommandPayload::None))
        .expect("undo the first NEWSHEET");
    assert_eq!(layout_ids(&app), vec![first]);
    assert_sheet_numbers(&app, &[Some("SHEET 1/1")]);
    assert_eq!(
        drawing(&app).revision(),
        Revision(before.0 + 4),
        "each of the two NEWSHEET writes and their two undos is one revision"
    );
}

#[test]
fn custom_text_survives_newsheet_and_only_the_default_shape_is_rewritten() {
    let (mut app, mut session, _) = app_from_builder(base_builder());
    run(
        &mut app,
        &mut session,
        CommandId::MakeDrawing,
        CommandPayload::None,
    )
    .expect("first sheet");
    let first = layout_named(&app, "Sheet1");
    set_title(&mut app, &mut session, "CUSTOM");
    run(
        &mut app,
        &mut session,
        CommandId::NewSheet,
        CommandPayload::None,
    )
    .expect("second sheet");
    assert_eq!(sheet_text(&app, first).as_deref(), Some("CUSTOM"));
    assert_eq!(
        sheet_text(&app, layout_named(&app, "Sheet2")).as_deref(),
        Some("SHEET 2/2")
    );

    // A user text that only looks like the default page number is treated as
    // the default style and rewritten on the next renumbering.
    run(
        &mut app,
        &mut session,
        CommandId::Layout,
        layout_payload(LayoutPayload::Set {
            name: "Sheet1".into(),
        }),
    )
    .expect("switch to sheet 1");
    set_title(&mut app, &mut session, "SHEET 9/9");
    run(
        &mut app,
        &mut session,
        CommandId::NewSheet,
        CommandPayload::None,
    )
    .expect("third sheet");
    assert_sheet_numbers(
        &app,
        &[Some("SHEET 1/3"), Some("SHEET 2/3"), Some("SHEET 3/3")],
    );

    // Other user texts survive later renumberings verbatim.
    run(
        &mut app,
        &mut session,
        CommandId::Layout,
        layout_payload(LayoutPayload::Set {
            name: "Sheet2".into(),
        }),
    )
    .expect("switch to sheet 2");
    set_title(&mut app, &mut session, "SHEET A/B");
    run(
        &mut app,
        &mut session,
        CommandId::Layout,
        layout_payload(LayoutPayload::Set {
            name: "Sheet1".into(),
        }),
    )
    .expect("switch to sheet 1");
    set_title(&mut app, &mut session, "SHEET 1/2 EXTRA");
    run(
        &mut app,
        &mut session,
        CommandId::NewSheet,
        CommandPayload::None,
    )
    .expect("fourth sheet");
    assert_sheet_numbers(
        &app,
        &[
            Some("SHEET 1/2 EXTRA"),
            Some("SHEET A/B"),
            Some("SHEET 3/4"),
            Some("SHEET 4/4"),
        ],
    );
}

#[test]
fn layout_copy_renumbers_all_sheets_and_one_undo_restores_two_sheets() {
    let (mut app, mut session, _) = app_from_builder(base_builder());
    run(
        &mut app,
        &mut session,
        CommandId::MakeDrawing,
        CommandPayload::None,
    )
    .expect("first sheet");
    run(
        &mut app,
        &mut session,
        CommandId::NewSheet,
        CommandPayload::None,
    )
    .expect("second sheet");
    let first = layout_named(&app, "Sheet1");
    let second = layout_named(&app, "Sheet2");
    assert_sheet_numbers(&app, &[Some("SHEET 1/2"), Some("SHEET 2/2")]);
    let first_title = sheet_text_entity(&app, first).expect("sheet 1 title");
    let before = drawing(&app).revision();
    let depth = undo_depth(&app);

    let outcome = run(
        &mut app,
        &mut session,
        CommandId::Layout,
        layout_payload(LayoutPayload::Copy {
            source: "Sheet1".into(),
            name: "Sheet1Copy".into(),
        }),
    )
    .expect("LAYOUT COPY");
    assert!(outcome
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code == "layout.copied"));
    let copy = layout_named(&app, "Sheet1Copy");
    assert_eq!(
        layout_ids(&app),
        vec![first, second, copy],
        "the copy takes the next id and sorts last"
    );
    assert_sheet_numbers(
        &app,
        &[Some("SHEET 1/3"), Some("SHEET 2/3"), Some("SHEET 3/3")],
    );
    assert_eq!(
        sheet_text_position(&app, copy),
        Some((233.0, 33.0)),
        "the copied A4 title anchor is kept"
    );
    assert_eq!(
        sheet_text_entity(&app, first),
        Some(first_title),
        "the source title row keeps its id"
    );
    let copy_title = sheet_text_entity(&app, copy).expect("copy title");
    assert_ne!(copy_title, first_title, "the copy gets a fresh title id");
    assert_eq!(
        drawing(&app)
            .entities()
            .filter(|entity| entity.space == SpaceId::Paper(copy))
            .count(),
        17,
        "the copy keeps frame + title block + three TEXT rows"
    );
    assert_eq!(
        drawing(&app).revision(),
        Revision(before.0 + 1),
        "one revision"
    );
    assert_eq!(undo_depth(&app), depth + 1, "one undo step");

    app.execute(&mut session, command(CommandId::Undo, CommandPayload::None))
        .expect("undo LAYOUT COPY");
    assert_eq!(layout_ids(&app), vec![first, second]);
    assert_sheet_numbers(&app, &[Some("SHEET 1/2"), Some("SHEET 2/2")]);
    assert!(
        drawing(&app)
            .entities()
            .all(|entity| entity.space != SpaceId::Paper(copy)),
        "undo removes the copied sheet's entities"
    );
    assert_eq!(
        drawing(&app).revision(),
        Revision(before.0 + 2),
        "the copy and its undo are one revision each"
    );
}

#[test]
fn layout_delete_renumbers_remaining_sheets_and_undo_restores_them() {
    let (mut app, mut session, _) = app_from_builder(base_builder());
    run(
        &mut app,
        &mut session,
        CommandId::MakeDrawing,
        CommandPayload::None,
    )
    .expect("first sheet");
    run(
        &mut app,
        &mut session,
        CommandId::NewSheet,
        CommandPayload::None,
    )
    .expect("second sheet");
    run(
        &mut app,
        &mut session,
        CommandId::NewSheet,
        CommandPayload::None,
    )
    .expect("third sheet");
    let first = layout_named(&app, "Sheet1");
    let second = layout_named(&app, "Sheet2");
    let third = layout_named(&app, "Sheet3");
    assert_sheet_numbers(
        &app,
        &[Some("SHEET 1/3"), Some("SHEET 2/3"), Some("SHEET 3/3")],
    );
    let before = drawing(&app).revision();
    let depth = undo_depth(&app);

    // Delete a non-active middle sheet: sheet 3 moves to position 2.
    run(
        &mut app,
        &mut session,
        CommandId::Layout,
        layout_payload(LayoutPayload::Set {
            name: "Sheet1".into(),
        }),
    )
    .expect("switch to sheet 1");
    let outcome = run(
        &mut app,
        &mut session,
        CommandId::Layout,
        layout_payload(LayoutPayload::Delete {
            name: "Sheet2".into(),
        }),
    )
    .expect("LAYOUT DELETE");
    assert!(outcome
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code == "layout.deleted"));
    assert!(outcome
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code == "layout.delete.paper_entities"));
    assert_eq!(layout_ids(&app), vec![first, third]);
    assert_sheet_numbers(&app, &[Some("SHEET 1/2"), Some("SHEET 2/2")]);
    assert!(matches!(session.active_space, SpaceId::Paper(id) if id == first));
    assert!(
        drawing(&app)
            .entities()
            .all(|entity| entity.space != SpaceId::Paper(second)),
        "the deleted sheet's paper entities go with it"
    );
    assert_eq!(
        drawing(&app).revision(),
        Revision(before.0 + 1),
        "one revision"
    );
    assert_eq!(undo_depth(&app), depth + 1, "one undo step");

    app.execute(&mut session, command(CommandId::Undo, CommandPayload::None))
        .expect("undo LAYOUT DELETE");
    assert_eq!(layout_ids(&app), vec![first, second, third]);
    assert_sheet_numbers(
        &app,
        &[Some("SHEET 1/3"), Some("SHEET 2/3"), Some("SHEET 3/3")],
    );
    assert_eq!(
        drawing(&app)
            .entities()
            .filter(|entity| entity.space == SpaceId::Paper(second))
            .count(),
        17,
        "undo restores the deleted sheet's entities"
    );
    assert_eq!(
        drawing(&app).revision(),
        Revision(before.0 + 2),
        "the delete and its undo are one revision each"
    );

    // Deleting the active sheet falls back to the first remaining layout and
    // still renumbers the survivors.
    run(
        &mut app,
        &mut session,
        CommandId::Layout,
        layout_payload(LayoutPayload::Set {
            name: "Sheet2".into(),
        }),
    )
    .expect("switch to sheet 2");
    run(
        &mut app,
        &mut session,
        CommandId::Layout,
        layout_payload(LayoutPayload::Delete {
            name: "Sheet2".into(),
        }),
    )
    .expect("delete the active sheet");
    assert_eq!(layout_ids(&app), vec![first, third]);
    assert_sheet_numbers(&app, &[Some("SHEET 1/2"), Some("SHEET 2/2")]);
    assert!(matches!(session.active_space, SpaceId::Paper(id) if id == first));
}

#[test]
fn layout_delete_last_sheet_refuses_without_renumbering() {
    let (mut app, mut session, _) = app_from_builder(base_builder());
    run(
        &mut app,
        &mut session,
        CommandId::MakeDrawing,
        CommandPayload::None,
    )
    .expect("only sheet");
    let first = layout_named(&app, "Sheet1");
    let before = drawing(&app).revision();
    let depth = undo_depth(&app);
    let error = run(
        &mut app,
        &mut session,
        CommandId::Layout,
        layout_payload(LayoutPayload::Delete {
            name: "Sheet1".into(),
        }),
    )
    .expect_err("the last layout is refused");
    let message = format!("{error}");
    assert!(message.contains("layout.last_layout"), "{message}");
    assert_eq!(drawing(&app).revision(), before);
    assert_eq!(undo_depth(&app), depth);
    assert_sheet_numbers(&app, &[Some("SHEET 1/1")]);
    assert_eq!(sheet_text_position(&app, first), Some((233.0, 33.0)));
    assert_eq!(
        drawing(&app)
            .entities()
            .filter(|entity| entity.space == SpaceId::Paper(first))
            .count(),
        17
    );
}

#[test]
fn missing_title_blocks_are_skipped_and_stale_numbers_are_corrected() {
    // Three hand-made layouts: 1 and 3 carry the stale "SHEET 1/1" default
    // page text, 2 has no title block at all.
    let mut b = base_builder();
    for (id, name) in [(1u128, "Manual1"), (2, "Manual2"), (3, "Manual3")] {
        b.insert_layout(Layout {
            id: LayoutId(id),
            name: name.into(),
            viewports: Vec::new(),
        })
        .unwrap();
    }
    let anchor = crate::drawing_title::DrawingTitleField::Sheet.anchor_on(297.0);
    for (id, layout) in [(10u128, 1u128), (11, 3)] {
        b.insert_entity(crate::drawing_title::paper_text(
            EntityId(id),
            LayoutId(layout),
            anchor,
            "SHEET 1/1".into(),
            4.0,
            0,
        ))
        .unwrap();
    }
    let (mut app, mut session, _) = app_from_builder(b);
    run(
        &mut app,
        &mut session,
        CommandId::NewSheet,
        CommandPayload::None,
    )
    .expect("NEWSHEET with hand-made layouts");
    assert_sheet_numbers(
        &app,
        &[
            Some("SHEET 1/4"),
            None,
            Some("SHEET 3/4"),
            Some("SHEET 4/4"),
        ],
    );
}
