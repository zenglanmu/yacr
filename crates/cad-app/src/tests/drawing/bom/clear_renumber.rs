//! `BOMCLEAR` / `BOMRENUMBER`: clear and renumber the active sheet's BOM.

#![allow(unused_imports, unused_macros)]
use super::*;

fn refuse(app: &mut Application, session: &mut SessionState, id: CommandId) -> String {
    let error = app
        .execute(
            session,
            Command {
                schema_version: 1,
                id,
                document: DocumentId(1),
                viewport: ViewportId(1),
                payload: CommandPayload::None,
            },
        )
        .expect_err("refused");
    format!("{error}")
}

#[test]
pub(crate) fn bomclear_removes_the_paper_rows_and_the_session_table() {
    let (mut app, mut session) = bom_app(true);
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    execute(&mut app, &mut session, CommandId::DrawBom);
    assert!(paper_texts(&app).iter().any(|text| text == "ITEM"));
    let before = app.workspace.documents[&DocumentId(1)].drawing.revision();
    let undo_before = app.history[&DocumentId(1)].undo_depth();
    let outcome = execute(&mut app, &mut session, CommandId::BomClear);
    assert!(session.drawing_bom.is_empty(), "the session row is dropped");
    assert!(
        !paper_texts(&app).iter().any(|text| text == "ITEM"),
        "the whole paper table is removed"
    );
    assert_eq!(
        app.workspace.documents[&DocumentId(1)].drawing.revision(),
        Revision(before.0 + 1)
    );
    assert_eq!(app.history[&DocumentId(1)].undo_depth(), undo_before + 1);
    assert!(!outcome.objects.is_empty());
    let change_set = outcome.changes.expect("a real clear publishes a ChangeSet");
    assert_eq!(change_set.before, before);
    assert_eq!(change_set.after, Revision(before.0 + 1));
    assert!(!change_set.changes.is_empty(), "the paper rows are deleted");
    assert!(outcome
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code == "drawing.bom_cleared"));
}

#[test]
pub(crate) fn bomrenumber_rewrites_non_sequential_items_and_rebuilds_the_table() {
    let (mut app, mut session) = bom_app(true);
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    execute(&mut app, &mut session, CommandId::DrawBom);
    // Make the stored items non-sequential without touching the paper table.
    {
        let table = session.drawing_bom.first_mut().expect("table");
        table.rows[0].item = 5;
        table.rows[1].item = 9;
    }
    let before = app.workspace.documents[&DocumentId(1)].drawing.revision();
    let outcome = execute(&mut app, &mut session, CommandId::BomRenumber);
    let table = session.drawing_bom.first().expect("table");
    let items: Vec<u32> = table.rows.iter().map(|row| row.item).collect();
    assert_eq!(items, vec![1, 2], "renumbered sequentially in row order");
    assert_eq!(
        app.workspace.documents[&DocumentId(1)].drawing.revision(),
        Revision(before.0 + 1)
    );
    assert!(outcome.changes.is_some());
    assert!(outcome.diagnostics.iter().any(|diagnostic| {
        diagnostic.code == "drawing.bom_edited" && diagnostic.message.contains("BOMRENUMBER")
    }));
}

#[test]
pub(crate) fn bomrenumber_is_unchanged_on_an_already_sequential_table() {
    let (mut app, mut session) = bom_app(true);
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    execute(&mut app, &mut session, CommandId::DrawBom);
    let before = app.workspace.documents[&DocumentId(1)].drawing.revision();
    let undo_before = app.history[&DocumentId(1)].undo_depth();
    let outcome = execute(&mut app, &mut session, CommandId::BomRenumber);
    assert!(outcome.changes.is_none(), "no revision/undo for a no-op");
    assert_eq!(
        app.workspace.documents[&DocumentId(1)].drawing.revision(),
        before
    );
    assert_eq!(app.history[&DocumentId(1)].undo_depth(), undo_before);
    assert!(outcome
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code == "BOMRENUMBER"));
}

#[test]
pub(crate) fn bomclear_and_bomrenumber_refuse_missing_sheet_and_rollup() {
    let (mut app, mut session) = bom_app(true);
    // No paper sheet is active yet: model space is a stable refusal.
    for id in [CommandId::BomClear, CommandId::BomRenumber] {
        let error = refuse(&mut app, &mut session, id);
        assert!(error.contains("drawing.no_sheet"), "{error}");
    }
    // A sheet with no BOM is the missing-table refusal.
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    for id in [CommandId::BomClear, CommandId::BomRenumber] {
        let error = refuse(&mut app, &mut session, id);
        assert!(error.contains("drawing.bom_missing"), "{error}");
    }
    // A cross-sheet roll-up is read-only for both commands.
    execute(&mut app, &mut session, CommandId::DrawBom);
    execute(&mut app, &mut session, CommandId::NewSheet);
    execute(&mut app, &mut session, CommandId::DrawBom);
    execute(&mut app, &mut session, CommandId::NewSheet);
    rollup(&mut app, &mut session).expect("roll-up");
    for id in [CommandId::BomClear, CommandId::BomRenumber] {
        let error = refuse(&mut app, &mut session, id);
        assert!(error.contains("drawing.bom_rollup"), "{error}");
    }
}
