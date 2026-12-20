//! `.ymodel` persistence of the file-level drawing settings and named UCS.
//!
//! AutoCAD 2024 saves `SNAPUNIT`/`GRID`/`SNAP`/`ORTHO`/`TEXTSIZE`/
//! `WIPEOUTFRAME`/`CVPORT`/`ELEV`/`CECOLOR`/`CELTYPE`/`CELWEIGHT`/
//! `CETRANSPARENCY`/`TEXTSTYLE` and the named UCS table **in the drawing**.
//! The session owns them while a document is open; these contracts cover the
//! header-only dirty mark, the snapshot override and the open restore.

use super::*;
use crate::{Command, CommandId, CommandPayload, ExtendedCommandId, ToolParameter, ToolValue};
use cad_domain::{LayoutId, WorkPlane, WorldAxis};

fn blank() -> HostController {
    HostController::with_blank_document([800.0, 600.0]).expect("blank document")
}

fn command(controller: &HostController, id: CommandId, payload: CommandPayload) -> Command {
    Command {
        schema_version: 1,
        id,
        document: controller.document_id,
        viewport: controller.viewport_id,
        payload,
    }
}

fn set_all_file_settings(controller: &mut HostController) {
    controller.set_grid_enabled(true);
    controller.set_snap_grid_enabled(true);
    controller.set_snap_spacing(2.5).expect("valid spacing");
    controller.set_ortho_enabled(true);
    controller
        .session
        .set_tool_parameter(ToolParameter::TextHeight, ToolValue::Number(4.0))
        .expect("TEXTSIZE parameter");
    controller
        .session
        .drafting_extras
        .set_wipeout_frames(crate::WipeoutFrames::DisplayNotPlot);
    controller.session.set_viewport_marker(LayoutId(1), 1);
    controller
        .session
        .drafting_extras
        .set_elev(5.0)
        .expect("finite elevation");
    controller
        .session
        .drafting_extras
        .set_current_color(1)
        .expect("ACI 1");
    controller
        .session
        .drafting_extras
        .set_current_linetype("DASHED".into());
    controller
        .session
        .drafting_extras
        .set_current_lineweight("0.35".into());
    controller
        .session
        .drafting_extras
        .set_current_transparency("40".into());
    controller
        .session
        .drafting_extras
        .set_current_text_style("Title".into());
    let plane = WorkPlane::world_xy(3.0)
        .rotated_local(WorldAxis::Z, std::f64::consts::FRAC_PI_2)
        .expect("rotated UCS");
    controller
        .session
        .ucs
        .save("Wall", plane)
        .expect("UCS SAVE");
}

#[test]
fn a_settings_change_marks_the_header_dirty_and_advances_the_document_revision() {
    let mut controller = blank();
    let drawing_before = controller.drawing().expect("drawing");
    let db_revision = drawing_before.revision();
    let document_revision = controller
        .application
        .workspace
        .documents
        .get(&controller.document_id)
        .expect("document")
        .revision();
    let snapshot_before = controller.snapshot_document().expect("snapshot");
    assert!(
        !snapshot_before
            .header
            .variables
            .as_object()
            .expect("variables object")
            .contains_key("file_settings"),
        "a default blank document writes no file_settings block"
    );
    assert!(!controller.is_dirty());

    controller
        .execute(command(
            &controller,
            CommandId::ToggleGrid,
            CommandPayload::None,
        ))
        .expect("GRID toggles");
    assert!(controller.grid_enabled());
    assert_eq!(
        controller.drawing().expect("drawing").revision(),
        db_revision,
        "the database revision is untouched by a file-setting write"
    );
    assert_eq!(
        controller
            .application
            .workspace
            .documents
            .get(&controller.document_id)
            .expect("document")
            .revision()
            .0,
        document_revision.0 + 1,
        "the header-only revision offset records the edit"
    );
    assert!(controller.is_dirty());
    assert!(controller.dirty_scope().header);
    assert!(
        controller.dirty_scope().shards.is_empty()
            && controller.dirty_scope().prev_shards.is_empty()
            && controller.dirty_scope().tables.is_empty(),
        "no shard or table row moved: {:?}",
        controller.dirty_scope()
    );
    let snapshot = controller.snapshot_document().expect("snapshot");
    let block = snapshot.header.variables["file_settings"]
        .as_object()
        .expect("file_settings written");
    assert_eq!(block["grid"], serde_json::Value::Bool(true));
    assert!(
        snapshot.revision.0 > snapshot_before.revision.0,
        "the settings write advanced the snapshot revision"
    );
    assert!((snapshot.revision.0 as i64 - document_revision.0 as i64) == 1);

    // A durable save clears dirty and adopts the written state as baseline.
    controller.mark_saved(snapshot.revision, None, Vec::new());
    assert!(!controller.is_dirty());
    assert!(controller.dirty_scope().is_empty());
    // Re-applying the same setting is not a second revision.
    controller.set_grid_enabled(true);
    assert_eq!(
        controller.snapshot_document().expect("snapshot").revision,
        snapshot.revision
    );
}

#[test]
fn all_file_settings_and_named_ucs_round_trip_through_the_snapshot() {
    let mut source = blank();
    set_all_file_settings(&mut source);
    source.sync_file_settings_dirty();
    let snapshot = source.snapshot_document().expect("snapshot");
    let variables = snapshot
        .header
        .variables
        .as_object()
        .expect("variables object");
    let block = variables
        .get("file_settings")
        .and_then(serde_json::Value::as_object)
        .expect("file_settings block");
    assert_eq!(block["grid"], serde_json::Value::Bool(true));
    assert_eq!(block["snap"], serde_json::Value::Bool(true));
    assert_eq!(block["ortho"], serde_json::Value::Bool(true));
    assert_eq!(
        block["snap_unit"],
        cad_domain::ymodel::json::encode_f64(2.5)
    );
    assert_eq!(
        block["text_size"],
        cad_domain::ymodel::json::encode_f64(4.0)
    );
    assert_eq!(block["wipeout_frame"], serde_json::Value::from(2u8));
    assert_eq!(block["elev"], cad_domain::ymodel::json::encode_f64(5.0));
    assert_eq!(block["cecolor"], serde_json::Value::from(1i16));
    assert_eq!(block["celtype"], serde_json::Value::from("DASHED"));
    assert_eq!(block["celweight"], serde_json::Value::from("0.35"));
    assert_eq!(block["cetransparency"], serde_json::Value::from("40"));
    assert_eq!(block["textstyle"], serde_json::Value::from("Title"));
    assert_eq!(block["cvport"].as_array().expect("cvport rows").len(), 1);
    let named = variables
        .get("named_ucs")
        .and_then(serde_json::Value::as_array)
        .expect("named_ucs rows");
    assert_eq!(named.len(), 1);
    assert_eq!(named[0]["name"], serde_json::Value::from("Wall"));

    let mut persistence = crate::PersistenceState::untitled();
    persistence.saved_revision = snapshot.revision;
    let mut reopened = blank();
    reopened
        .install_snapshot(&snapshot, persistence, Some("wall.ymodel".into()))
        .expect("install snapshot");
    assert!(reopened.grid_enabled());
    assert!(reopened.snap_grid_enabled());
    assert_eq!(reopened.snap_spacing(), 2.5);
    assert!(reopened.ortho_enabled());
    assert_eq!(
        reopened.session.tool_parameter(ToolParameter::TextHeight),
        ToolValue::Number(4.0)
    );
    assert_eq!(
        reopened.session.drafting_extras.wipeout_frames(),
        crate::WipeoutFrames::DisplayNotPlot
    );
    assert_eq!(reopened.session.viewport_marker(LayoutId(1)), 1);
    assert_eq!(reopened.session.drafting_extras.elev(), 5.0);
    assert_eq!(reopened.session.drafting_extras.current_color(), 1);
    assert_eq!(
        reopened.session.drafting_extras.current_linetype(),
        "DASHED"
    );
    assert_eq!(
        reopened.session.drafting_extras.current_lineweight(),
        "0.35"
    );
    assert_eq!(
        reopened.session.drafting_extras.current_transparency(),
        "40"
    );
    assert_eq!(
        reopened.session.drafting_extras.current_text_style(),
        "Title"
    );
    assert_eq!(reopened.session.ucs.named().len(), 1);
    assert_eq!(reopened.session.ucs.named()[0].name, "Wall");
    assert_eq!(
        reopened.session.ucs.named()[0].plane,
        WorkPlane::world_xy(3.0)
            .rotated_local(WorldAxis::Z, std::f64::consts::FRAC_PI_2)
            .expect("rotated UCS")
    );
    assert_eq!(reopened.session.ucs.current_name(), "World");
    assert_eq!(reopened.session.ucs.previous_len(), 0);
    assert!(
        !reopened.is_dirty(),
        "an opened archive starts clean and matches its own baseline"
    );
    // Saving the reopened document unchanged writes the same blocks back.
    let resaved = reopened.snapshot_document().expect("snapshot");
    assert_eq!(
        resaved.header.variables["file_settings"],
        snapshot.header.variables["file_settings"]
    );
    assert_eq!(
        resaved.header.variables["named_ucs"],
        snapshot.header.variables["named_ucs"]
    );
}

#[test]
fn a_new_blank_document_clears_named_ucs_and_returns_to_defaults() {
    let mut controller = blank();
    set_all_file_settings(&mut controller);
    controller.sync_file_settings_dirty();
    controller.new_blank_document().expect("new blank");
    assert!(!controller.grid_enabled());
    assert!(!controller.snap_grid_enabled());
    assert!(!controller.ortho_enabled());
    assert_eq!(controller.snap_spacing(), crate::snap::DEFAULT_SNAP_SPACING);
    assert!(controller.session.ucs.named().is_empty());
    assert_eq!(
        controller.session.drafting_extras.current_text_style(),
        "Standard"
    );
    assert_eq!(controller.session.viewport_marker(LayoutId(1)), 0);
    let snapshot = controller.snapshot_document().expect("snapshot");
    let variables = snapshot
        .header
        .variables
        .as_object()
        .expect("variables object");
    assert!(!variables.contains_key("file_settings"));
    assert!(!variables.contains_key("named_ucs"));
    assert!(!controller.is_dirty());
}

// ------------------------------------------------------------ MLSTYLE ----
#[test]
fn a_mlstyle_change_marks_the_header_dirty_and_round_trips_through_the_snapshot() {
    let mut controller = blank();
    let snapshot_before = controller.snapshot_document().expect("snapshot");
    assert!(
        !snapshot_before
            .header
            .variables
            .as_object()
            .expect("variables object")
            .contains_key("multiline_styles"),
        "a blank document writes no multiline_styles block"
    );
    assert!(!controller.is_dirty());

    // The real command funnel: no entity or table row moves, so the command
    // can only dirty the document through the header-only path.
    let db_revision = controller.drawing().expect("drawing").revision();
    let document_revision = controller
        .application
        .workspace
        .documents
        .get(&controller.document_id)
        .expect("document")
        .revision();
    controller
        .execute(command(
            &controller,
            CommandId::MlStyle,
            CommandPayload::Draw2(Box::new(crate::Draw2Payload::MlStyle(
                crate::MlStyleCommand::Set {
                    name: "WALL".into(),
                    spacing: 2.5,
                },
            ))),
        ))
        .expect("MLSTYLE SET");
    assert_eq!(controller.session.ml_styles.current_name(), "WALL");
    assert!(controller.is_dirty(), "editing MLSTYLE dirties the drawing");
    assert_eq!(
        controller.drawing().expect("drawing").revision(),
        db_revision,
        "MLSTYLE writes no drawing row: the database revision is untouched"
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
        "the header-only revision offset records the style edit exactly once"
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
    let block = snapshot.header.variables["multiline_styles"]
        .as_object()
        .expect("multiline_styles written");
    assert_eq!(block["current"], serde_json::Value::from("WALL"));
    let rows = block["styles"].as_array().expect("style rows");
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0]["name"], serde_json::Value::from("STANDARD"));
    assert_eq!(
        rows[1]["spacing"],
        cad_domain::ymodel::json::encode_f64(2.5)
    );

    // A durable save adopts the written table as the baseline and cleans.
    controller.mark_saved(snapshot.revision, None, Vec::new());
    assert!(!controller.is_dirty());
    assert!(controller.dirty_scope().is_empty());
    // Re-applying the same style is not a second dirty mark.
    controller
        .session
        .ml_styles
        .set("wall", 2.5)
        .expect("same style, new spelling case");
    controller.sync_file_settings_dirty();
    assert_eq!(
        controller.snapshot_document().expect("snapshot").revision,
        snapshot.revision,
        "a case-only re-set does not advance the revision"
    );

    // A fresh open of the archive restores the whole table, including the
    // current row.
    let mut reopened = blank();
    let mut persistence = crate::PersistenceState::untitled();
    persistence.saved_revision = snapshot.revision;
    reopened
        .install_snapshot(&snapshot, persistence, Some("wall.ymodel".into()))
        .expect("install snapshot");
    assert_eq!(reopened.session.ml_styles.styles().len(), 2);
    assert_eq!(reopened.session.ml_styles.current_name(), "WALL");
    assert_eq!(reopened.session.ml_styles.current_spacing(), 2.5);
    assert!(
        !reopened.is_dirty(),
        "an opened archive starts clean and matches its own baseline"
    );
    let resaved = reopened.snapshot_document().expect("snapshot");
    assert_eq!(
        resaved.header.variables["multiline_styles"],
        snapshot.header.variables["multiline_styles"]
    );
}

#[test]
fn a_new_blank_document_resets_the_multiline_styles_to_standard() {
    let mut controller = blank();
    controller
        .session
        .ml_styles
        .set("WALL", 2.5)
        .expect("MLSTYLE SET");
    controller.sync_file_settings_dirty();
    assert!(controller.is_dirty());

    controller.new_blank_document().expect("new blank");
    assert_eq!(controller.session.ml_styles.styles().len(), 1);
    assert_eq!(controller.session.ml_styles.current_name(), "STANDARD");
    assert_eq!(
        controller.session.ml_styles.current_spacing(),
        crate::ml_style::DEFAULT_MULTILINE_SPACING
    );
    let variables = controller
        .snapshot_document()
        .expect("snapshot")
        .header
        .variables
        .as_object()
        .expect("variables object")
        .clone();
    assert!(!variables.contains_key("multiline_styles"));
    assert!(!controller.is_dirty());
}

// ------------------------------------------------------- LAYERSTATE ----

fn save_layer_state(controller: &mut HostController, name: &str) {
    controller
        .execute(command(
            controller,
            CommandId::LayerState,
            CommandPayload::LayerState(crate::LayerStateCommand::Save(name.into())),
        ))
        .expect("LAYERSTATE SAVE");
}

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
