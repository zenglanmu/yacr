
#[test]
pub(crate) fn named_purge_removes_only_the_named_unused_material_with_undo() {
    let (mut app, mut session) = purge_more_fixture();
    let depth_before = undo_depth(&app);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::Purge,
        CommandPayload::PurgeNamed(
            PurgeTarget::Material,
            vec![
                "Blue".into(),
                "Blue".into(),
                "Red".into(),
                "Glass".into(),
                "MISSING".into(),
            ],
        ),
    )
    .expect("PURGE MATERIAL <name>... is implemented");
    let outcome_codes = codes(&outcome);
    assert!(
        outcome_codes.contains(&"purge.material_removed"),
        "{outcome_codes:?}"
    );
    let refused: Vec<&str> = outcome
        .diagnostics
        .iter()
        .filter(|diagnostic| diagnostic.code == "purge.material_refused")
        .map(|diagnostic| diagnostic.message.as_str())
        .collect();
    assert_eq!(refused.len(), 3, "Red, Glass and MISSING: {refused:?}");
    assert!(refused
        .iter()
        .any(|message| message.contains("material.in_use")));
    assert!(refused
        .iter()
        .any(|message| message.contains("material.unknown")));
    let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
    let names: Vec<&str> = drawing
        .materials()
        .materials()
        .iter()
        .map(|row| row.name.as_str())
        .collect();
    assert_eq!(
        names,
        vec!["Red", "Glass"],
        "Blue is removed once; painted rows stay"
    );
    assert!(
        drawing.dim_style(cad_domain::DimStyleId(2)).is_some(),
        "PURGE MATERIAL must not touch styles"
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
    let names: Vec<&str> = drawing
        .materials()
        .materials()
        .iter()
        .map(|row| row.name.as_str())
        .collect();
    assert_eq!(names, vec!["Red", "Blue", "Glass"], "undo restores Blue");
}

#[test]
pub(crate) fn bare_purge_cleans_all_new_categories_and_material_has_its_own_undo_step() {
    let (mut app, mut session) = purge_more_fixture();
    let depth_before = undo_depth(&app);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::Purge,
        CommandPayload::None,
    )
    .expect("bare PURGE purges every real category");
    let outcome_codes = codes(&outcome);
    assert!(
        outcome_codes.contains(&"purge.dimstyle_removed"),
        "{outcome_codes:?}"
    );
    assert!(
        outcome_codes.contains(&"purge.mleaderstyle_removed"),
        "{outcome_codes:?}"
    );
    assert!(
        outcome_codes.contains(&"purge.material_removed"),
        "{outcome_codes:?}"
    );
    assert!(
        outcome_codes.contains(&"purge.group_removed"),
        "{outcome_codes:?}"
    );
    assert!(
        outcome_codes.contains(&"purge.summary"),
        "{outcome_codes:?}"
    );
    assert_eq!(
        undo_depth(&app),
        depth_before + 3,
        "one batch for the record tables, one material step and one group step"
    );
    let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
    assert!(drawing.dim_style(cad_domain::DimStyleId(2)).is_none());
    assert!(drawing
        .mleader_style(cad_domain::MLeaderStyleId(2))
        .is_none());
    assert_eq!(
        drawing.materials().len(),
        2,
        "Blue is removed; Red and Glass stay"
    );
    assert!(
        drawing.group_by_name("EMPTY_GRP").is_none(),
        "the empty group is removed"
    );
    assert!(
        drawing.group_by_name("USED_GRP").is_some(),
        "the member-holding group stays"
    );

    // The group step was recorded last, so the first undo restores EMPTY_GRP;
    // the material step comes back second and the record-table rows third.
    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .unwrap();
    let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
    assert!(drawing.dim_style(cad_domain::DimStyleId(2)).is_none());
    assert!(drawing
        .mleader_style(cad_domain::MLeaderStyleId(2))
        .is_none());
    assert_eq!(
        drawing.materials().len(),
        2,
        "the material step is still applied"
    );
    assert!(
        drawing.group_by_name("EMPTY_GRP").is_some(),
        "first undo restores the empty group"
    );
    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .unwrap();
    let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
    assert!(drawing.dim_style(cad_domain::DimStyleId(2)).is_none());
    assert!(drawing
        .mleader_style(cad_domain::MLeaderStyleId(2))
        .is_none());
    assert_eq!(drawing.materials().len(), 3, "second undo restores Blue");
    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .unwrap();
    let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
    assert!(drawing.dim_style(cad_domain::DimStyleId(2)).is_some());
    assert!(drawing
        .mleader_style(cad_domain::MLeaderStyleId(2))
        .is_some());
    assert_eq!(
        drawing.materials().len(),
        3,
        "third undo restores the table rows"
    );
}

#[test]
pub(crate) fn named_purge_removes_only_the_named_empty_group_with_undo() {
    let (mut app, mut session) = purge_more_fixture();
    let depth_before = undo_depth(&app);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::Purge,
        CommandPayload::PurgeNamed(
            PurgeTarget::Group,
            vec![
                "EMPTY_GRP".into(),
                "EMPTY_GRP".into(),
                "USED_GRP".into(),
                "MISSING".into(),
            ],
        ),
    )
    .expect("PURGE GROUP <name>... is implemented");
    let outcome_codes = codes(&outcome);
    assert!(
        outcome_codes.contains(&"purge.group_removed"),
        "{outcome_codes:?}"
    );
    let refused: Vec<&str> = outcome
        .diagnostics
        .iter()
        .filter(|diagnostic| diagnostic.code == "purge.group_refused")
        .map(|diagnostic| diagnostic.message.as_str())
        .collect();
    assert_eq!(refused.len(), 2, "USED_GRP and MISSING: {refused:?}");
    assert!(refused
        .iter()
        .any(|message| message.contains("group.in_use")));
    assert!(refused
        .iter()
        .any(|message| message.contains("group.unknown")));
    let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
    assert!(
        drawing.group_by_name("EMPTY_GRP").is_none(),
        "the empty group is removed once"
    );
    let used = drawing
        .group_by_name("USED_GRP")
        .expect("the member-holding group stays");
    assert_eq!(used.members, vec![EntityId(1)]);
    assert!(
        drawing.dim_style(cad_domain::DimStyleId(2)).is_some(),
        "PURGE GROUP must not touch styles"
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
    assert!(
        drawing.group_by_name("EMPTY_GRP").is_some(),
        "undo restores the empty group"
    );
    assert!(drawing.group_by_name("USED_GRP").is_some());
}

#[test]
pub(crate) fn purge_style_refuses_the_current_text_style_name() {
    let (mut app, mut session) = purge_more_fixture();
    session
        .drafting_extras
        .set_current_text_style("NOTES".into());
    let depth_before = undo_depth(&app);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::Purge,
        CommandPayload::PurgeNamed(PurgeTarget::Style, vec!["NOTES".into(), "LABEL".into()]),
    )
    .expect("PURGE STYLE <name>... is implemented");
    let outcome_codes = codes(&outcome);
    assert!(
        outcome_codes.contains(&"purge.style_removed"),
        "{outcome_codes:?}"
    );
    let refused: Vec<&str> = outcome
        .diagnostics
        .iter()
        .filter(|diagnostic| diagnostic.code == "purge.style_refused")
        .map(|diagnostic| diagnostic.message.as_str())
        .collect();
    assert_eq!(
        refused.len(),
        1,
        "only the current style is refused here: {refused:?}"
    );
    assert!(
        refused[0].contains("style.current_undeletable"),
        "{}",
        refused[0]
    );
    let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
    assert!(
        drawing.style(StyleId(2)).is_some(),
        "the current NOTES style stays"
    );
    assert!(
        drawing.style(StyleId(3)).is_none(),
        "the unused LABEL style is removed"
    );
    assert_eq!(undo_depth(&app), depth_before + 1);

    // Whole-category PURGE STYLE refuses both the protected Standard default
    // and the session's current non-default style, and records no second
    // history step once no other candidate can be removed.
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::Purge,
        CommandPayload::Purge(PurgeTarget::Style),
    )
    .expect("PURGE STYLE is implemented");
    let refused: Vec<&str> = outcome
        .diagnostics
        .iter()
        .filter(|diagnostic| diagnostic.code == "purge.style_refused")
        .map(|diagnostic| diagnostic.message.as_str())
        .collect();
    assert!(
        refused.iter().any(|message| {
            message.contains("'Standard'") && message.contains("style.standard_undeletable")
        }),
        "Standard keeps its default protection: {refused:?}"
    );
    let current = refused
        .iter()
        .find(|message| message.contains("'NOTES'"))
        .unwrap_or_else(|| panic!("NOTES should be refused by name: {refused:?}"));
    assert!(
        current.contains("style.current_undeletable"),
        "the current non-default style is refused for being current: {current}"
    );
    assert_eq!(undo_depth(&app), depth_before + 1);
    let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
    assert!(drawing.style(StyleId(2)).is_some());

    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .unwrap();
    let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
    assert!(drawing.style(StyleId(3)).is_some(), "undo restores LABEL");
    assert!(drawing.style(StyleId(2)).is_some());
}
