#![allow(unused_imports, unused_macros)]
use super::*;

/// One replace across model space and two layouts: one transaction, one undo
/// step, and a full round trip back to the previous state.
#[test]
pub(crate) fn find_replace_touches_model_space_and_two_layouts_in_one_undo_step() {
    let (mut app, mut session) = multi_space_app();
    let revision_before = revision(&app);
    let undo_before = undo_depth(&app);

    let report = run(&mut app, &mut session, CommandId::FindReport, "alpha", None).unwrap();
    let message = report_message(&report);
    assert!(message.contains("3 match(es)"), "{message}");
    assert!(message.contains("model space: 1 match(es)"), "{message}");
    assert!(
        message.contains("layout 'Details': 1 match(es)"),
        "{message}"
    );
    assert!(message.contains("layout 'Notes': 1 match(es)"), "{message}");

    let outcome = run(
        &mut app,
        &mut session,
        CommandId::FindReplace,
        "alpha",
        Some("beta"),
    )
    .unwrap();
    assert_eq!(outcome.objects.len(), 3, "all three spaces are edited");
    assert_eq!(undo_depth(&app), undo_before + 1, "one transaction");
    assert_ne!(revision(&app), revision_before);
    let replaced = outcome
        .diagnostics
        .iter()
        .find(|diagnostic| diagnostic.code == "find.replaced")
        .expect("a replace report");
    assert!(
        replaced.message.contains("model space: 1"),
        "{}",
        replaced.message
    );
    assert!(
        replaced.message.contains("layout 'Notes': 1"),
        "{}",
        replaced.message
    );
    assert_eq!(stored(&app, MODEL_TEXT), "beta one");
    assert_eq!(stored(&app, DETAIL_TEXT), "beta two");
    // The MTEXT keeps its stored paragraph break.
    assert_eq!(stored(&app, NOTES_MTEXT), "beta \\Pthree");

    // One undo restores every space.
    app.execute(&mut session, command(CommandId::Undo, CommandPayload::None))
        .unwrap();
    assert_eq!(stored(&app, MODEL_TEXT), "alpha one");
    assert_eq!(stored(&app, DETAIL_TEXT), "alpha two");
    assert_eq!(stored(&app, NOTES_MTEXT), "alpha \\Pthree");
    assert_eq!(undo_depth(&app), undo_before);
    // Undo replays as its own revision, so compare content, not the counter.
    assert_ne!(revision(&app), revision_before);
}
/// A table cell is text too: it is matched on its drawn `°` (not the stored
/// `%%d`), the report names the cell, and a replace rewrites the escape.
#[test]
pub(crate) fn find_matches_a_table_cell_on_its_drawn_escape() {
    let (mut app, mut session) = table_app();
    let outcome = run(&mut app, &mut session, CommandId::FindReport, "°", None).unwrap();
    let message = report_message(&outcome);
    assert!(message.contains("1 match(es)"), "{message}");
    assert!(message.contains("cells: row 0, column 0"), "{message}");
    // The preview starts at the match, on the drawn degree sign.
    assert!(message.contains("first: ° hot"), "{message}");

    // The stored escape is markup, so it is not a match.
    let outcome = run(&mut app, &mut session, CommandId::FindReport, "%%d", None).unwrap();
    assert!(
        report_message(&outcome).contains("0 match(es)"),
        "{}",
        report_message(&outcome)
    );

    run(
        &mut app,
        &mut session,
        CommandId::FindReplace,
        "°",
        Some("deg"),
    )
    .unwrap();
    assert_eq!(stored_cell(&app, TABLE, 0, 0), "20deg hot");

    // A cell is single-line: a line-breaking replacement is still refused.
    let revision_before = revision(&app);
    let error = run(
        &mut app,
        &mut session,
        CommandId::FindReplace,
        "hot",
        Some("a\nb"),
    )
    .unwrap_err();
    assert!(
        matches!(error, CadError::InvalidInput(ref message) if message.contains("text.single_line_newline")),
        "{error:?}"
    );
    assert_eq!(revision(&app), revision_before);
    assert_eq!(stored_cell(&app, TABLE, 0, 0), "20deg hot");
}
/// A refusal in one space writes nothing in **any** space: the model-space edit
/// planned first is not committed, and no undo entry is recorded.
#[test]
pub(crate) fn find_refusal_writes_nothing_in_any_space() {
    let (mut app, mut session) = refusal_app();
    let revision_before = revision(&app);
    let undo_before = undo_depth(&app);

    // `1st model` (model space) would be replaced; `x\S1/2;y` (layout) only
    // partly matches, which is the named refusal.
    let error = run(
        &mut app,
        &mut session,
        CommandId::FindReplace,
        "1",
        Some("2"),
    )
    .unwrap_err();
    assert!(
        matches!(error, CadError::Unsupported(ref message) if message.contains("find.mtext_partial_code")),
        "{error:?}"
    );
    assert_eq!(
        stored(&app, MODEL_TEXT),
        "1st model",
        "model space untouched"
    );
    assert_eq!(stored(&app, SHEET_FRACTION), "x\\S1/2;y");
    assert_eq!(revision(&app), revision_before);
    assert_eq!(undo_depth(&app), undo_before);
}
/// Text inside a block definition is reported (named, with a count) but never
/// edited by FIND: one definition's text is shared by every instance.
#[test]
pub(crate) fn find_reports_block_definition_text_as_a_read_only_channel() {
    let (mut app, mut session) = block_app();
    let revision_before = revision(&app);
    let undo_before = undo_depth(&app);

    let outcome = run(&mut app, &mut session, CommandId::FindReport, "frame", None).unwrap();
    let message = report_message(&outcome);
    // No editable hit: the INSERT carries no text of its own.
    assert!(message.contains("0 match(es)"), "{message}");
    assert!(
        message.contains("block definitions / external references, read-only"),
        "{message}"
    );
    assert!(message.contains("(edit with BEDIT or XREF)"), "{message}");
    assert!(message.contains("'Frame': 1 match(es)"), "{message}");
    assert!(message.contains("41"), "the member id is named: {message}");

    // A replace edits nothing: the definition is not an editable channel.
    run(
        &mut app,
        &mut session,
        CommandId::FindReplace,
        "frame",
        Some("grid"),
    )
    .unwrap();
    assert_eq!(stored(&app, BLOCK_MEMBER), "frame label");
    assert_eq!(revision(&app), revision_before);
    assert_eq!(undo_depth(&app), undo_before);
}
