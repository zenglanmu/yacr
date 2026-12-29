
#[test]
pub(crate) fn named_purge_style_and_linetype_refuse_in_use_defaults_and_unknowns() {
    let (mut app, mut session) = purge_table_fixture();
    let depth_before = undo_depth(&app);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::Purge,
        CommandPayload::PurgeNamed(
            PurgeTarget::Style,
            vec![
                "NOTES".into(),
                "NOTES".into(),
                "Standard".into(),
                "TITLE".into(),
                "MISSING".into(),
            ],
        ),
    )
    .expect("PURGE STYLE <name>... is implemented");
    let style_codes = codes(&outcome);
    assert!(
        style_codes.contains(&"purge.style_removed"),
        "{style_codes:?}"
    );
    let refused: Vec<&str> = outcome
        .diagnostics
        .iter()
        .filter(|diagnostic| diagnostic.code == "purge.style_refused")
        .map(|diagnostic| diagnostic.message.as_str())
        .collect();
    assert_eq!(
        refused.len(),
        3,
        "Standard, TITLE and MISSING refuse: {refused:?}"
    );
    assert!(refused
        .iter()
        .any(|message| message.contains("style.standard_undeletable")));
    assert!(refused
        .iter()
        .any(|message| message.contains("style.in_use")));
    assert!(refused
        .iter()
        .any(|message| message.contains("style.unknown")));
    let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
    assert!(drawing.style(StyleId(2)).is_none(), "NOTES is removed once");
    assert!(drawing.style(StyleId(1)).is_some(), "Standard stays");
    assert!(drawing.style(StyleId(3)).is_some(), "TITLE stays");
    assert_eq!(undo_depth(&app), depth_before + 1);
    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .unwrap();
    let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
    assert!(drawing.style(StyleId(2)).is_some());

    let depth_before = undo_depth(&app);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::Purge,
        CommandPayload::PurgeNamed(
            PurgeTarget::Linetype,
            vec![
                "DASHED".into(),
                "PHANTOM".into(),
                "Continuous".into(),
                "MISSING".into(),
            ],
        ),
    )
    .expect("PURGE LINETYPE <name>... is implemented");
    let linetype_codes = codes(&outcome);
    assert!(
        linetype_codes.contains(&"purge.linetype_removed"),
        "{linetype_codes:?}"
    );
    let refused: Vec<&str> = outcome
        .diagnostics
        .iter()
        .filter(|diagnostic| diagnostic.code == "purge.linetype_refused")
        .map(|diagnostic| diagnostic.message.as_str())
        .collect();
    assert_eq!(
        refused.len(),
        3,
        "PHANTOM, Continuous and MISSING refuse: {refused:?}"
    );
    assert!(refused
        .iter()
        .any(|message| message.contains("linetype.in_use")));
    assert!(refused
        .iter()
        .any(|message| message.contains("linetype.continuous_undeletable")));
    assert!(refused
        .iter()
        .any(|message| message.contains("linetype.unknown")));
    let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
    assert!(
        drawing.linetype(LinetypeId(2)).is_none(),
        "DASHED is removed"
    );
    assert!(
        drawing.linetype(LinetypeId(1)).is_some(),
        "Continuous stays"
    );
    assert!(drawing.linetype(LinetypeId(3)).is_some(), "PHANTOM stays");
    assert!(
        drawing.style(StyleId(2)).is_some(),
        "PURGE LINETYPE must not touch styles"
    );
    assert_eq!(undo_depth(&app), depth_before + 1);
    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .unwrap();
    let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
    assert!(drawing.linetype(LinetypeId(2)).is_some());
}

#[test]
pub(crate) fn named_purge_with_no_names_is_an_invalid_payload() {
    let (mut app, mut session) = app_with_purge_fixture();
    let error = execute(
        &mut app,
        &mut session,
        CommandId::Purge,
        CommandPayload::PurgeNamed(PurgeTarget::Layer, Vec::new()),
    )
    .expect_err("the named form needs at least one name");
    assert!(
        error.to_string().contains("at least one object name"),
        "{error:?}"
    );
    assert_eq!(layer_names(&app), vec!["0", "DOORS", "WALLS"]);
}

// ---------------------------------------------------------------------------
// RENAME / -RENAME
// ---------------------------------------------------------------------------
#[test]
pub(crate) fn rename_layer_succeeds_and_refuses_duplicate_unknown_and_illegal_names() {
    let (mut app, mut session) = app_with_purge_fixture();
    let before = revision(&app);

    execute(
        &mut app,
        &mut session,
        CommandId::Rename,
        CommandPayload::Rename(RenameCommand {
            kind: NamedObjectKind::Layer,
            old: "DOORS".into(),
            new: "ENTRY".into(),
        }),
    )
    .expect("a legal rename succeeds");
    assert!(layer_names(&app).contains(&"ENTRY".to_string()));
    assert!(revision(&app) > before);
    // RENAME LAYER reuses RenameLayer, which now records one layer-table step.
    assert_eq!(undo_depth(&app), 1, "RENAME records one undo step");

    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("undo the rename");
    assert!(layer_names(&app).contains(&"DOORS".to_string()));
    assert!(!layer_names(&app).contains(&"ENTRY".to_string()));
    execute(
        &mut app,
        &mut session,
        CommandId::Redo,
        CommandPayload::None,
    )
    .expect("redo the rename");
    assert!(layer_names(&app).contains(&"ENTRY".to_string()));
    assert_eq!(undo_depth(&app), 1, "undo and redo stay one step");

    let before_failure = revision(&app);
    for (old, new, code) in [
        ("ENTRY", "walls", "layer.duplicate_name"),
        ("NOPE", "X", "layer.unknown"),
        ("ENTRY", "A/B", "layer.name_illegal_char"),
    ] {
        let error = execute(
            &mut app,
            &mut session,
            CommandId::Rename,
            CommandPayload::Rename(RenameCommand {
                kind: NamedObjectKind::Layer,
                old: old.into(),
                new: new.into(),
            }),
        )
        .expect_err("rename refusal");
        assert!(error.to_string().contains(code), "{error}");
        assert_eq!(revision(&app), before_failure);
    }
}
