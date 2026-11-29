#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn tabledit_sets_one_cell_with_spaces_in_one_undo_step() {
    let (mut app, mut session) = application_with_document();
    let id = create_table(&mut app, &mut session, 3, 2, 5.0, 2.0, p3(10.0, 20.0, 0.0));
    let before_revision = revision(&app);
    let before_undo = undo_depth(&app);
    session.selection.replace([ref_of(id.0)]);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::TableEdit),
        edit_payload(2, 1, "hello world"),
    )
    .expect("TABLEDIT edits the cell");
    assert_eq!(outcome.objects, vec![ObjectId(id.0)]);
    let changes = outcome.changes.as_ref().expect("change set");
    assert_eq!(changes.after.0, before_revision.0 + 1, "one revision bump");
    assert_eq!(changes.changes.len(), 1, "one transaction");
    assert_eq!(undo_depth(&app), before_undo + 1, "one undo step");

    let table = stored_table_of(&app, id);
    assert_eq!(table.cell(1, 0).unwrap().text, "hello world");
    assert_eq!(table.texts(), vec!["hello world".to_string()]);
    assert!(
        table.display().iter().any(|child| matches!(
            child,
            SemanticGeometry::Text { text, .. } if text == "hello world"
        )),
        "the derived display carries the new text: {table:?}"
    );
    let diagnostic = outcome
        .diagnostics
        .iter()
        .find(|diagnostic| diagnostic.code == "tabledit.cell")
        .expect("tabledit.cell");
    assert!(diagnostic.message.contains("2"), "{}", diagnostic.message);
    assert!(diagnostic.message.contains("1"), "{}", diagnostic.message);
    assert!(
        diagnostic.message.contains(&id.0.to_string()),
        "{}",
        diagnostic.message
    );

    // UNDO restores the empty cell; REDO re-applies the same text.
    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .unwrap();
    assert_eq!(stored_table_of(&app, id).cell(1, 0).unwrap().text, "");
    execute(
        &mut app,
        &mut session,
        CommandId::Redo,
        CommandPayload::None,
    )
    .unwrap();
    assert_eq!(
        stored_table_of(&app, id).cell(1, 0).unwrap().text,
        "hello world"
    );

    // FIND sees the edited text in the table.
    let report = execute(
        &mut app,
        &mut session,
        CommandId::FindReport,
        CommandPayload::TextFind {
            needle: "hello world".into(),
            replacement: None,
        },
    )
    .unwrap();
    assert!(
        report
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == "find.result"
                && diagnostic.message.contains("1 match(es)")),
        "{report:?}"
    );
}
#[test]
pub(crate) fn tabledit_without_text_clears_the_cell() {
    let (mut app, mut session) = application_with_document();
    let id = create_table(&mut app, &mut session, 1, 1, 5.0, 2.0, point(0.0, 0.0));
    session.selection.replace([ref_of(id.0)]);
    execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::TableEdit),
        edit_payload(1, 1, "draft"),
    )
    .unwrap();
    assert_eq!(stored_table_of(&app, id).cell(0, 0).unwrap().text, "draft");
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::TableEdit),
        edit_payload(1, 1, ""),
    )
    .expect("an empty text clears the cell");
    assert!(outcome.changes.is_some());
    assert_eq!(stored_table_of(&app, id).cell(0, 0).unwrap().text, "");
    assert!(stored_table_of(&app, id).texts().is_empty());
}
#[test]
pub(crate) fn tabledit_with_the_same_text_is_a_no_op() {
    let (mut app, mut session) = application_with_document();
    let id = create_table(&mut app, &mut session, 1, 1, 5.0, 2.0, point(0.0, 0.0));
    session.selection.replace([ref_of(id.0)]);
    execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::TableEdit),
        edit_payload(1, 1, "same"),
    )
    .unwrap();
    let before_revision = revision(&app);
    let before_undo = undo_depth(&app);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::TableEdit),
        edit_payload(1, 1, "same"),
    )
    .expect("an identical text is a no-op");
    assert!(outcome.changes.is_none(), "{outcome:?}");
    assert!(
        outcome
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == "tabledit.unchanged"),
        "{outcome:?}"
    );
    assert_no_write(&app, before_revision, before_undo);
}
#[test]
pub(crate) fn tabledit_refusals_write_nothing() {
    let (mut app, mut session) = application_with_document();
    let id = create_table(&mut app, &mut session, 3, 2, 5.0, 2.0, point(0.0, 0.0));
    let line = execute(
        &mut app,
        &mut session,
        CommandId::CreateLine,
        CommandPayload::Geometry(Box::new(SemanticGeometry::Line {
            start: point(0.0, 0.0),
            end: point(1.0, 0.0),
        })),
    )
    .expect("a line for the not-table case");
    let line_id = EntityId(line.objects[0].0);
    let before_revision = revision(&app);
    let before_undo = undo_depth(&app);

    // No selection.
    session.selection.clear();
    let error = execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::TableEdit),
        edit_payload(1, 1, "x"),
    )
    .unwrap_err();
    assert!(
        matches!(&error, CadError::InvalidInput(message) if message.starts_with("tabledit.no_selection")),
        "{error:?}"
    );
    assert_no_write(&app, before_revision, before_undo);

    // Multiple selection.
    session.selection.replace([ref_of(id.0), ref_of(line_id.0)]);
    let error = execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::TableEdit),
        edit_payload(1, 1, "x"),
    )
    .unwrap_err();
    assert!(
        matches!(&error, CadError::InvalidInput(message) if message.starts_with("tabledit.multiple")),
        "{error:?}"
    );
    assert_no_write(&app, before_revision, before_undo);

    // A selected non-table.
    session.selection.replace([ref_of(line_id.0)]);
    let error = execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::TableEdit),
        edit_payload(1, 1, "x"),
    )
    .unwrap_err();
    assert!(
        matches!(&error, CadError::InvalidInput(message) if message.starts_with("tabledit.not_table")),
        "{error:?}"
    );
    assert_no_write(&app, before_revision, before_undo);

    // Out-of-range addresses: zero (outside the 1-based space), row 4 and col 3.
    session.selection.replace([ref_of(id.0)]);
    for (row, col) in [(0, 1), (1, 0), (4, 1), (1, 3)] {
        let error = execute(
            &mut app,
            &mut session,
            CommandId::Extended(ExtendedCommandId::TableEdit),
            edit_payload(row, col, "x"),
        )
        .unwrap_err();
        assert!(
            matches!(&error, CadError::InvalidInput(message) if message.starts_with("tabledit.out_of_range")),
            "({row}, {col}): {error:?}"
        );
        assert_no_write(&app, before_revision, before_undo);
    }
    assert!(stored_table_of(&app, id).texts().is_empty());
}
