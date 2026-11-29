#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn getsel_accepts_layer_type_color_linetype_and_space() {
    let (mut app, mut session) = filter_app();
    run(
        &mut app,
        &mut session,
        CommandId::GetSelection,
        filter("LAYER", "WALLS", SelectionMode::Replace),
    )
    .unwrap();
    assert_eq!(ids(&session), vec![LINE_RED, CIRCLE]);

    run(
        &mut app,
        &mut session,
        CommandId::GetSelection,
        filter("TYPE", "LINE", SelectionMode::Replace),
    )
    .unwrap();
    assert_eq!(ids(&session), vec![LINE_RED, LINE_PLAIN]);

    run(
        &mut app,
        &mut session,
        CommandId::GetSelection,
        filter("COLOR", "aci:1", SelectionMode::Replace),
    )
    .unwrap();
    assert_eq!(ids(&session), vec![LINE_RED]);

    run(
        &mut app,
        &mut session,
        CommandId::GetSelection,
        filter("LINETYPE", "ByLayer", SelectionMode::Replace),
    )
    .unwrap();
    assert_eq!(
        ids(&session),
        vec![LINE_RED, LINE_PLAIN, CIRCLE, TEXT, MTEXT, LEADER]
    );

    run(
        &mut app,
        &mut session,
        CommandId::GetSelection,
        filter("SPACE", "Model", SelectionMode::Replace),
    )
    .unwrap();
    assert_eq!(
        ids(&session),
        vec![LINE_RED, LINE_PLAIN, CIRCLE, TEXT, MTEXT, LEADER]
    );

    // A richer QSELECT/FILTER property is still refused by name.
    let error = run(
        &mut app,
        &mut session,
        CommandId::GetSelection,
        filter("TEXT", "hello", SelectionMode::Replace),
    )
    .unwrap_err();
    assert!(
        matches!(error, CadError::InvalidInput(ref m) if m.contains("getsel.unknown_property"))
    );
}
#[test]
pub(crate) fn selectcount_counts_by_the_template_signature_and_is_read_only() {
    // `SSX` is a separate Express-Tool criteria builder (its own contract file);
    // `SELECTCOUNT` keeps the five-property template signature: the red line on
    // WALLS is the only object with that exact combination.
    let (mut app, mut session) = filter_app();
    session.selection.insert(model_ref(LINE_RED));
    let undo_before = undo_depth(&app);
    let selection_before = session.selection.clone();
    let revision_before = revision(&app);

    let count = run(
        &mut app,
        &mut session,
        CommandId::SelectCount,
        CommandPayload::None,
    )
    .unwrap();
    assert_eq!(session.selection, selection_before);
    assert_eq!(revision(&app), revision_before);
    assert!(count
        .diagnostics
        .iter()
        .any(|d| d.code == "selectcount.result" && d.message.contains("1 model-space object(s)")));

    // Add a second line with the same five properties: the count follows.
    {
        let document = app.workspace.documents.get_mut(&DocumentId(1)).unwrap();
        let mut candidate = document.drawing.as_ref().clone();
        let mut transaction = candidate
            .begin_drawing_transaction("test duplicate", TransactionId(90))
            .unwrap();
        transaction
            .insert_entity(entity(
                EntityId(20),
                "AcDbLine",
                LayerId(3),
                line((2.0, 2.0), (3.0, 2.0)),
            ))
            .unwrap();
        transaction.commit().unwrap();
        document.drawing = Arc::new(candidate);
    }
    {
        let document = app.workspace.documents.get_mut(&DocumentId(1)).unwrap();
        let mut candidate = document.drawing.as_ref().clone();
        let mut transaction = candidate
            .begin_drawing_transaction("test colour", TransactionId(91))
            .unwrap();
        transaction
            .update_entity_display(
                EntityId(20),
                EntityRenderAttributes {
                    clip: None,
                    color: EntityColor::Explicit([255, 0, 0]),
                    ..EntityRenderAttributes::default()
                },
            )
            .unwrap();
        transaction.commit().unwrap();
        document.drawing = Arc::new(candidate);
    }
    session.selection.replace([model_ref(LINE_RED)]);
    let count = run(
        &mut app,
        &mut session,
        CommandId::SelectCount,
        CommandPayload::None,
    )
    .unwrap();
    assert!(count
        .diagnostics
        .iter()
        .any(|d| d.code == "selectcount.result" && d.message.contains("2 model-space object(s)")));
    assert_eq!(undo_depth(&app), undo_before);
}
#[test]
pub(crate) fn selectcount_is_model_space_only_and_refuses_paper_space_by_name() {
    // The count is defined over model space; a paper layout is the stable named
    // refusal `selectcount.model_space_only` (never a silently empty count), and
    // the refusal writes nothing.
    let (mut app, mut session) = filter_app();
    session.selection.insert(model_ref(LINE_RED));
    session.active_space = SpaceId::Paper(LayoutId(1));
    let undo_before = undo_depth(&app);
    let revision_before = revision(&app);
    let selection_before = session.selection.clone();
    let error = run(
        &mut app,
        &mut session,
        CommandId::SelectCount,
        CommandPayload::None,
    )
    .unwrap_err();
    assert!(
        matches!(error, CadError::Unsupported(ref message) if message.contains("selectcount.model_space_only")),
        "{error:?}"
    );
    assert_eq!(session.selection, selection_before);
    assert_eq!(revision(&app), revision_before);
    assert_eq!(undo_depth(&app), undo_before);
}
#[test]
pub(crate) fn ssx_and_selectcount_refuse_an_empty_selection() {
    let (mut app, mut session) = filter_app();
    let error = run(
        &mut app,
        &mut session,
        CommandId::SelectMatchingProperties,
        CommandPayload::None,
    )
    .unwrap_err();
    assert!(matches!(error, CadError::InvalidInput(ref m) if m.contains("ssx.selection_required")));

    let error = run(
        &mut app,
        &mut session,
        CommandId::SelectCount,
        CommandPayload::None,
    )
    .unwrap_err();
    assert!(
        matches!(error, CadError::InvalidInput(ref m) if m.contains("selectcount.selection_required"))
    );
}
#[test]
pub(crate) fn find_report_is_read_only_and_case_insensitive_across_text_mtext_and_mleader() {
    let (mut app, mut session) = filter_app();
    let revision_before = revision(&app);
    let undo_before = undo_depth(&app);
    let selection_before = session.selection.clone();

    for id in [CommandId::FindReport, CommandId::FindReplace] {
        let outcome = run(
            &mut app,
            &mut session,
            id,
            CommandPayload::TextFind {
                needle: "HELLO".into(),
                replacement: None,
            },
        )
        .unwrap();
        let diagnostic = outcome
            .diagnostics
            .iter()
            .find(|d| d.code == "find.result")
            .expect("a find report");
        assert!(
            diagnostic.message.contains("3 match(es)"),
            "TEXT + MTEXT + MULTILEADER: {}",
            diagnostic.message
        );
        assert!(
            diagnostic.message.contains("Hello World"),
            "{}",
            diagnostic.message
        );
    }
    assert_eq!(revision(&app), revision_before);
    assert_eq!(undo_depth(&app), undo_before);
    assert_eq!(session.selection, selection_before);
}
#[test]
pub(crate) fn find_replace_is_one_transaction_and_one_undo_step() {
    let (mut app, mut session) = filter_app();
    let revision_before = revision(&app);
    let undo_before = undo_depth(&app);

    let outcome = run(
        &mut app,
        &mut session,
        CommandId::FindReplace,
        CommandPayload::TextFind {
            needle: "hello".into(),
            replacement: Some("Howdy".into()),
        },
    )
    .unwrap();
    assert!(outcome.changes.is_some());
    assert_eq!(undo_depth(&app), undo_before + 1);
    assert_ne!(revision(&app), revision_before);
    assert_eq!(text_value(&entity_in(&app, TEXT)), Some("Howdy World"));
    assert_eq!(
        text_value(&entity_in(&app, MTEXT)),
        Some("Howdy \\Pworld"),
        "the stored MTEXT paragraph break is untouched"
    );
    assert_eq!(
        text_value(&entity_in(&app, LEADER)),
        Some("Howdy Leader"),
        "the MULTILEADER text and its rebuilt display agree"
    );

    // One undo restores every target.
    app.execute(&mut session, command(CommandId::Undo, CommandPayload::None))
        .unwrap();
    assert_eq!(text_value(&entity_in(&app, TEXT)), Some("Hello World"));
    assert_eq!(text_value(&entity_in(&app, MTEXT)), Some("hello \\Pworld"));
    assert_eq!(text_value(&entity_in(&app, LEADER)), Some("Hello Leader"));
}
#[test]
pub(crate) fn find_replace_refuses_a_newline_on_single_line_text() {
    let (mut app, mut session) = filter_app();
    let revision_before = revision(&app);

    let error = run(
        &mut app,
        &mut session,
        CommandId::FindReplace,
        CommandPayload::TextFind {
            needle: "World".into(),
            replacement: Some("a\nb".into()),
        },
    )
    .unwrap_err();
    assert!(
        matches!(error, CadError::InvalidInput(ref m) if m.contains("text.single_line_newline")),
        "{error:?}"
    );
    assert_eq!(revision(&app), revision_before);
    assert_eq!(text_value(&entity_in(&app, TEXT)), Some("Hello World"));
}
#[test]
pub(crate) fn find_refuses_an_empty_needle_and_report_only_replacement() {
    let (mut app, mut session) = filter_app();
    let error = run(
        &mut app,
        &mut session,
        CommandId::FindReport,
        CommandPayload::TextFind {
            needle: String::new(),
            replacement: None,
        },
    )
    .unwrap_err();
    assert!(matches!(error, CadError::InvalidInput(ref m) if m.contains("find.empty_needle")));

    let error = run(
        &mut app,
        &mut session,
        CommandId::FindReport,
        CommandPayload::TextFind {
            needle: "x".into(),
            replacement: Some("y".into()),
        },
    )
    .unwrap_err();
    assert!(matches!(error, CadError::InvalidInput(ref m) if m.contains("find.report_only")));
}
#[test]
pub(crate) fn hide_isolate_and_unisolate_are_session_only() {
    let (mut app, mut session) = filter_app();
    let revision_before = revision(&app);
    let undo_before = undo_depth(&app);

    // HIDEOBJECTS hides the selection and clears it.
    session
        .selection
        .replace([model_ref(LINE_PLAIN), model_ref(CIRCLE)]);
    run(
        &mut app,
        &mut session,
        CommandId::HideObjects,
        CommandPayload::None,
    )
    .unwrap();
    assert_eq!(session.hidden_entities.len(), 2);
    assert!(session.hidden_entities.contains(&model_ref(LINE_PLAIN)));
    assert!(session.selection.is_empty());
    assert_eq!(revision(&app), revision_before);
    assert_eq!(undo_depth(&app), undo_before);

    // UNISOLATEOBJECTS clears it.
    run(
        &mut app,
        &mut session,
        CommandId::UnisolateObjects,
        CommandPayload::None,
    )
    .unwrap();
    assert!(session.hidden_entities.is_empty());

    // ISOLATEOBJECTS hides every model-space entity except the selection.
    session.selection.replace([model_ref(TEXT)]);
    run(
        &mut app,
        &mut session,
        CommandId::IsolateObjects,
        CommandPayload::None,
    )
    .unwrap();
    assert_eq!(session.hidden_entities.len(), 5);
    assert!(!session.hidden_entities.contains(&model_ref(TEXT)));
    assert_eq!(ids(&session), vec![TEXT], "isolation keeps the selection");
    assert_eq!(revision(&app), revision_before);
    assert_eq!(undo_depth(&app), undo_before);
}
#[test]
pub(crate) fn hide_and_isolate_refuse_an_empty_selection() {
    let (mut app, mut session) = filter_app();
    let error = run(
        &mut app,
        &mut session,
        CommandId::HideObjects,
        CommandPayload::None,
    )
    .unwrap_err();
    assert!(
        matches!(error, CadError::InvalidInput(ref m) if m.contains("hideobjects.selection_required"))
    );

    let error = run(
        &mut app,
        &mut session,
        CommandId::IsolateObjects,
        CommandPayload::None,
    )
    .unwrap_err();
    assert!(matches!(
        error,
        CadError::InvalidInput(ref m) if m.contains("isolateobjects.selection_required")
    ));
}
