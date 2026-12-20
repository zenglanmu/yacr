//! The `VPLAYEROVERRIDES` / `VPLAYEROVERRIDESMODE` pair at the `cad-ui-core`
//! boundary: the live `0`/`1` query of the current paper viewport, the strict
//! persisted mode write (root `vplayerOverridesMode`), read-only refusals and
//! the fact that mode `0` never blocks `VPLAYER` from storing an override.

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

fn sheet_with_two_viewports(session: &CadSession) {
    session
        .command("LAYOUT NEW Sheet One")
        .expect("create a paper layout");
    session
        .command("LAYOUT SET Sheet One")
        .expect("switch to the paper layout");
    session.command("MVIEW 0 0 100 50").expect("first viewport");
    session
        .command("MVIEW 110 0 210 50")
        .expect("second viewport");
}

#[test]
fn vplayer_overrides_defaults_track_the_current_paper_viewport() {
    let session = session(Rc::new(FakeFiles {
        events: RefCell::new(Vec::new()),
    }));
    let before = drawing(&session).revision();
    assert_eq!(
        row_value(&session, "VPLAYEROVERRIDESMODE").as_deref(),
        Some("1")
    );
    assert_eq!(
        row_value(&session, "VPLAYEROVERRIDES").as_deref(),
        Some("0")
    );
    assert!(session.command("SETVAR VPLAYEROVERRIDES").is_ok());
    assert_eq!(drawing(&session).revision(), before);

    sheet_with_two_viewports(&session);
    assert_eq!(
        row_value(&session, "VPLAYEROVERRIDES").as_deref(),
        Some("0"),
        "a fresh viewport has no override"
    );
    session
        .command("VPLAYER FREEZE 0")
        .expect("freeze layer 0 in the current viewport");
    assert_eq!(
        row_value(&session, "VPLAYEROVERRIDES").as_deref(),
        Some("1")
    );
    session.command("VPLAYER THAW 0").expect("thaw layer 0");
    assert_eq!(
        row_value(&session, "VPLAYEROVERRIDES").as_deref(),
        Some("0")
    );

    // Target the second viewport explicitly, then switch the current viewport
    // with CVPORT: the read-only query follows the marker. VPLAYER viewport
    // indices are zero-based (`[1]` is the second viewport, `CVPORT 2` selects
    // it with the command line's one-based numbering).
    session
        .command("VPLAYER FREEZE 0 [1]")
        .expect("freeze layer 0 in viewport 2");
    assert_eq!(
        row_value(&session, "VPLAYEROVERRIDES").as_deref(),
        Some("0"),
        "viewport 1 is still current and has no override"
    );
    session.command("CVPORT 2").expect("switch viewport");
    assert_eq!(
        row_value(&session, "VPLAYEROVERRIDES").as_deref(),
        Some("1")
    );
    session.command("CVPORT 1").expect("switch back");
    assert_eq!(
        row_value(&session, "VPLAYEROVERRIDES").as_deref(),
        Some("0")
    );

    // Switching back to model space reports 0 and never fabricates a viewport.
    session.command("MSPACE").expect("model space");
    assert_eq!(
        row_value(&session, "VPLAYEROVERRIDES").as_deref(),
        Some("0")
    );
}

#[test]
fn vplayer_overrides_mode_writes_the_root_preference_and_the_drawing_is_untouched() {
    let config = Rc::new(RecordingConfig {
        persisted: RefCell::new(Vec::new()),
    });
    let session = session_with_config(config.clone());
    let before = drawing(&session).revision();

    session
        .command("SETVAR VPLAYEROVERRIDESMODE 0")
        .expect("mode 0 writes through the host preference");
    assert!(!session
        .core
        .controller
        .borrow()
        .session
        .vplayer_overrides_mode());
    let persisted = config
        .persisted
        .borrow()
        .last()
        .cloned()
        .expect("persisted");
    let document: serde_json::Value =
        serde_json::from_str(&persisted).expect("persisted preference is JSON");
    assert_eq!(document["vplayerOverridesMode"], serde_json::json!(false));
    assert_eq!(
        row_value(&session, "VPLAYEROVERRIDESMODE").as_deref(),
        Some("0")
    );

    session
        .command("SYSVDLG VPLAYEROVERRIDESMODE 1")
        .expect("SYSVDLG mode 1 writes through the host preference");
    assert!(session
        .core
        .controller
        .borrow()
        .session
        .vplayer_overrides_mode());
    let persisted = config
        .persisted
        .borrow()
        .last()
        .cloned()
        .expect("persisted");
    let document: serde_json::Value = serde_json::from_str(&persisted).expect("JSON");
    assert_eq!(document["vplayerOverridesMode"], serde_json::json!(true));
    assert_eq!(
        row_value(&session, "VPLAYEROVERRIDESMODE").as_deref(),
        Some("1")
    );
    assert_eq!(
        drawing(&session).revision(),
        before,
        "the drawing is untouched"
    );
}

#[test]
fn vplayer_overrides_mode_zero_does_not_block_setting_viewport_overrides() {
    let config = Rc::new(RecordingConfig {
        persisted: RefCell::new(Vec::new()),
    });
    let session = session_with_config(config);
    session
        .command("SETVAR VPLAYEROVERRIDESMODE 0")
        .expect("mode 0");
    sheet_with_two_viewports(&session);
    session
        .command("VPLAYER FREEZE 0")
        .expect("VPLAYER still stores overrides while the mode is 0");
    assert_eq!(
        row_value(&session, "VPLAYEROVERRIDES").as_deref(),
        Some("1")
    );
    let stored = drawing(&session)
        .layout(cad_domain::LayoutId(
            session
                .snapshot(None, None, 0)
                .layouts
                .first()
                .map(|row| row.id)
                .expect("a paper layout"),
        ))
        .expect("layout")
        .viewports[0]
        .layer_overrides
        .values()
        .any(|frozen| *frozen);
    assert!(stored, "the override row is really stored");
}

#[test]
fn invalid_vplayer_overrides_mode_values_and_read_only_writes_are_refused() {
    let config = Rc::new(RecordingConfig {
        persisted: RefCell::new(Vec::new()),
    });
    let session = session_with_config(config.clone());
    for line in [
        "SETVAR VPLAYEROVERRIDESMODE 2",
        "SETVAR VPLAYEROVERRIDESMODE -1",
        "SETVAR VPLAYEROVERRIDESMODE 1.0",
        "SETVAR VPLAYEROVERRIDESMODE ON",
        "SETVAR VPLAYEROVERRIDESMODE 1 0",
        "SYSVDLG VPLAYEROVERRIDESMODE 2",
        "SYSVDLG VPLAYEROVERRIDESMODE ON",
    ] {
        let error = session.command(line).unwrap_err();
        assert!(error.contains("invalid_value"), "{line}: {error}");
        assert!(error.contains("VPLAYEROVERRIDESMODE"), "{line}: {error}");
    }
    for line in ["SETVAR VPLAYEROVERRIDES 1", "SYSVDLG VPLAYEROVERRIDES 1"] {
        let error = session.command(line).unwrap_err();
        assert!(
            error.contains("read_only"),
            "{line}: the write is refused as read-only: {error}"
        );
        assert!(error.contains("VPLAYEROVERRIDES"), "{line}: {error}");
    }
    assert!(
        config.persisted.borrow().is_empty(),
        "refusals write no preference"
    );
    assert!(session
        .core
        .controller
        .borrow()
        .session
        .vplayer_overrides_mode());
}
