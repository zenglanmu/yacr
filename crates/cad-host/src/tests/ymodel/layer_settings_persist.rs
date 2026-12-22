//! Stored-only Layer Settings survive a real save → reopen through the host
//! archive funnel, and a default document writes no layer keys (so it keeps the
//! lower `.ymodel` minor; the tier itself is pinned in `cad-store-zip`).

use super::*;

#[test]
pub(crate) fn layer_settings_survive_save_and_reopen_and_defaults_write_no_keys() {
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
    assert_eq!(core.controller.borrow().session.layereval(), 0);
    assert_eq!(core.controller.borrow().session.layernotify(), 0);
    assert!(core.controller.borrow().session.visretain());
    assert!(!core.controller.borrow().session.xrefoverride());

    // Saving the untouched default document writes no Layer Settings key.
    core.request_save().expect("default save");
    let default_saved = archive
        .saved
        .lock()
        .unwrap()
        .clone()
        .expect("the default save encoded a snapshot");
    assert!(!default_saved.has_layer_settings());
    assert!(
        default_saved
            .header
            .variables
            .get("file_settings")
            .is_none(),
        "an all-default document writes no file_settings block"
    );

    // Real command funnel: the typed Layer Settings payload writes the session
    // mirror; the host file-settings sync marks the header dirty.
    core.command(
        CommandId::SetVar,
        CommandPayload::LayerSettings(cad_app::LayerSettingsWrite::LayerEval(2)),
    )
    .expect("LAYEREVAL 2");
    core.command(
        CommandId::SetVar,
        CommandPayload::LayerSettings(cad_app::LayerSettingsWrite::LayerNotify(63)),
    )
    .expect("LAYERNOTIFY 63");
    core.command(
        CommandId::SetVar,
        CommandPayload::LayerSettings(cad_app::LayerSettingsWrite::Visretain(false)),
    )
    .expect("VISRETAIN 0");
    // SYSVDLG multi-assignment takes the same drawing file-settings sync path.
    core.command(
        CommandId::Extended(cad_app::ExtendedCommandId::SysVarDialog),
        CommandPayload::SysVarDialog(cad_app::SysVarDialogCommand::Apply(vec![
            cad_app::SysVarAssignment {
                name: "XREFOVERRIDE".into(),
                value: "1".into(),
            },
        ])),
    )
    .expect("SYSVDLG XREFOVERRIDE 1");
    {
        let controller = core.controller.borrow();
        assert_eq!(controller.session.layereval(), 2);
        assert_eq!(controller.session.layernotify(), 63);
        assert!(!controller.session.visretain());
        assert!(controller.session.xrefoverride());
        assert!(
            controller.is_dirty(),
            "the header edit marks the document dirty"
        );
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
    assert!(written.has_layer_settings());
    let block = written
        .header
        .variables
        .get("file_settings")
        .and_then(serde_json::Value::as_object)
        .expect("file_settings block written");
    assert_eq!(block["layereval"], serde_json::Value::from(2u8));
    assert_eq!(block["layernotify"], serde_json::Value::from(63u8));
    assert_eq!(block["visretain"], serde_json::Value::Bool(false));
    assert_eq!(block["xrefoverride"], serde_json::Value::Bool(true));

    // A fresh host reopens the same archive and restores the four values.
    let reopened = core_with(Rc::new(YmodelFiles::default()));
    open_ymodel(&reopened, archive, &bytes).expect("reopen");
    let controller = reopened.controller.borrow();
    assert_eq!(controller.session.layereval(), 2);
    assert_eq!(controller.session.layernotify(), 63);
    assert!(!controller.session.visretain());
    assert!(controller.session.xrefoverride());
    assert_eq!(
        controller.drawing().expect("drawing").file_settings(),
        &cad_db::DocumentFileSettings {
            layereval: 2,
            layernotify: 63,
            visretain: false,
            xrefoverride: true,
            ..cad_db::DocumentFileSettings::default()
        }
    );
    assert!(
        !controller.is_dirty(),
        "the reopened document is clean against its own baseline"
    );
}
