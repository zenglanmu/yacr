//! File-level drawing settings and named UCS survive a real save → reopen
//! through the host archive funnel.

use super::*;
use cad_app::{ExtendedCommandId, UcsCommand};

#[test]
pub(crate) fn file_settings_and_named_ucs_survive_save_and_reopen() {
    let files = Rc::new(YmodelFiles::default());
    let core = core_with(files.clone());
    let (snapshot, bytes) = archived_document();
    files
        .disk
        .borrow_mut()
        .insert(YMODEL_PATH.to_string(), bytes.clone());
    let archive = Arc::new(FakeArchive::new(LoadedArchive {
        snapshot: snapshot.clone(),
        manifest: manifest(snapshot.revision),
    }));
    open_ymodel(&core, archive.clone(), &bytes).expect("open");

    // Real command funnel: GRID/SNAPUNIT/ORTHO and a named UCS.
    core.command(CommandId::ToggleGrid, CommandPayload::None)
        .expect("GRID");
    core.command(CommandId::SetSnapSpacing, CommandPayload::SnapSpacing(2.5))
        .expect("SNAPUNIT");
    core.command(CommandId::ToggleOrtho, CommandPayload::None)
        .expect("ORTHO");
    core.command(
        CommandId::Extended(ExtendedCommandId::Ucs),
        CommandPayload::Ucs(UcsCommand::Save("Wall".into())),
    )
    .expect("UCS SAVE");

    // A direct session write (the argument path also mutates the session
    // directly) is picked up by the sync used before save/recovery.
    {
        let mut controller = core.controller.borrow_mut();
        controller
            .session
            .drafting_extras
            .set_current_text_style("Title".into());
        controller
            .session
            .drafting_extras
            .set_elev(4.0)
            .expect("ELEV");
        assert!(
            controller.sync_file_settings_dirty(),
            "the direct session write is noticed"
        );
        assert!(controller.is_dirty(), "the document is now dirty");
    }
    core.request_save().expect("native save");
    assert!(
        !core.controller.borrow().is_dirty(),
        "a durable save clears dirty"
    );

    let written = archive
        .saved
        .lock()
        .unwrap()
        .clone()
        .expect("the save encoded a snapshot");
    let variables = written
        .header
        .variables
        .as_object()
        .expect("variables object");
    let block = variables
        .get("file_settings")
        .and_then(serde_json::Value::as_object)
        .expect("file_settings block written");
    assert_eq!(block["grid"], serde_json::Value::Bool(true));
    assert!(
        !block.contains_key("snap"),
        "a default field is omitted from the opt-in block"
    );
    assert_eq!(block["ortho"], serde_json::Value::Bool(true));
    assert_eq!(block["textstyle"], serde_json::Value::from("Title"));
    assert_eq!(block["elev"], cad_domain::ymodel::json::encode_f64(4.0));
    let named = variables
        .get("named_ucs")
        .and_then(serde_json::Value::as_array)
        .expect("named_ucs block written");
    assert_eq!(named.len(), 1);
    assert_eq!(named[0]["name"], serde_json::Value::from("Wall"));

    // A fresh host reopens the same archive and restores the session.
    let reopened = core_with(Rc::new(YmodelFiles::default()));
    // App-level interaction preferences must not clobber the values saved in
    // the drawing when the archive is opened.
    reopened
        .apply_setting(
            crate::settings::CadSettingKey::OrthoEnabled,
            crate::settings::CadSettingValue::Bool(false),
        )
        .expect("preference ORTHO off");
    reopened
        .apply_setting(
            crate::settings::CadSettingKey::GridSnapEnabled,
            crate::settings::CadSettingValue::Bool(true),
        )
        .expect("preference SNAP on");
    reopened
        .apply_setting(
            crate::settings::CadSettingKey::SnapSpacing,
            crate::settings::CadSettingValue::Real(7.0),
        )
        .expect("preference SNAPUNIT 7");
    open_ymodel(&reopened, archive, &bytes).expect("reopen");
    let controller = reopened.controller.borrow();
    assert!(controller.grid_enabled());
    assert!(
        !controller.snap_grid_enabled(),
        "the archived SNAP=off wins over the app preference"
    );
    assert_eq!(controller.snap_spacing(), 2.5);
    assert!(controller.ortho_enabled());
    assert_eq!(
        controller.session.drafting_extras.current_text_style(),
        "Title"
    );
    assert_eq!(controller.session.drafting_extras.elev(), 4.0);
    assert_eq!(controller.session.ucs.named().len(), 1);
    assert_eq!(controller.session.ucs.named()[0].name, "Wall");
    assert!(
        !controller.is_dirty(),
        "the reopened document is clean against its own baseline"
    );
}

#[test]
pub(crate) fn multiline_styles_survive_save_and_reopen() {
    let files = Rc::new(YmodelFiles::default());
    let core = core_with(files.clone());
    let (snapshot, bytes) = archived_document();
    files
        .disk
        .borrow_mut()
        .insert(YMODEL_PATH.to_string(), bytes.clone());
    let archive = Arc::new(FakeArchive::new(LoadedArchive {
        snapshot: snapshot.clone(),
        manifest: manifest(snapshot.revision),
    }));
    open_ymodel(&core, archive.clone(), &bytes).expect("open");

    // A blank archive starts on the default table, and opening it must not
    // look like an edit.
    assert!(!core.controller.borrow().is_dirty());
    assert_eq!(
        core.controller.borrow().session.ml_styles.current_name(),
        "STANDARD"
    );

    // The real command funnel: MLSTYLE SET writes no entity or table row, so
    // the dirty mark can only come from the header-only path.
    core.command(
        CommandId::MlStyle,
        CommandPayload::Draw2(Box::new(cad_app::Draw2Payload::MlStyle(
            cad_app::MlStyleCommand::Set {
                name: "WALL".into(),
                spacing: 2.5,
            },
        ))),
    )
    .expect("MLSTYLE SET");
    assert!(
        core.controller.borrow().is_dirty(),
        "editing MLSTYLE dirties the drawing"
    );
    core.request_save().expect("native save");
    assert!(
        !core.controller.borrow().is_dirty(),
        "a durable save clears dirty"
    );

    let written = archive
        .saved
        .lock()
        .unwrap()
        .clone()
        .expect("the save encoded a snapshot");
    let block = written
        .header
        .variables
        .as_object()
        .expect("variables object")
        .get("multiline_styles")
        .and_then(serde_json::Value::as_object)
        .expect("multiline_styles block written")
        .clone();
    assert_eq!(block["current"], serde_json::Value::from("WALL"));
    assert_eq!(
        block["styles"].as_array().expect("style rows").len(),
        2,
        "the default STANDARD row is kept beside the new style"
    );

    // A fresh host reopens the same archive and restores the table.
    let reopened = core_with(Rc::new(YmodelFiles::default()));
    open_ymodel(&reopened, archive, &bytes).expect("reopen");
    let controller = reopened.controller.borrow();
    assert_eq!(controller.session.ml_styles.styles().len(), 2);
    assert_eq!(controller.session.ml_styles.current_name(), "WALL");
    assert_eq!(controller.session.ml_styles.current_spacing(), 2.5);
    assert_eq!(
        controller.session.ml_styles.styles()[0].name,
        "STANDARD",
        "definition order survives the round trip"
    );
    assert!(
        !controller.is_dirty(),
        "the reopened document is clean against its own baseline"
    );
}

#[test]
pub(crate) fn layer_states_survive_save_and_reopen() {
    let files = Rc::new(YmodelFiles::default());
    let core = core_with(files.clone());
    let (snapshot, bytes) = archived_document();
    files
        .disk
        .borrow_mut()
        .insert(YMODEL_PATH.to_string(), bytes.clone());
    let archive = Arc::new(FakeArchive::new(LoadedArchive {
        snapshot: snapshot.clone(),
        manifest: manifest(snapshot.revision),
    }));
    open_ymodel(&core, archive.clone(), &bytes).expect("open");

    // An archive with no layer-state block opens with an empty store and is not
    // dirty: the opt-in default is the baseline.
    assert!(!core.controller.borrow().is_dirty());
    assert!(core.layer_states().states.is_empty());

    // The real command funnel: `LAYERSTATE SAVE` writes no entity or table row,
    // so the dirty mark can only come from the header-only path.
    core.command(
        CommandId::LayerState,
        CommandPayload::LayerState(cad_app::LayerStateCommand::Save("Plan A".into())),
    )
    .expect("LAYERSTATE SAVE");
    assert!(
        core.controller.borrow().is_dirty(),
        "saving a layer state dirties the drawing"
    );
    assert_eq!(core.layer_states().states.len(), 1);
    core.request_save().expect("native save");
    assert!(
        !core.controller.borrow().is_dirty(),
        "a durable save clears dirty"
    );

    let written = archive
        .saved
        .lock()
        .unwrap()
        .clone()
        .expect("the save encoded a snapshot");
    let rows = written
        .header
        .variables
        .as_object()
        .expect("variables object")
        .get("layer_states")
        .and_then(serde_json::Value::as_array)
        .expect("layer_states block written");
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0]["name"], serde_json::Value::from("Plan A"));
    assert!(
        !rows[0]["layers"]
            .as_array()
            .expect("captured layer rows")
            .is_empty(),
        "the snapshot captures the drawing's layer rows"
    );

    // A fresh host reopens the same archive with the store restored.
    let reopened = core_with(Rc::new(YmodelFiles::default()));
    open_ymodel(&reopened, archive, &bytes).expect("reopen");
    let list = reopened.layer_states();
    assert_eq!(list.states.len(), 1);
    assert_eq!(list.states[0].name, "Plan A");
    assert_eq!(list.cap, 32);
    assert!(
        !reopened.controller.borrow().is_dirty(),
        "the reopened document is clean against its own baseline"
    );
}
