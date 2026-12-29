
#[test]
fn a_layer_state_change_marks_the_header_dirty_and_round_trips_through_the_snapshot() {
    let mut controller = blank();
    let snapshot_before = controller.snapshot_document().expect("snapshot");
    assert!(
        !snapshot_before
            .header
            .variables
            .as_object()
            .expect("variables object")
            .contains_key("layer_states"),
        "a blank document writes no layer_states block"
    );
    assert!(!controller.is_dirty());

    // The real command funnel: `LAYERSTATE SAVE` writes only the named-state
    // store, so the dirty mark can only come from the header-only path.
    let db_revision = controller.drawing().expect("drawing").revision();
    let document_revision = controller
        .application
        .workspace
        .documents
        .get(&controller.document_id)
        .expect("document")
        .revision();
    save_layer_state(&mut controller, "Plan A");
    assert_eq!(controller.session.layer_states.len(), 1);
    assert!(
        controller.is_dirty(),
        "a saved layer state dirties the drawing"
    );
    assert_eq!(
        controller.drawing().expect("drawing").revision(),
        db_revision,
        "LAYERSTATE SAVE writes no drawing row: the database revision is untouched"
    );
    assert_eq!(
        controller
            .application
            .workspace
            .documents
            .get(&controller.document_id)
            .expect("document")
            .revision(),
        cad_domain::Revision(document_revision.0 + 1),
        "the header-only revision offset records the state exactly once"
    );
    assert!(controller.dirty_scope().header);
    assert!(
        controller.dirty_scope().shards.is_empty()
            && controller.dirty_scope().prev_shards.is_empty()
            && controller.dirty_scope().tables.is_empty(),
        "no shard or table row moved: {:?}",
        controller.dirty_scope()
    );

    let snapshot = controller.snapshot_document().expect("snapshot");
    let rows = snapshot.header.variables["layer_states"]
        .as_array()
        .expect("layer_states written");
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0]["name"], serde_json::Value::from("Plan A"));
    assert_eq!(
        rows[0]["layers"].as_array().expect("captured layers").len(),
        1,
        "the blank drawing has exactly the default layer"
    );

    // A durable save adopts the written block as the baseline and cleans.
    controller.mark_saved(snapshot.revision, None, Vec::new());
    assert!(!controller.is_dirty());
    assert!(controller.dirty_scope().is_empty());

    // A fresh document installs the same archive and restores the store.
    let mut reopened = blank();
    let mut persistence = crate::PersistenceState::untitled();
    persistence.saved_revision = snapshot.revision;
    reopened
        .install_snapshot(&snapshot, persistence, Some("plan.ymodel".into()))
        .expect("install snapshot");
    assert_eq!(reopened.session.layer_states.len(), 1);
    let restored = reopened
        .session
        .layer_states
        .resolve("plan a")
        .expect("the name is stored case-insensitively");
    assert_eq!(restored.attributes.len(), 1);
    assert_eq!(restored.active_layer, controller.session.active_layer);
    assert!(
        !reopened.is_dirty(),
        "an opened archive starts clean and matches its own baseline"
    );
    // Saving the reopened document unchanged writes the same block back.
    let resaved = reopened.snapshot_document().expect("snapshot");
    assert_eq!(
        resaved.header.variables["layer_states"],
        snapshot.header.variables["layer_states"]
    );
}

#[test]
fn deleting_a_layer_state_dirties_the_header_without_a_drawing_write() {
    let mut controller = blank();
    save_layer_state(&mut controller, "Plan A");
    controller.mark_saved(
        controller.snapshot_document().expect("snapshot").revision,
        None,
        Vec::new(),
    );
    assert!(!controller.is_dirty());
    let db_revision = controller.drawing().expect("drawing").revision();

    controller
        .execute(command(
            &controller,
            CommandId::LayerState,
            CommandPayload::LayerState(crate::LayerStateCommand::Delete("Plan A".into())),
        ))
        .expect("LAYERSTATE DELETE");
    assert!(controller.session.layer_states.is_empty());
    assert!(
        controller.is_dirty(),
        "deleting a state dirties the drawing"
    );
    assert_eq!(
        controller.drawing().expect("drawing").revision(),
        db_revision
    );
    let snapshot = controller.snapshot_document().expect("snapshot");
    assert!(
        !snapshot
            .header
            .variables
            .as_object()
            .expect("variables object")
            .contains_key("layer_states"),
        "an empty store writes no block"
    );
}

#[test]
fn layer_state_metadata_and_rename_round_trip_through_the_header() {
    let mut controller = blank();
    let db_revision = controller.drawing().expect("drawing").revision();
    controller
        .execute(command(
            &controller,
            CommandId::LayerState,
            CommandPayload::LayerState(crate::LayerStateCommand::SaveWithMetadata {
                name: "Plan A".into(),
                description: Some("note one".into()),
                restore_mask: Some(5),
            }),
        ))
        .expect("LAYERSTATE SAVE with metadata");
    assert_eq!(
        controller.drawing().expect("drawing").revision(),
        db_revision,
        "the metadata write is a header-only change"
    );
    let snapshot = controller.snapshot_document().expect("snapshot");
    let row = &snapshot.header.variables["layer_states"][0];
    assert_eq!(row["name"], serde_json::Value::from("Plan A"));
    assert_eq!(row["description"], serde_json::Value::from("note one"));
    assert_eq!(row["restore_mask"], serde_json::Value::from(5));
    assert!(
        row.get("space_raw").is_none(),
        "the default raw space value is not written"
    );

    controller
        .execute(command(
            &controller,
            CommandId::LayerState,
            CommandPayload::LayerState(crate::LayerStateCommand::Rename {
                old: "Plan A".into(),
                new: "Plan B".into(),
            }),
        ))
        .expect("LAYERSTATE RENAME");
    let snapshot = controller.snapshot_document().expect("snapshot");
    let row = &snapshot.header.variables["layer_states"][0];
    assert_eq!(row["name"], serde_json::Value::from("Plan B"));
    assert_eq!(row["description"], serde_json::Value::from("note one"));
    assert_eq!(row["restore_mask"], serde_json::Value::from(5));

    let mut reopened = blank();
    let mut persistence = crate::PersistenceState::untitled();
    persistence.saved_revision = snapshot.revision;
    reopened
        .install_snapshot(&snapshot, persistence, Some("plan.ymodel".into()))
        .expect("install snapshot");
    let restored = reopened
        .session
        .layer_states
        .resolve("plan b")
        .expect("the renamed state is restored");
    assert_eq!(restored.name, "Plan B");
    assert_eq!(restored.description, "note one");
    assert_eq!(restored.restore_mask, 5);
    assert_eq!(restored.space_raw, 0);
}

#[test]
fn a_new_blank_document_clears_the_layer_states() {
    let mut controller = blank();
    save_layer_state(&mut controller, "Plan A");
    controller.sync_file_settings_dirty();
    assert!(controller.is_dirty());

    controller.new_blank_document().expect("new blank");
    assert!(controller.session.layer_states.is_empty());
    let variables = controller
        .snapshot_document()
        .expect("snapshot")
        .header
        .variables
        .as_object()
        .expect("variables object")
        .clone();
    assert!(!variables.contains_key("layer_states"));
    assert!(!controller.is_dirty());
}
