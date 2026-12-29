
#[test]
fn layerstate_rename_keeps_the_position_layers_and_metadata_and_writes_no_table_row() {
    let (mut app, mut session) = app_with(layers(), vec![line(1, LayerId(3), 0.0)]);
    session.active_layer = LayerId(3);
    session.layer_overrides.set(LayerId(5), false);
    save_with_metadata(&mut app, &mut session, "Plan A", Some("notes"), Some(5))
        .expect("SAVE metadata");
    save(&mut app, &mut session, "Plan B").expect("SAVE B");
    let before_app = state(&app);
    let before_len = session.layer_states.len();
    let saved = session
        .layer_states
        .resolve("Plan A")
        .cloned()
        .expect("Plan A");

    let outcome = rename(&mut app, &mut session, "Plan A", "Plan C").expect("RENAME");
    assert_eq!(diagnostic_codes(&outcome), vec!["layerstate.renamed"]);
    assert!(outcome.changes.is_none(), "session store only");
    assert!(outcome.diagnostics[0]
        .message
        .contains("save order preserved"));
    assert!(outcome.diagnostics[0]
        .message
        .contains("undo history were not modified"));
    assert_eq!(
        state(&app),
        before_app,
        "no layer-table write, no undo step"
    );
    assert_eq!(
        session.layer_states.len(),
        before_len,
        "rename does not copy"
    );
    assert!(session.layer_states.resolve("Plan A").is_none());
    let renamed = session.layer_states.resolve("Plan C").expect("new name");
    assert_eq!(renamed.attributes, saved.attributes);
    assert_eq!(renamed.active_layer, saved.active_layer);
    assert_eq!(renamed.overrides, saved.overrides);
    assert_eq!(renamed.description, "notes");
    assert_eq!(renamed.restore_mask, 5);
    assert_eq!(renamed.space_raw, saved.space_raw);
    assert_eq!(
        session
            .layer_states
            .snapshots()
            .map(|snapshot| snapshot.name.as_str())
            .collect::<Vec<_>>(),
        vec!["Plan C", "Plan B"],
        "rename happens in place, not as a re-append"
    );

    // A case-only change is a real rename; the exact same spelling is an
    // unchanged diagnostic, never an error.
    let outcome = rename(&mut app, &mut session, "Plan C", "PLAN C").expect("case rename");
    assert_eq!(diagnostic_codes(&outcome), vec!["layerstate.renamed"]);
    assert!(
        session
            .layer_states
            .snapshots()
            .all(|snapshot| snapshot.name != "Plan C"),
        "the old spelling is no longer a stored name"
    );
    assert!(
        session
            .layer_states
            .snapshots()
            .any(|snapshot| snapshot.name == "PLAN C"),
        "the stored name has the new spelling"
    );
    assert!(session.layer_states.resolve("PLAN C").is_some());
    let outcome = rename(&mut app, &mut session, "PLAN C", "PLAN C").expect("unchanged");
    assert_eq!(
        diagnostic_codes(&outcome),
        vec!["layerstate.rename_unchanged"]
    );
    assert_eq!(state(&app), before_app);
}

#[test]
fn layerstate_rename_refuses_unknown_empty_control_and_conflicting_names() {
    let (mut app, mut session) = app_with(layers(), vec![line(1, LayerId(3), 0.0)]);
    save(&mut app, &mut session, "Plan A").expect("SAVE A");
    save(&mut app, &mut session, "Plan B").expect("SAVE B");
    let before = state(&app);
    let before_names: Vec<String> = session
        .layer_states
        .snapshots()
        .map(|snapshot| snapshot.name.clone())
        .collect();

    for (old, new, expected) in [
        ("missing", "Anything", "layerstate.unknown_name:"),
        ("Plan A", "   ", "layerstate.name_empty:"),
        ("Plan A", "Bad\nName", "layerstate.name_control:"),
        ("Plan A", "Bad\tName", "layerstate.name_control:"),
        ("Plan A", "plan b", "layerstate.name_conflict:"),
    ] {
        let error = rename(&mut app, &mut session, old, new).expect_err(expected);
        assert!(refusal(error).starts_with(expected), "{expected}");
        assert_untouched(&app, before);
        assert_eq!(
            session
                .layer_states
                .snapshots()
                .map(|snapshot| snapshot.name.clone())
                .collect::<Vec<_>>(),
            before_names,
            "a refusal leaves the store untouched"
        );
    }
}

#[test]
fn layerstate_save_with_metadata_and_update_write_description_and_mask_only_when_non_default() {
    let (mut app, mut session) = app_with(layers(), vec![line(1, LayerId(3), 0.0)]);
    session.active_layer = LayerId(3);
    let before = state(&app);

    let outcome = save_with_metadata(
        &mut app,
        &mut session,
        "Detailed",
        Some("  note one  "),
        Some(5),
    )
    .expect("SAVE with metadata");
    assert_eq!(diagnostic_codes(&outcome), vec!["layerstate.saved"]);
    assert_eq!(
        state(&app),
        before,
        "the store is session/header state only"
    );
    let saved = session
        .layer_states
        .resolve("Detailed")
        .cloned()
        .expect("state");
    assert_eq!(
        saved.description, "note one",
        "trimmed like the .las description"
    );
    assert_eq!(saved.restore_mask, 5);
    assert_eq!(saved.space_raw, 0);
    assert_eq!(saved.attributes.len(), 3);

    // Update keeps the stored metadata when the option supplies none and
    // re-captures the current layer table; it re-appends as the newest row.
    save(&mut app, &mut session, "Other").expect("SAVE Other");
    execute(
        &mut app,
        &mut session,
        CommandId::SetLayerProperty,
        CommandPayload::SetLayerProperty {
            layer: "WALLS".into(),
            key: "locked".into(),
            value: "true".into(),
        },
    )
    .expect("change a layer property");
    let outcome = update_state(&mut app, &mut session, "detailed", None, None).expect("UPDATE");
    assert_eq!(diagnostic_codes(&outcome), vec!["layerstate.updated"]);
    let updated = session
        .layer_states
        .resolve("Detailed")
        .cloned()
        .expect("state");
    assert_eq!(updated.name, "Detailed", "the stored spelling is kept");
    assert!(updated.attributes.values().any(|row| row.locked));
    assert_eq!(updated.description, "note one");
    assert_eq!(updated.restore_mask, 5);
    assert_eq!(
        session
            .layer_states
            .snapshots()
            .map(|snapshot| snapshot.name.as_str())
            .collect::<Vec<_>>(),
        vec!["Other", "Detailed"],
        "Update re-appends the existing state as the newest snapshot"
    );

    let outcome = update_state(
        &mut app,
        &mut session,
        "Detailed",
        Some("second note"),
        Some(0b101010),
    )
    .expect("UPDATE metadata");
    assert_eq!(diagnostic_codes(&outcome), vec!["layerstate.updated"]);
    let updated = session.layer_states.resolve("Detailed").expect("state");
    assert_eq!(updated.description, "second note");
    assert_eq!(updated.restore_mask, 0b101010);

    // Empty description is the documented default and is stored as empty.
    save_with_metadata(&mut app, &mut session, "Default", Some("   "), None)
        .expect("SAVE defaults");
    let default_state = session.layer_states.resolve("Default").expect("state");
    assert_eq!(default_state.description, "");
    assert_eq!(
        default_state.restore_mask,
        cad_db::LAYER_STATE_RESTORE_MASK_ALL
    );
    assert_eq!(default_state.space_raw, cad_db::LAYER_STATE_SPACE_MODEL);
}

#[test]
fn layerstate_metadata_commands_refuse_unknown_names_and_control_descriptions() {
    let (mut app, mut session) = app_with(layers(), vec![line(1, LayerId(3), 0.0)]);
    save(&mut app, &mut session, "Keep").expect("SAVE");
    let before = state(&app);
    let before_len = session.layer_states.len();
    let before_desc = session
        .layer_states
        .resolve("Keep")
        .expect("state")
        .description
        .clone();

    let error = update_state(&mut app, &mut session, "missing", Some("x"), Some(1))
        .expect_err("unknown UPDATE");
    assert!(refusal(error).starts_with("layerstate.unknown_name:"));
    let error =
        save_with_metadata(&mut app, &mut session, "   ", None, None).expect_err("empty name");
    assert!(refusal(error).starts_with("layerstate.name_empty:"));
    let error = save_with_metadata(&mut app, &mut session, "Bad", Some("line\nbreak"), None)
        .expect_err("control description");
    assert!(refusal(error).starts_with("layerstate.description_control:"));
    let error = update_state(&mut app, &mut session, "Keep", Some("tab\there"), None)
        .expect_err("control description");
    assert!(refusal(error).starts_with("layerstate.description_control:"));
    assert_untouched(&app, before);
    assert_eq!(session.layer_states.len(), before_len);
    assert_eq!(
        session
            .layer_states
            .resolve("Keep")
            .expect("state")
            .description,
        before_desc
    );
}
