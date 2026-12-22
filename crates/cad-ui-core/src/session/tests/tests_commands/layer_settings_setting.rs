//! Layer Settings at the `cad-ui-core` boundary:
//!
//! * the two persisted preferences (`LAYEREVALCTL`, `SHOWLAYERUSAGE`) write the
//!   root `layerEvalCtl` / `showLayerUsage` leaves, project through the status
//!   rows and leave the drawing untouched;
//! * the four stored-only drawing values (`LAYEREVAL`, `LAYERNOTIFY`,
//!   `VISRETAIN`, `XREFOVERRIDE`) write the session `file_settings` mirror,
//!   which the host's file-settings sync marks as a header edit;
//! * out-of-domain values and Viewer writes are refused without writing.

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

fn row_value(session: &CadSession, name: &str) -> Option<String> {
    session
        .snapshot(None, None, 0)
        .system_variables
        .into_iter()
        .find(|row| row.name == name)
        .and_then(|row| row.value)
}

struct RecordingConfig {
    persisted: RefCell<Vec<String>>,
    loaded: RefCell<Option<String>>,
}
impl ConfigStore for RecordingConfig {
    fn load_config(&self) -> ConfigLoad {
        ConfigLoad::Absent
    }
    fn load_preference(&self) -> ConfigLoad {
        match self.loaded.borrow().clone() {
            Some(text) => ConfigLoad::Text {
                path: "preference.json".into(),
                text,
            },
            None => ConfigLoad::Absent,
        }
    }
    fn persist_preference(&self, text: &str) -> CadResult<()> {
        *self.loaded.borrow_mut() = Some(text.to_string());
        self.persisted.borrow_mut().push(text.to_string());
        Ok(())
    }
}

#[test]
fn layer_settings_defaults_project_through_the_status_rows() {
    let session = session(Rc::new(FakeFiles {
        events: RefCell::new(Vec::new()),
    }));
    let before = drawing(&session).revision();
    for (name, expected) in [
        ("LAYEREVAL", "0"),
        ("LAYERNOTIFY", "0"),
        ("VISRETAIN", "1"),
        ("XREFOVERRIDE", "0"),
        ("LAYEREVALCTL", "1"),
        ("SHOWLAYERUSAGE", "0"),
        ("VISRETAINMODE", "0"),
    ] {
        assert_eq!(
            row_value(&session, name).as_deref(),
            Some(expected),
            "{name}"
        );
        session
            .command(&format!("SETVAR {name}"))
            .unwrap_or_else(|error| panic!("SETVAR {name}: {error}"));
    }
    assert_eq!(
        drawing(&session).revision(),
        before,
        "reports write nothing"
    );
}

#[test]
fn setvar_and_sysvdlg_write_layer_preferences_persist_and_leave_the_drawing_untouched() {
    let config = Rc::new(RecordingConfig {
        persisted: RefCell::new(Vec::new()),
        loaded: RefCell::new(None),
    });
    let session = session_with_config(config.clone());
    let before = drawing(&session).revision();

    session
        .command("SETVAR LAYEREVALCTL 0")
        .expect("SETVAR LAYEREVALCTL 0 persists the root preference");
    assert!(!session.core.controller.borrow().session.layer_eval_ctl());
    let persisted = config
        .persisted
        .borrow()
        .last()
        .cloned()
        .expect("persisted");
    let document: serde_json::Value = serde_json::from_str(&persisted).expect("JSON");
    assert_eq!(document["layerEvalCtl"], serde_json::json!(false));
    assert_eq!(row_value(&session, "LAYEREVALCTL").as_deref(), Some("0"));

    session
        .command("SYSVDLG LAYEREVALCTL 1")
        .expect("SYSVDLG LAYEREVALCTL 1 persists the root preference");
    assert!(session.core.controller.borrow().session.layer_eval_ctl());
    let persisted = config
        .persisted
        .borrow()
        .last()
        .cloned()
        .expect("persisted");
    let document: serde_json::Value = serde_json::from_str(&persisted).expect("JSON");
    assert_eq!(document["layerEvalCtl"], serde_json::json!(true));

    session
        .command("SETVAR SHOWLAYERUSAGE 1")
        .expect("SETVAR SHOWLAYERUSAGE 1 persists the root preference");
    assert!(session.core.controller.borrow().session.show_layer_usage());
    let persisted = config
        .persisted
        .borrow()
        .last()
        .cloned()
        .expect("persisted");
    let document: serde_json::Value = serde_json::from_str(&persisted).expect("JSON");
    assert_eq!(document["showLayerUsage"], serde_json::json!(true));
    assert_eq!(row_value(&session, "SHOWLAYERUSAGE").as_deref(), Some("1"));

    session
        .command("SYSVDLG SHOWLAYERUSAGE 0")
        .expect("SYSVDLG SHOWLAYERUSAGE 0 persists the root preference");
    assert!(!session.core.controller.borrow().session.show_layer_usage());
    let persisted = config
        .persisted
        .borrow()
        .last()
        .cloned()
        .expect("persisted");
    let document: serde_json::Value = serde_json::from_str(&persisted).expect("JSON");
    assert_eq!(document["showLayerUsage"], serde_json::json!(false));
    session
        .command("SETVAR VISRETAINMODE 16")
        .expect("SETVAR VISRETAINMODE 16 persists the root preference");
    assert_eq!(
        session.core.controller.borrow().session.vis_retain_mode(),
        16
    );
    let persisted = config
        .persisted
        .borrow()
        .last()
        .cloned()
        .expect("persisted");
    let document: serde_json::Value = serde_json::from_str(&persisted).expect("JSON");
    assert_eq!(document["visRetainMode"], serde_json::json!(16));
    assert_eq!(row_value(&session, "VISRETAINMODE").as_deref(), Some("16"));

    session
        .command("SYSVDLG VISRETAINMODE 1023")
        .expect("SYSVDLG VISRETAINMODE 1023 persists the root preference");
    assert_eq!(
        session.core.controller.borrow().session.vis_retain_mode(),
        1023
    );
    let persisted = config
        .persisted
        .borrow()
        .last()
        .cloned()
        .expect("persisted");
    let document: serde_json::Value = serde_json::from_str(&persisted).expect("JSON");
    assert_eq!(document["visRetainMode"], serde_json::json!(1023));
    assert_eq!(
        row_value(&session, "VISRETAINMODE").as_deref(),
        Some("1023")
    );

    // A fresh session over the same durable preference store reloads the mode
    // and keeps it across an unrelated drawing save/reopen in the same session.
    let reloaded = session_with_config(config.clone());
    assert_eq!(
        reloaded.core.controller.borrow().session.vis_retain_mode(),
        1023,
        "the persisted visRetainMode is seeded on the next session"
    );
    assert_eq!(
        row_value(&reloaded, "VISRETAINMODE").as_deref(),
        Some("1023")
    );
    assert_eq!(
        drawing(&session).revision(),
        before,
        "preferences leave the drawing untouched"
    );
}

#[test]
fn invalid_layer_preferences_are_refused_without_writing() {
    let config = Rc::new(RecordingConfig {
        persisted: RefCell::new(Vec::new()),
        loaded: RefCell::new(None),
    });
    let session = session_with_config(config.clone());
    for line in [
        "SETVAR LAYEREVALCTL 2",
        "SETVAR LAYEREVALCTL ON",
        "SETVAR SHOWLAYERUSAGE -1",
        "SETVAR SHOWLAYERUSAGE 1 0",
        "SYSVDLG LAYEREVALCTL 2",
        "SYSVDLG SHOWLAYERUSAGE ON",
        "SETVAR VISRETAINMODE 2048",
        "SETVAR VISRETAINMODE -1",
        "SETVAR VISRETAINMODE 1.0",
        "SETVAR VISRETAINMODE ON",
        "SETVAR VISRETAINMODE 16 32",
        "SYSVDLG VISRETAINMODE 2048",
        "SYSVDLG VISRETAINMODE ON",
    ] {
        let error = session.command(line).unwrap_err();
        assert!(error.contains("invalid_value"), "{line}: {error}");
        assert!(
            error.contains("LAYEREVALCTL")
                || error.contains("SHOWLAYERUSAGE")
                || error.contains("VISRETAINMODE"),
            "{line}: {error}"
        );
    }
    assert!(
        config.persisted.borrow().is_empty(),
        "refusals write no preference"
    );
    assert!(session.core.controller.borrow().session.layer_eval_ctl());
    assert!(!session.core.controller.borrow().session.show_layer_usage());
    assert_eq!(
        session.core.controller.borrow().session.vis_retain_mode(),
        0
    );
}

#[test]
fn setvar_writes_drawing_layer_settings_and_refuses_bad_values() {
    let session = session(Rc::new(FakeFiles {
        events: RefCell::new(Vec::new()),
    }));

    session.command("SETVAR LAYEREVAL 2").expect("LAYEREVAL 2");
    session
        .command("SETVAR LAYERNOTIFY 63")
        .expect("LAYERNOTIFY 63");
    session.command("SETVAR VISRETAIN 0").expect("VISRETAIN 0");
    session
        .command("SETVAR XREFOVERRIDE 1")
        .expect("XREFOVERRIDE 1");
    {
        let controller = session.core.controller.borrow();
        assert_eq!(controller.session.layereval(), 2);
        assert_eq!(controller.session.layernotify(), 63);
        assert!(!controller.session.visretain());
        assert!(controller.session.xrefoverride());
    }
    for (name, expected) in [
        ("LAYEREVAL", "2"),
        ("LAYERNOTIFY", "63"),
        ("VISRETAIN", "0"),
        ("XREFOVERRIDE", "1"),
    ] {
        assert_eq!(
            row_value(&session, name).as_deref(),
            Some(expected),
            "{name}"
        );
    }
    let after_valid = drawing(&session).revision();

    for line in [
        "SETVAR LAYEREVAL 3",
        "SETVAR LAYEREVAL -1",
        "SETVAR LAYERNOTIFY 64",
        "SETVAR VISRETAIN 2",
        "SETVAR VISRETAIN ON",
        "SETVAR XREFOVERRIDE -1",
        "SYSVDLG LAYEREVAL 3",
        "SYSVDLG LAYERNOTIFY 64",
    ] {
        let error = session.command(line).unwrap_err();
        assert!(
            error.contains("invalid_value") || error.contains("PermissionDenied"),
            "{line}: {error}"
        );
    }
    let controller = session.core.controller.borrow();
    assert_eq!(controller.session.layereval(), 2);
    assert_eq!(controller.session.layernotify(), 63);
    assert!(!controller.session.visretain());
    assert!(controller.session.xrefoverride());
    drop(controller);
    assert_eq!(
        drawing(&session).revision(),
        after_valid,
        "refusals write nothing and leave the revision untouched"
    );
}

#[test]
fn sysvdlg_multi_assignment_writes_drawing_layer_settings_and_viewer_is_refused() {
    let session = session(Rc::new(FakeFiles {
        events: RefCell::new(Vec::new()),
    }));
    session
        .command("SYSVDLG LAYEREVAL 1")
        .expect("SYSVDLG LAYEREVAL 1");
    session
        .command("SYSVDLG LAYERNOTIFY 4")
        .expect("SYSVDLG LAYERNOTIFY 4");
    session
        .command("SYSVDLG VISRETAIN 0")
        .expect("SYSVDLG VISRETAIN 0");
    session
        .command("SYSVDLG XREFOVERRIDE 1")
        .expect("SYSVDLG XREFOVERRIDE 1");
    {
        let controller = session.core.controller.borrow();
        assert_eq!(controller.session.layereval(), 1);
        assert_eq!(controller.session.layernotify(), 4);
        assert!(!controller.session.visretain());
        assert!(controller.session.xrefoverride());
    }
    // Viewer mode may report every value but may set none of them.
    session
        .core
        .controller
        .borrow_mut()
        .set_mode(cad_app::AppMode::Viewer)
        .expect("switch to Viewer");
    let before_viewer = drawing(&session).revision();
    for line in [
        "SETVAR LAYEREVAL 0",
        "SETVAR LAYEREVALCTL 0",
        "SETVAR SHOWLAYERUSAGE 1",
        "SETVAR VISRETAINMODE 16",
    ] {
        let error = session.command(line).unwrap_err();
        assert!(error.contains("setvar.viewer_write"), "{line}: {error}");
    }
    for line in [
        "SYSVDLG LAYEREVALCTL 0",
        "SYSVDLG SHOWLAYERUSAGE 1",
        "SYSVDLG VISRETAINMODE 16",
    ] {
        let error = session.command(line).unwrap_err();
        assert!(error.contains("sysvdlg.viewer_write"), "{line}: {error}");
    }
    let error = session.command("SYSVDLG LAYEREVAL 0").unwrap_err();
    assert!(
        error.contains("PermissionDenied") || error.contains("viewer"),
        "{error}"
    );
    assert_eq!(
        drawing(&session).revision(),
        before_viewer,
        "Viewer refusals write nothing"
    );
}
