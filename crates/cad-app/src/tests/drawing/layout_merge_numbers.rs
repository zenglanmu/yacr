//! `LAYOUTMERGE` keeps every surviving sheet's automatic `SHEET n/N` page
//! number in step with the layout table.
//!
//! Merging deletes the source layout, so the remaining sheets' positional page
//! numbers change. The rewrite runs in the same validated batch and undo step
//! as the merge, and is computed on the **post-merge** paper content (the target
//! layout now also holds the source sheet's title row). `renumber_sheet_titles`
//! locates one title row per layout through the `Sheet` anchor and takes the
//! first `TEXT` row at that anchor in entity-id order: when two title blocks
//! share an anchor, only the lower-id row is rewritten and the moved row's old
//! number stays verbatim. A custom title (not shaped `SHEET <d>/<d>`) is never
//! rewritten and a layout without a title block is skipped.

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

fn text_of(app: &Application, id: EntityId) -> Option<String> {
    drawing(app)
        .entity(id)
        .and_then(|entity| match &entity.geometry {
            SemanticGeometry::Text { text, .. } => Some(text.clone()),
            _ => None,
        })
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

fn undo_depth(app: &Application) -> usize {
    app.history
        .get(&DocumentId(1))
        .map(|history| history.undo_depth())
        .unwrap_or(0)
}

fn merge(
    app: &mut Application,
    session: &mut SessionState,
    source: &str,
    target: &str,
) -> CadResult<CommandOutcome> {
    run(
        app,
        session,
        CommandId::LayoutMerge,
        layout_payload(LayoutPayload::Merge {
            source: source.into(),
            target: target.into(),
        }),
    )
}

fn two_sheets() -> (Application, SessionState, LayoutId, LayoutId) {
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
    (app, session, first, second)
}

#[test]
fn layoutmerge_two_sheets_renumber_to_one_of_one_and_undo_restores() {
    let (mut app, mut session, first, second) = two_sheets();
    let first_title = sheet_text_entity(&app, first).expect("sheet 1 title");
    let second_title = sheet_text_entity(&app, second).expect("sheet 2 title");
    let before = drawing(&app).revision();
    let depth = undo_depth(&app);

    let outcome = merge(&mut app, &mut session, "Sheet2", "Sheet1").expect("LAYOUTMERGE");
    assert_eq!(
        outcome
            .diagnostics
            .iter()
            .map(|diagnostic| diagnostic.code.as_str())
            .collect::<Vec<_>>(),
        vec!["layoutmerge.applied"],
        "no extra diagnostic is invented for the page-number rewrite"
    );
    assert_eq!(layout_ids(&app), vec![first]);
    assert_eq!(sheet_text(&app, first).as_deref(), Some("SHEET 1/1"));
    assert_eq!(
        sheet_text_entity(&app, first),
        Some(first_title),
        "the surviving sheet keeps its own title row"
    );
    assert_eq!(
        text_of(&app, second_title).as_deref(),
        Some("SHEET 2/2"),
        "the moved source title is not the first Sheet anchor and keeps its old number"
    );
    assert_eq!(
        drawing(&app).revision(),
        Revision(before.0 + 1),
        "the merge and the rewrite are one revision"
    );
    assert_eq!(undo_depth(&app), depth + 1, "one undo step");

    run(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("undo LAYOUTMERGE");
    assert_eq!(layout_ids(&app), vec![first, second]);
    assert_sheet_numbers(&app, &[Some("SHEET 1/2"), Some("SHEET 2/2")]);
    assert_eq!(
        drawing(&app)
            .entity(second_title)
            .map(|entity| entity.space.clone()),
        Some(SpaceId::Paper(second)),
        "undo moves the source title row back"
    );
    assert_eq!(text_of(&app, second_title).as_deref(), Some("SHEET 2/2"));
    assert_eq!(
        drawing(&app).revision(),
        Revision(before.0 + 2),
        "the undo is one revision"
    );

    run(
        &mut app,
        &mut session,
        CommandId::Redo,
        CommandPayload::None,
    )
    .expect("redo LAYOUTMERGE");
    assert_eq!(layout_ids(&app), vec![first]);
    assert_eq!(sheet_text(&app, first).as_deref(), Some("SHEET 1/1"));
    assert_eq!(
        drawing(&app)
            .entity(second_title)
            .map(|entity| entity.space.clone()),
        Some(SpaceId::Paper(first))
    );
}

#[test]
fn layoutmerge_three_sheets_keep_layout_order_numbers() {
    let (mut app, mut session, first, second) = two_sheets();
    run(
        &mut app,
        &mut session,
        CommandId::NewSheet,
        CommandPayload::None,
    )
    .expect("third sheet");
    let third = layout_named(&app, "Sheet3");
    assert_sheet_numbers(
        &app,
        &[Some("SHEET 1/3"), Some("SHEET 2/3"), Some("SHEET 3/3")],
    );
    let third_title = sheet_text_entity(&app, third).expect("sheet 3 title");
    let before = drawing(&app).revision();

    merge(&mut app, &mut session, "Sheet3", "Sheet1").expect("merge sheet 3 into sheet 1");
    assert_eq!(
        layout_ids(&app),
        vec![first, second],
        "the target keeps its position; the source row is gone"
    );
    assert_sheet_numbers(&app, &[Some("SHEET 1/2"), Some("SHEET 2/2")]);
    assert_eq!(
        text_of(&app, third_title).as_deref(),
        Some("SHEET 3/3"),
        "the moved title row at the same anchor is left verbatim"
    );
    assert_eq!(
        drawing(&app).revision(),
        Revision(before.0 + 1),
        "one revision"
    );

    run(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("undo LAYOUTMERGE");
    assert_eq!(layout_ids(&app), vec![first, second, third]);
    assert_sheet_numbers(
        &app,
        &[Some("SHEET 1/3"), Some("SHEET 2/3"), Some("SHEET 3/3")],
    );
    assert_eq!(text_of(&app, third_title).as_deref(), Some("SHEET 3/3"));
}

#[test]
fn layoutmerge_earlier_sheet_into_later_rewrites_only_the_first_anchor() {
    let (mut app, mut session, first, second) = two_sheets();
    let first_title = sheet_text_entity(&app, first).expect("sheet 1 title");
    let second_title = sheet_text_entity(&app, second).expect("sheet 2 title");
    let before = drawing(&app).revision();

    merge(&mut app, &mut session, "Sheet1", "Sheet2").expect("merge sheet 1 into sheet 2");
    assert_eq!(layout_ids(&app), vec![second]);
    // The moved sheet-1 title has the lower entity id, so it is the first
    // `TEXT` row at the `Sheet` anchor of the merged layout.
    assert_eq!(
        sheet_text(&app, second).as_deref(),
        Some("SHEET 1/1"),
        "the first anchor is rewritten to the single remaining sheet"
    );
    assert_eq!(text_of(&app, first_title).as_deref(), Some("SHEET 1/1"));
    assert_eq!(
        text_of(&app, second_title).as_deref(),
        Some("SHEET 2/2"),
        "the target's own title row is the second anchor hit and stays stale"
    );
    assert_eq!(
        drawing(&app).revision(),
        Revision(before.0 + 1),
        "one revision"
    );

    run(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("undo LAYOUTMERGE");
    assert_eq!(layout_ids(&app), vec![first, second]);
    assert_sheet_numbers(&app, &[Some("SHEET 1/2"), Some("SHEET 2/2")]);
    assert_eq!(text_of(&app, first_title).as_deref(), Some("SHEET 1/2"));
    assert_eq!(text_of(&app, second_title).as_deref(), Some("SHEET 2/2"));
}

#[test]
fn layoutmerge_keeps_custom_titles_verbatim() {
    // Custom title on the target: the rewrite skips it.
    let (mut app, mut session, first, second) = two_sheets();
    let second_title = sheet_text_entity(&app, second).expect("sheet 2 title");
    run(
        &mut app,
        &mut session,
        CommandId::Layout,
        layout_payload(LayoutPayload::Set {
            name: "Sheet1".into(),
        }),
    )
    .expect("switch to sheet 1");
    run(
        &mut app,
        &mut session,
        CommandId::DrawTitle,
        CommandPayload::DrawingTitle(crate::DrawingTitleInput {
            field: "sheet".into(),
            value: "CUSTOM".into(),
        }),
    )
    .expect("DRAWTITLE SHEET on the target");
    let custom_title = sheet_text_entity(&app, first).expect("sheet 1 title");
    merge(&mut app, &mut session, "Sheet2", "Sheet1").expect("merge into the custom sheet");
    assert_eq!(sheet_text(&app, first).as_deref(), Some("CUSTOM"));
    assert_eq!(text_of(&app, custom_title).as_deref(), Some("CUSTOM"));
    assert_eq!(text_of(&app, second_title).as_deref(), Some("SHEET 2/2"));

    // Custom title on the moved source: the rewrite leaves it verbatim and the
    // target's own default title takes the new position.
    let (mut app, mut session, first, second) = two_sheets();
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
        CommandId::DrawTitle,
        CommandPayload::DrawingTitle(crate::DrawingTitleInput {
            field: "sheet".into(),
            value: "SHEET A/B".into(),
        }),
    )
    .expect("DRAWTITLE SHEET on the source");
    let custom = sheet_text_entity(&app, second).expect("sheet 2 title");
    merge(&mut app, &mut session, "Sheet2", "Sheet1").expect("merge the custom sheet");
    assert_eq!(
        sheet_text(&app, first).as_deref(),
        Some("SHEET 1/1"),
        "the target's own default title row is rewritten"
    );
    assert_eq!(
        text_of(&app, custom).as_deref(),
        Some("SHEET A/B"),
        "the user's title is kept verbatim"
    );
}

#[test]
fn layoutmerge_skips_layouts_without_a_title_block() {
    // Two hand-made layouts with no standard frame; layout 1 carries a stale
    // default page text at the A4 anchor, layout 2 has no title block at all.
    let mut b = base_builder();
    for (id, name) in [(1u128, "Manual1"), (2, "Manual2")] {
        b.insert_layout(Layout {
            id: LayoutId(id),
            name: name.into(),
            viewports: Vec::new(),
        })
        .unwrap();
    }
    let anchor = crate::drawing_title::DrawingTitleField::Sheet.anchor_on(297.0);
    b.insert_entity(crate::drawing_title::paper_text(
        EntityId(10),
        LayoutId(1),
        anchor,
        "SHEET 9/9".into(),
        4.0,
        0,
    ))
    .unwrap();
    let (mut app, mut session, _) = app_from_builder(b);
    merge(&mut app, &mut session, "Manual2", "Manual1").expect("merge into the titled sheet");
    assert_eq!(layout_ids(&app), vec![LayoutId(1)]);
    assert_eq!(
        sheet_text(&app, LayoutId(1)).as_deref(),
        Some("SHEET 1/1"),
        "the stale default page text is corrected for the one remaining sheet"
    );
}

#[test]
fn layoutmerge_same_layout_refusal_writes_nothing_and_keeps_numbers() {
    let (mut app, mut session, first, second) = two_sheets();
    let before = drawing(&app).revision();
    let depth = undo_depth(&app);
    let error = merge(&mut app, &mut session, "Sheet1", "Sheet1")
        .expect_err("merging a layout into itself is refused");
    let message = format!("{error}");
    assert!(message.contains("layoutmerge.same_layout"), "{message}");
    assert_eq!(drawing(&app).revision(), before);
    assert_eq!(undo_depth(&app), depth);
    assert_eq!(layout_ids(&app), vec![first, second]);
    assert_sheet_numbers(&app, &[Some("SHEET 1/2"), Some("SHEET 2/2")]);
}
