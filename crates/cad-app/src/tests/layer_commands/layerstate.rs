//! `LAYERSTATE` (AutoCAD 2026): bounded named layer states.
//!
//! A snapshot records per-layer attributes, the active layer id and the session
//! visibility overrides. `SAVE`/`LIST`/`DELETE` change only the named-state
//! store (which the `.ymodel` header persists, so they dirty the document
//! header-only without writing a drawing row); `RESTORE` writes
//! the layer table and records **one** undo step with every changed row (undo
//! restores the attributes; the restored active layer/overrides are session state
//! and are not undone). Refusals: an unknown name and a bare selector. A saved
//! row whose layer no longer exists is skipped and reported; a missing saved
//! active layer leaves the current layer unchanged.

use super::*;
use cad_db::DrawingDatabaseBuilder;

fn layers() -> Vec<(LayerId, &'static str, LayerAttributes)> {
    vec![
        (LayerId(0), "0", LayerAttributes::default()),
        (LayerId(3), "WALLS", LayerAttributes::default()),
        (LayerId(5), "DOORS", LayerAttributes::default()),
    ]
}

fn save(
    app: &mut Application,
    session: &mut SessionState,
    name: &str,
) -> CadResult<CommandOutcome> {
    execute(
        app,
        session,
        CommandId::LayerState,
        CommandPayload::LayerState(LayerStateCommand::Save(name.into())),
    )
}

fn restore(
    app: &mut Application,
    session: &mut SessionState,
    name: &str,
) -> CadResult<CommandOutcome> {
    execute(
        app,
        session,
        CommandId::LayerState,
        CommandPayload::LayerState(LayerStateCommand::Restore(name.into())),
    )
}

fn rename(
    app: &mut Application,
    session: &mut SessionState,
    old: &str,
    new: &str,
) -> CadResult<CommandOutcome> {
    execute(
        app,
        session,
        CommandId::LayerState,
        CommandPayload::LayerState(LayerStateCommand::Rename {
            old: old.into(),
            new: new.into(),
        }),
    )
}

fn save_with_metadata(
    app: &mut Application,
    session: &mut SessionState,
    name: &str,
    description: Option<&str>,
    restore_mask: Option<i32>,
) -> CadResult<CommandOutcome> {
    execute(
        app,
        session,
        CommandId::LayerState,
        CommandPayload::LayerState(LayerStateCommand::SaveWithMetadata {
            name: name.into(),
            description: description.map(str::to_string),
            restore_mask,
        }),
    )
}

fn update_state(
    app: &mut Application,
    session: &mut SessionState,
    name: &str,
    description: Option<&str>,
    restore_mask: Option<i32>,
) -> CadResult<CommandOutcome> {
    execute(
        app,
        session,
        CommandId::LayerState,
        CommandPayload::LayerState(LayerStateCommand::Update {
            name: name.into(),
            description: description.map(str::to_string),
            restore_mask,
        }),
    )
}

#[test]
fn layerstate_save_and_restore_round_trip_attributes_active_layer_and_overrides() {
    let (mut app, mut session) = app_with(layers(), vec![line(1, LayerId(3), 0.0)]);
    session.active_layer = LayerId(3);
    session.layer_overrides.set(LayerId(5), false);

    let outcome = save(&mut app, &mut session, "Plan A").expect("SAVE");
    assert_eq!(diagnostic_codes(&outcome), vec!["layerstate.saved"]);
    assert_eq!(session.layer_states.len(), 1);
    assert!(
        session.layer_states.resolve("plan a").is_some(),
        "case-insensitive"
    );

    // Change the drawing and the session after the snapshot.
    session.active_layer = LayerId(0);
    session.layer_overrides.clear();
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
    .expect("write a property after the save");
    assert!(layer_attributes(&app, LayerId(3)).locked);

    let before = state(&app);
    let outcome = restore(&mut app, &mut session, "Plan A").expect("RESTORE");
    assert_eq!(diagnostic_codes(&outcome), vec!["layerstate.restored"]);
    assert!(
        !layer_attributes(&app, LayerId(3)).locked,
        "the saved attribute set is restored"
    );
    assert_eq!(session.active_layer, LayerId(3));
    assert_eq!(session.layer_overrides.get(LayerId(5)), Some(false));
    assert_eq!(
        undo_depth(&app),
        before.1 + 1,
        "RESTORE records one undo step for every changed row"
    );

    // Undo restores the saved attributes; the restored active layer/override
    // choice is session state and stays as RESTORE left it.
    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("undo the RESTORE");
    assert!(
        layer_attributes(&app, LayerId(3)).locked,
        "undo restores the pre-restore locked attribute"
    );
    assert_eq!(
        session.active_layer,
        LayerId(3),
        "the session active layer is not part of the layer-table undo step"
    );
    execute(
        &mut app,
        &mut session,
        CommandId::Redo,
        CommandPayload::None,
    )
    .expect("redo the RESTORE");
    assert!(!layer_attributes(&app, LayerId(3)).locked);
}

#[test]
fn layerstate_refuses_an_unknown_name_and_a_bare_selector() {
    let (mut app, mut session) = app_with(layers(), Vec::new());
    let before = state(&app);
    let error = execute(
        &mut app,
        &mut session,
        CommandId::LayerState,
        CommandPayload::None,
    )
    .expect_err("bare LAYERSTATE is refused");
    assert!(refusal(error).starts_with("layerstate.needs_option:"));
    assert_untouched(&app, before);

    let error = restore(&mut app, &mut session, "missing").expect_err("unknown name");
    assert!(refusal(error).starts_with("layerstate.unknown_name:"));
    assert_untouched(&app, before);

    let error = execute(
        &mut app,
        &mut session,
        CommandId::LayerState,
        CommandPayload::LayerState(LayerStateCommand::Delete("missing".into())),
    )
    .expect_err("unknown delete");
    assert!(refusal(error).starts_with("layerstate.unknown_name:"));
    assert_untouched(&app, before);
}

#[test]
fn layerstate_restore_skips_snapshot_rows_whose_layers_are_gone() {
    let (mut app, mut session) = app_with(layers(), vec![line(1, LayerId(3), 0.0)]);
    save(&mut app, &mut session, "S1").expect("SAVE");

    // Replace the drawing with one that lost layers 3 and 5.
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    app.workspace
        .documents
        .get_mut(&DocumentId(1))
        .unwrap()
        .drawing = Arc::new(builder.finish().unwrap());

    let before = state(&app);
    let outcome = restore(&mut app, &mut session, "S1").expect("missing rows are skipped");
    assert_eq!(diagnostic_codes(&outcome), vec!["layerstate.restored"]);
    let message = &outcome.diagnostics[0].message;
    assert!(
        message.contains("2 missing saved layer row(s) skipped"),
        "{message}"
    );
    assert!(message.contains("layer ids [3, 5]"), "{message}");
    assert_eq!(
        state(&app),
        before,
        "no existing row changed, so no revision or undo step is recorded"
    );
    assert_eq!(
        session.active_layer,
        LayerId(0),
        "the saved active layer 0 still exists and is restored"
    );
}

#[test]
fn layerstate_restore_writes_every_changed_row_as_one_undo_step() {
    let (mut app, mut session) = app_with(layers(), vec![line(1, LayerId(3), 0.0)]);
    save(&mut app, &mut session, "Plan A").expect("SAVE");

    for (layer, key, value) in [("WALLS", "locked", "true"), ("DOORS", "color", "aci:4")] {
        execute(
            &mut app,
            &mut session,
            CommandId::SetLayerProperty,
            CommandPayload::SetLayerProperty {
                layer: layer.into(),
                key: key.into(),
                value: value.into(),
            },
        )
        .expect("write an attribute after the save");
    }
    let before = state(&app);
    restore(&mut app, &mut session, "Plan A").expect("RESTORE");
    assert!(!layer_attributes(&app, LayerId(3)).locked);
    assert_eq!(
        layer_attributes(&app, LayerId(5)).color,
        LayerAttributes::default().color
    );
    assert_eq!(
        undo_depth(&app),
        before.1 + 1,
        "two changed rows are still one undo step"
    );

    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("one undo");
    assert!(layer_attributes(&app, LayerId(3)).locked);
    assert_ne!(
        layer_attributes(&app, LayerId(5)).color,
        LayerAttributes::default().color
    );

    execute(
        &mut app,
        &mut session,
        CommandId::Redo,
        CommandPayload::None,
    )
    .expect("one redo");
    assert!(!layer_attributes(&app, LayerId(3)).locked);
    assert_eq!(
        layer_attributes(&app, LayerId(5)).color,
        LayerAttributes::default().color
    );
}

#[test]
fn layerstate_list_delete_and_the_bounded_cap() {
    let (mut app, mut session) = app_with(layers(), Vec::new());
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::LayerState,
        CommandPayload::LayerState(LayerStateCommand::List),
    )
    .expect("LIST");
    assert_eq!(diagnostic_codes(&outcome), vec!["layerstate.list_empty"]);

    save(&mut app, &mut session, "A").unwrap();
    save(&mut app, &mut session, "B").unwrap();
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::LayerState,
        CommandPayload::LayerState(LayerStateCommand::List),
    )
    .expect("LIST");
    assert_eq!(diagnostic_codes(&outcome), vec!["layerstate.list"]);
    assert!(outcome.diagnostics[0].message.contains("A, B"));

    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::LayerState,
        CommandPayload::LayerState(LayerStateCommand::Delete("A".into())),
    )
    .expect("DELETE");
    assert_eq!(diagnostic_codes(&outcome), vec!["layerstate.deleted"]);
    assert!(session.layer_states.resolve("A").is_none());
    assert!(session.layer_states.resolve("B").is_some());

    // The store drops the oldest state at the documented cap.
    let mut states = LayerStates::new();
    assert_eq!(states.cap(), LAYER_STATE_CAP);
    for index in 0..(LAYER_STATE_CAP + 1) {
        states.save(
            &format!("STATE{index}"),
            std::collections::BTreeMap::new(),
            LayerId(0),
            crate::layers::LayerOverrideSet::new(),
        );
    }
    assert_eq!(states.len(), LAYER_STATE_CAP);
    assert!(
        states.resolve("STATE0").is_none(),
        "the oldest state is dropped"
    );
    assert!(states.resolve(&format!("STATE{LAYER_STATE_CAP}")).is_some());
}

// ---------------------------------------------------------------------------
// `LAYERSTATESAVE`: the dialog spelling's typed form (2026-11-24)
// ---------------------------------------------------------------------------

fn layerstatesave(
    app: &mut Application,
    session: &mut SessionState,
    payload: CommandPayload,
) -> CadResult<CommandOutcome> {
    execute(
        app,
        session,
        CommandId::Extended(crate::ExtendedCommandId::LayerStateSave),
        payload,
    )
}

#[test]
fn layerstatesave_saves_and_lists_through_the_one_layerstate_store() {
    let (mut app, mut session) = app_with(layers(), vec![line(1, LayerId(3), 0.0)]);
    session.active_layer = LayerId(3);
    session.layer_overrides.set(LayerId(5), false);
    let before = state(&app);

    let outcome = layerstatesave(
        &mut app,
        &mut session,
        CommandPayload::LayerState(LayerStateCommand::Save("Plan A".into())),
    )
    .expect("LAYERSTATESAVE <name> saves");
    // Exactly `LAYERSTATE SAVE`'s report and store: one implementation.
    assert_eq!(diagnostic_codes(&outcome), vec!["layerstate.saved"]);
    assert!(outcome.changes.is_none(), "session state only");
    let saved = session
        .layer_states
        .resolve("plan a")
        .expect("the name is stored case-insensitively");
    assert_eq!(saved.active_layer, LayerId(3));
    assert_eq!(saved.attributes.len(), 3);
    assert_eq!(state(&app), before, "no drawing write, no revision bump");
    assert_eq!(undo_depth(&app), 0);

    let outcome = layerstatesave(
        &mut app,
        &mut session,
        CommandPayload::LayerState(LayerStateCommand::List),
    )
    .expect("LAYERSTATESAVE ? lists");
    assert_eq!(diagnostic_codes(&outcome), vec!["layerstate.list"]);
    assert!(outcome.diagnostics[0].message.contains("Plan A"));
    assert_eq!(state(&app), before);

    // A duplicate name replaces the same snapshot (the store's rule), it is not
    // a refusal and it does not grow the store.
    let outcome = layerstatesave(
        &mut app,
        &mut session,
        CommandPayload::LayerState(LayerStateCommand::Save("plan a".into())),
    )
    .expect("a duplicate name replaces");
    assert_eq!(diagnostic_codes(&outcome), vec!["layerstate.saved"]);
    assert!(outcome.diagnostics[0].message.contains("replaced"));
    assert_eq!(session.layer_states.len(), 1);
    assert_eq!(state(&app), before);
    assert_eq!(undo_depth(&app), 0);
}

#[test]
fn layerstatesave_refuses_restore_delete_and_empty_payloads_without_writing() {
    let (mut app, mut session) = app_with(layers(), vec![line(1, LayerId(3), 0.0)]);
    layerstatesave(
        &mut app,
        &mut session,
        CommandPayload::LayerState(LayerStateCommand::Save("Keep".into())),
    )
    .expect("seed one state");
    let before = state(&app);
    let undo = undo_depth(&app);

    for (payload, expected) in [
        (
            LayerStateCommand::Restore("Keep".into()),
            "layerstatesave.option:",
        ),
        (
            LayerStateCommand::Delete("Keep".into()),
            "layerstatesave.option:",
        ),
    ] {
        let error = layerstatesave(&mut app, &mut session, CommandPayload::LayerState(payload))
            .expect_err("RESTORE/DELETE are LAYERSTATE's own options");
        assert!(refusal(error).starts_with(expected));
        assert_eq!(state(&app), before, "nothing was written");
        assert_eq!(undo_depth(&app), undo, "no undo step");
        assert_eq!(session.layer_states.len(), 1, "the store is untouched");
    }

    // The bare selector keeps the named missing-dialog report and writes nothing.
    let outcome = layerstatesave(&mut app, &mut session, CommandPayload::None)
        .expect("the bare form is the named report");
    assert!(outcome
        .diagnostics
        .iter()
        .any(|row| row.code == "layerstatesave.needs_name"));
    assert_eq!(state(&app), before);
    assert_eq!(undo_depth(&app), undo);
    assert_eq!(session.layer_states.len(), 1);
}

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
