//! The seven dynamic-input preference tokens at the `cad-ui-core` boundary:
//! `SETVAR`/`SYSVDLG` read and write, the durable preference write, the status
//! projection and the closed-domain refusals. The command-layer apply and the
//! host persistence path are also pinned in `cad-app`/`cad-host`.

#![allow(unused_imports, unused_macros)]
use super::super::super::*;
use super::super::test_support::*;

fn drawing(session: &CadSession) -> std::sync::Arc<cad_db::DrawingDatabase> {
    session
        .core
        .controller
        .borrow()
        .drawing()
        .expect("a drawing is open")
}

/// A config store that records every persisted preference document.
struct RecordingConfig {
    persisted: RefCell<Vec<String>>,
}
impl ConfigStore for RecordingConfig {
    fn load_config(&self) -> ConfigLoad {
        ConfigLoad::Absent
    }
    fn load_preference(&self) -> ConfigLoad {
        ConfigLoad::Absent
    }
    fn persist_preference(&self, text: &str) -> CadResult<()> {
        self.persisted.borrow_mut().push(text.to_string());
        Ok(())
    }
}

#[test]
fn dynamic_input_defaults_project_on_status_and_in_the_sysvar_rows() {
    let session = session(Rc::new(FakeFiles {
        events: RefCell::new(Vec::new()),
    }));
    let status = session.snapshot(None, None, 0);
    assert_eq!(status.dyn_pi_vis, 1);
    assert_eq!(status.dyn_pi_coords, 0);
    assert_eq!(status.dyn_pi_format, 0);
    assert_eq!(status.dyn_digrip, 31);
    assert_eq!(status.dyn_di_vis, 1);
    assert_eq!(status.dyn_tooltips, 1);
    assert_eq!(status.dyn_info_tips, 1);
    let wire = serde_json::to_value(&status).expect("status serializes");
    assert_eq!(wire["dynPiVis"], serde_json::json!(1));
    assert_eq!(wire["dynPiCoords"], serde_json::json!(0));
    assert_eq!(wire["dynPiFormat"], serde_json::json!(0));
    assert_eq!(wire["dynDigrip"], serde_json::json!(31));
    assert_eq!(wire["dynDiVis"], serde_json::json!(1));
    assert_eq!(wire["dynTooltips"], serde_json::json!(1));
    assert_eq!(wire["dynInfoTips"], serde_json::json!(1));
    for (name, value) in [
        ("DYNPIVIS", "1"),
        ("DYNPICOORDS", "0"),
        ("DYNPIFORMAT", "0"),
        ("DYNDIGRIP", "31"),
        ("DYNDIVIS", "1"),
        ("DYNTOOLTIPS", "1"),
        ("DYNINFOTIPS", "1"),
    ] {
        let row = status
            .system_variables
            .iter()
            .find(|row| row.name == name)
            .unwrap_or_else(|| panic!("{name} row"));
        assert_eq!(row.value.as_deref(), Some(value), "{name}");
        assert_eq!(row.kind.as_deref(), Some("integer"), "{name}");
        assert!(row.absent.is_none(), "{name}");
    }
    // The `cad_settings` wire reports the same values with their defaults.
    let settings = serde_json::to_value(session.settings()).expect("settings serialize");
    assert_eq!(settings["dynPiVis"], serde_json::json!(1));
    assert_eq!(settings["dynPiCoords"], serde_json::json!(0));
    assert_eq!(settings["dynPiFormat"], serde_json::json!(0));
    assert_eq!(settings["dynDigrip"], serde_json::json!(31));
    assert_eq!(settings["dynDiVis"], serde_json::json!(1));
    assert_eq!(settings["dynTooltips"], serde_json::json!(1));
    assert_eq!(settings["dynInfoTips"], serde_json::json!(1));
}

#[test]
fn apply_setting_dynamic_input_tokens_updates_the_live_status_and_refuses_bad_values() {
    let session = session(Rc::new(FakeFiles {
        events: RefCell::new(Vec::new()),
    }));
    let settings = session
        .apply_setting(CadSettingKey::DynPiVis, CadSettingValue::Number(2))
        .expect("an in-domain setting write");
    assert_eq!(settings.dyn_pi_vis, 2);
    assert_eq!(settings.dyn_digrip, 31);
    let status = session.snapshot(None, None, 0);
    assert_eq!(status.dyn_pi_vis, 2);
    let row = status
        .system_variables
        .iter()
        .find(|row| row.name == "DYNPIVIS")
        .expect("DYNPIVIS row");
    assert_eq!(row.value.as_deref(), Some("2"));
    assert_eq!(
        session
            .core
            .controller
            .borrow()
            .session
            .dyn_input_setting(cad_app::DynInputSetting::PiVis),
        2,
        "the session mirror the command layer reads follows the setting write"
    );

    for (key, value) in [
        (CadSettingKey::DynPiVis, CadSettingValue::Number(3)),
        (CadSettingKey::DynDigrip, CadSettingValue::Number(32)),
        (CadSettingKey::DynPiCoords, CadSettingValue::Real(1.0)),
        (CadSettingKey::DynTooltips, CadSettingValue::Bool(true)),
    ] {
        let error = session.apply_setting(key, value).unwrap_err();
        assert_eq!(error, SETTINGS_INVALID_VALUE, "{key:?}");
    }
    assert_eq!(session.snapshot(None, None, 0).dyn_pi_vis, 2);
}

#[test]
fn setvar_and_sysvdlg_write_the_tokens_persist_and_leave_the_drawing_untouched() {
    let config = Rc::new(RecordingConfig {
        persisted: RefCell::new(Vec::new()),
    });
    let session = session_with_config(config.clone());
    let before = drawing(&session).revision();

    // Report form: every name is in the modelled closed set.
    let mut echoed = 0;
    for line in [
        "SETVAR DYNPIVIS",
        "SETVAR DYNPICOORDS",
        "SETVAR DYNPIFORMAT",
        "SETVAR DYNDIGRIP",
        "SETVAR DYNDIVIS",
        "SETVAR DYNTOOLTIPS",
        "SETVAR DYNINFOTIPS",
    ] {
        session
            .command(line)
            .unwrap_or_else(|error| panic!("{line}: {error}"));
        echoed += 1;
    }
    assert!(echoed == 7);

    // Write form through SETVAR: each value persists under its camelCase leaf
    // and the next status poll reports it.
    for (line, wire, expected) in [
        ("SETVAR DYNPIVIS 2", "dynPiVis", 2u64),
        ("SETVAR DYNPICOORDS 1", "dynPiCoords", 1),
        ("SETVAR DYNPIFORMAT 1", "dynPiFormat", 1),
        ("SETVAR DYNDIGRIP 17", "dynDigrip", 17),
        ("SETVAR DYNDIVIS 2", "dynDiVis", 2),
        ("SETVAR DYNTOOLTIPS 0", "dynTooltips", 0),
        ("SETVAR DYNINFOTIPS 0", "dynInfoTips", 0),
    ] {
        session
            .command(line)
            .unwrap_or_else(|error| panic!("{line}: {error}"));
        let persisted = config
            .persisted
            .borrow()
            .last()
            .cloned()
            .expect("the write persists");
        let document: serde_json::Value =
            serde_json::from_str(&persisted).expect("persisted preference is JSON");
        assert_eq!(
            document["interaction"][wire],
            serde_json::json!(expected),
            "{line}"
        );
    }
    let status = session.snapshot(None, None, 0);
    assert_eq!(status.dyn_pi_vis, 2);
    assert_eq!(status.dyn_pi_coords, 1);
    assert_eq!(status.dyn_pi_format, 1);
    assert_eq!(status.dyn_digrip, 17);
    assert_eq!(status.dyn_di_vis, 2);
    assert_eq!(status.dyn_tooltips, 0);
    assert_eq!(status.dyn_info_tips, 0);
    let rows = status.system_variables;
    let dynpivis = rows
        .iter()
        .find(|row| row.name == "DYNPIVIS")
        .expect("DYNPIVIS row");
    assert_eq!(dynpivis.value.as_deref(), Some("2"));

    // The typed SYSVDLG single edit takes the same settings path.
    session
        .command("SYSVDLG DYNTOOLTIPS 1")
        .expect("SYSVDLG single edit");
    assert_eq!(session.snapshot(None, None, 0).dyn_tooltips, 1);
    let persisted = config
        .persisted
        .borrow()
        .last()
        .cloned()
        .expect("the SYSVDLG write persists");
    let document: serde_json::Value = serde_json::from_str(&persisted).expect("JSON");
    assert_eq!(document["interaction"]["dynTooltips"], serde_json::json!(1));

    // Session/preference writes only: no drawing revision and no undo entry.
    assert_eq!(drawing(&session).revision(), before);
}

#[test]
fn out_of_domain_dynamic_input_values_are_refused_without_writing() {
    let config = Rc::new(RecordingConfig {
        persisted: RefCell::new(Vec::new()),
    });
    let session = session_with_config(config.clone());
    for (line, name) in [
        ("SETVAR DYNPIVIS 3", "DYNPIVIS"),
        ("SETVAR DYNPICOORDS 2", "DYNPICOORDS"),
        ("SETVAR DYNPIFORMAT 2", "DYNPIFORMAT"),
        ("SETVAR DYNDIGRIP 32", "DYNDIGRIP"),
        ("SETVAR DYNDIVIS 3", "DYNDIVIS"),
        ("SETVAR DYNTOOLTIPS 2", "DYNTOOLTIPS"),
        ("SETVAR DYNINFOTIPS 2", "DYNINFOTIPS"),
        ("SETVAR DYNPIVIS -1", "DYNPIVIS"),
        ("SETVAR DYNPIVIS 1.0", "DYNPIVIS"),
        ("SETVAR DYNPIVIS ON", "DYNPIVIS"),
        ("SYSVDLG DYNPIVIS 3", "DYNPIVIS"),
        ("SYSVDLG DYNDIGRIP 32", "DYNDIGRIP"),
    ] {
        let error = session.command(line).unwrap_err();
        assert!(
            error.contains("setvar.invalid_value") || error.contains("sysvdlg.invalid_value"),
            "{line}: {error}"
        );
        assert!(
            error.contains(name),
            "{line}: the refusal names {name}: {error}"
        );
    }
    assert!(
        config.persisted.borrow().is_empty(),
        "a refused value writes no preference"
    );
    let status = session.snapshot(None, None, 0);
    assert_eq!(status.dyn_pi_vis, 1);
    assert_eq!(status.dyn_pi_coords, 0);
    assert_eq!(status.dyn_digrip, 31);
    assert_eq!(status.dyn_tooltips, 1);
}
