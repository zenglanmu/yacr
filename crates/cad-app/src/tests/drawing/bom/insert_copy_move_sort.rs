//! `BOMINSERT` / `BOMCOPY` / `BOMMOVEUP` / `BOMMOVEDOWN` / `BOMSORT`: row
//! insertion, duplication, reordering and sorting on the active sheet.

#![allow(unused_imports, unused_macros)]
use super::*;

fn run_bom(
    app: &mut Application,
    session: &mut SessionState,
    id: CommandId,
    payload: CommandPayload,
) -> CommandOutcome {
    app.execute(
        session,
        Command {
            schema_version: 1,
            id,
            document: DocumentId(1),
            viewport: ViewportId(1),
            payload,
        },
    )
    .expect("BOM edit")
}

fn refuse_bom(
    app: &mut Application,
    session: &mut SessionState,
    id: CommandId,
    payload: CommandPayload,
) -> String {
    let error = app
        .execute(
            session,
            Command {
                schema_version: 1,
                id,
                document: DocumentId(1),
                viewport: ViewportId(1),
                payload,
            },
        )
        .expect_err("refused");
    format!("{error}")
}

fn rows(session: &SessionState) -> Vec<(u32, String, u64)> {
    session
        .drawing_bom
        .first()
        .expect("table")
        .rows
        .iter()
        .map(|row| (row.item, row.part.clone(), row.quantity))
        .collect()
}

fn insert(part: &str, quantity: u64) -> CommandPayload {
    CommandPayload::BomInsert(crate::BomInsertInput {
        part: part.into(),
        quantity,
    })
}

fn copy(item: u32, quantity: Option<u64>) -> CommandPayload {
    CommandPayload::BomCopy(crate::BomCopyInput { item, quantity })
}

fn move_row(item: u32) -> CommandPayload {
    CommandPayload::BomMove(crate::BomMoveInput { item })
}

fn sort(field: crate::BomSortField) -> CommandPayload {
    CommandPayload::BomSort(crate::BomSortInput { field })
}

#[test]
pub(crate) fn bominsert_appends_with_the_next_item_and_default_or_explicit_quantity() {
    let (mut app, mut session) = bom_app(true);
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    execute(&mut app, &mut session, CommandId::DrawBom);
    let before = app.workspace.documents[&DocumentId(1)].drawing.revision();
    let undo_before = app.history[&DocumentId(1)].undo_depth();
    edit(
        &mut app,
        &mut session,
        CommandId::BomInsert,
        insert("PART_C", 1),
    );
    assert_eq!(
        rows(&session),
        vec![
            (1, "PART_A".into(), 2),
            (2, "PART_B".into(), 1),
            (3, "PART_C".into(), 1),
        ]
    );
    assert_eq!(
        app.workspace.documents[&DocumentId(1)].drawing.revision(),
        Revision(before.0 + 1)
    );
    assert_eq!(app.history[&DocumentId(1)].undo_depth(), undo_before + 1);
    assert!(paper_texts(&app).iter().any(|text| text == "PART_C"));
    // A quoted-with-spaces name and an explicit quantity both round-trip.
    edit(
        &mut app,
        &mut session,
        CommandId::BomInsert,
        insert("PART D", 4),
    );
    assert_eq!(
        rows(&session).last().cloned(),
        Some((4, "PART D".into(), 4))
    );
    // The part grammar refuses empty, oversized and control-character names.
    let before_refusals = app.workspace.documents[&DocumentId(1)].drawing.revision();
    for part in ["".to_string(), "x".repeat(129), "BAD\u{7}".to_string()] {
        let error = refuse_bom(
            &mut app,
            &mut session,
            CommandId::BomInsert,
            insert(&part, 1),
        );
        assert!(error.contains("drawing.bom_part"), "{part:?}: {error}");
    }
    assert_eq!(rows(&session).len(), 4);
    assert_eq!(
        app.workspace.documents[&DocumentId(1)].drawing.revision(),
        before_refusals
    );
}

#[test]
pub(crate) fn bomcopy_duplicates_values_and_rejects_an_unknown_item() {
    let (mut app, mut session) = bom_app(true);
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    execute(&mut app, &mut session, CommandId::DrawBom);
    column(&mut app, &mut session, "ADD", "DESCRIPTION", "Description").expect("column");
    edit(
        &mut app,
        &mut session,
        CommandId::BomSet,
        CommandPayload::BomSet(crate::BomSetInput {
            item: 1,
            field: "DESCRIPTION".into(),
            value: "BRACKET".into(),
        }),
    );
    let before = app.workspace.documents[&DocumentId(1)].drawing.revision();
    let undo_before = app.history[&DocumentId(1)].undo_depth();
    edit(&mut app, &mut session, CommandId::BomCopy, copy(1, Some(7)));
    let table = session.drawing_bom.first().expect("table");
    assert_eq!(table.rows.len(), 3);
    let copied = table.rows.last().expect("copy");
    assert_eq!(copied.item, 3);
    assert_eq!(copied.part, "PART_A");
    assert_eq!(
        copied.quantity, 7,
        "the explicit quantity overrides the copy"
    );
    assert_eq!(copied.values["DESCRIPTION"], "BRACKET");
    assert_eq!(
        app.workspace.documents[&DocumentId(1)].drawing.revision(),
        Revision(before.0 + 1)
    );
    assert_eq!(app.history[&DocumentId(1)].undo_depth(), undo_before + 1);
    // No override: the copy keeps the source quantity.
    edit(&mut app, &mut session, CommandId::BomCopy, copy(1, None));
    assert_eq!(
        rows(&session).last().cloned(),
        Some((4, "PART_A".into(), 2))
    );
    // An unknown item writes nothing.
    let before_unknown = app.workspace.documents[&DocumentId(1)].drawing.revision();
    let error = refuse_bom(&mut app, &mut session, CommandId::BomCopy, copy(99, None));
    assert!(error.contains("drawing.bom_item"), "{error}");
    assert_eq!(rows(&session).len(), 4);
    assert_eq!(
        app.workspace.documents[&DocumentId(1)].drawing.revision(),
        before_unknown
    );
}

#[test]
pub(crate) fn bommove_swaps_and_renumbers_and_the_edges_are_unchanged() {
    let (mut app, mut session) = bom_app(true);
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    execute(&mut app, &mut session, CommandId::DrawBom);
    assert_eq!(
        rows(&session)
            .into_iter()
            .map(|(item, part, _)| (item, part))
            .collect::<Vec<_>>(),
        vec![(1, "PART_A".into()), (2, "PART_B".into())]
    );
    let before = app.workspace.documents[&DocumentId(1)].drawing.revision();
    let undo_before = app.history[&DocumentId(1)].undo_depth();
    edit(&mut app, &mut session, CommandId::BomMoveUp, move_row(2));
    assert_eq!(
        rows(&session)
            .into_iter()
            .map(|(item, part, _)| (item, part))
            .collect::<Vec<_>>(),
        vec![(1, "PART_B".into()), (2, "PART_A".into())]
    );
    assert_eq!(
        app.workspace.documents[&DocumentId(1)].drawing.revision(),
        Revision(before.0 + 1)
    );
    assert_eq!(app.history[&DocumentId(1)].undo_depth(), undo_before + 1);
    edit(&mut app, &mut session, CommandId::BomMoveDown, move_row(1));
    assert_eq!(
        rows(&session)
            .into_iter()
            .map(|(item, part, _)| (item, part))
            .collect::<Vec<_>>(),
        vec![(1, "PART_A".into()), (2, "PART_B".into())]
    );
    // The edge rows are named no-ops: no revision bump, no undo entry.
    let before_first = app.workspace.documents[&DocumentId(1)].drawing.revision();
    let undo_first = app.history[&DocumentId(1)].undo_depth();
    let outcome = run_bom(&mut app, &mut session, CommandId::BomMoveUp, move_row(1));
    assert!(outcome.changes.is_none());
    assert_eq!(
        app.workspace.documents[&DocumentId(1)].drawing.revision(),
        before_first
    );
    assert_eq!(app.history[&DocumentId(1)].undo_depth(), undo_first);
    assert!(outcome
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code == "BOMMOVEUP"
            && diagnostic.message.contains("already first")));
    let outcome = run_bom(&mut app, &mut session, CommandId::BomMoveDown, move_row(2));
    assert!(outcome.changes.is_none());
    assert_eq!(
        app.workspace.documents[&DocumentId(1)].drawing.revision(),
        before_first
    );
    assert_eq!(app.history[&DocumentId(1)].undo_depth(), undo_first);
    assert!(outcome
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code == "BOMMOVEDOWN"
            && diagnostic.message.contains("already last")));
    // An unknown item is refused and writes nothing.
    let error = refuse_bom(&mut app, &mut session, CommandId::BomMoveUp, move_row(42));
    assert!(error.contains("drawing.bom_item"), "{error}");
}

#[test]
pub(crate) fn bomsort_orders_by_part_case_insensitively_and_by_quantity_descending() {
    let (mut app, mut session) = bom_app(true);
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    execute(&mut app, &mut session, CommandId::DrawBom);
    edit(
        &mut app,
        &mut session,
        CommandId::BomSet,
        CommandPayload::BomSet(crate::BomSetInput {
            item: 1,
            field: "PART".into(),
            value: "beta".into(),
        }),
    );
    edit(
        &mut app,
        &mut session,
        CommandId::BomSet,
        CommandPayload::BomSet(crate::BomSetInput {
            item: 2,
            field: "PART".into(),
            value: "Alpha".into(),
        }),
    );
    edit(
        &mut app,
        &mut session,
        CommandId::BomSet,
        CommandPayload::BomSet(crate::BomSetInput {
            item: 2,
            field: "QTY".into(),
            value: "2".into(),
        }),
    );
    edit(
        &mut app,
        &mut session,
        CommandId::BomInsert,
        insert("alpha", 5),
    );
    // QTY: alpha(5) first, then the two qty-2 rows in their original order.
    let before = app.workspace.documents[&DocumentId(1)].drawing.revision();
    let undo_before = app.history[&DocumentId(1)].undo_depth();
    edit(
        &mut app,
        &mut session,
        CommandId::BomSort,
        sort(crate::BomSortField::Quantity),
    );
    assert_eq!(
        rows(&session)
            .into_iter()
            .map(|(item, part, _)| (item, part))
            .collect::<Vec<_>>(),
        vec![(1, "alpha".into()), (2, "beta".into()), (3, "Alpha".into()),]
    );
    assert_eq!(
        app.workspace.documents[&DocumentId(1)].drawing.revision(),
        Revision(before.0 + 1)
    );
    assert_eq!(app.history[&DocumentId(1)].undo_depth(), undo_before + 1);
    // PART: case-insensitive ascending, the two equal keys keep row order.
    edit(
        &mut app,
        &mut session,
        CommandId::BomSort,
        sort(crate::BomSortField::Part),
    );
    assert_eq!(
        rows(&session)
            .into_iter()
            .map(|(item, part, _)| (item, part))
            .collect::<Vec<_>>(),
        vec![(1, "alpha".into()), (2, "Alpha".into()), (3, "beta".into()),]
    );
    // Sorting the already ordered table is a named no-op.
    let before_noop = app.workspace.documents[&DocumentId(1)].drawing.revision();
    let undo_noop = app.history[&DocumentId(1)].undo_depth();
    let outcome = run_bom(
        &mut app,
        &mut session,
        CommandId::BomSort,
        sort(crate::BomSortField::Part),
    );
    assert!(outcome.changes.is_none());
    assert_eq!(
        app.workspace.documents[&DocumentId(1)].drawing.revision(),
        before_noop
    );
    assert_eq!(app.history[&DocumentId(1)].undo_depth(), undo_noop);
    assert!(outcome
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code == "BOMSORT"));
}

#[test]
pub(crate) fn the_five_new_row_commands_refuse_model_missing_and_rollup() {
    fn payloads() -> Vec<(CommandId, CommandPayload)> {
        vec![
            (CommandId::BomInsert, insert("PART_C", 1)),
            (CommandId::BomCopy, copy(1, None)),
            (CommandId::BomMoveUp, move_row(1)),
            (CommandId::BomMoveDown, move_row(1)),
            (CommandId::BomSort, sort(crate::BomSortField::Part)),
        ]
    }

    let (mut app, mut session) = bom_app(true);
    // Model space: no active paper sheet.
    for (id, payload) in payloads() {
        let error = refuse_bom(&mut app, &mut session, id, payload);
        assert!(error.contains("drawing.no_sheet"), "{id:?}: {error}");
    }
    // A sheet with no BOM is the missing-table refusal.
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    for (id, payload) in payloads() {
        let error = refuse_bom(&mut app, &mut session, id, payload);
        assert!(error.contains("drawing.bom_missing"), "{id:?}: {error}");
    }
    // A cross-sheet roll-up is read-only for every one of the five.
    execute(&mut app, &mut session, CommandId::DrawBom);
    execute(&mut app, &mut session, CommandId::NewSheet);
    execute(&mut app, &mut session, CommandId::DrawBom);
    execute(&mut app, &mut session, CommandId::NewSheet);
    rollup(&mut app, &mut session).expect("roll-up");
    for (id, payload) in payloads() {
        let error = refuse_bom(&mut app, &mut session, id, payload);
        assert!(error.contains("drawing.bom_rollup"), "{id:?}: {error}");
    }
}
