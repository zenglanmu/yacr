//! The `HPGAPTOL` hatch gap tolerance at the `cad-ui-core` boundary:
//! `SETVAR`/`SYSVDLG` read and write, the durable root `hpgapTol` preference
//! write, the status row and the strict plain-decimal refusals. The session-only
//! nature (no drawing revision, no undo) is pinned here too.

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

fn row_value(session: &CadSession) -> Option<String> {
    session
        .snapshot(None, None, 0)
        .system_variables
        .into_iter()
        .find(|row| row.name == "HPGAPTOL")
        .and_then(|row| row.value)
}

#[test]
fn hpgaptol_defaults_to_zero_and_projects_through_the_status_row() {
    let session = session(Rc::new(FakeFiles {
        events: RefCell::new(Vec::new()),
    }));
    let status = session.snapshot(None, None, 0);
    let row = status
        .system_variables
        .iter()
        .find(|row| row.name == "HPGAPTOL")
        .expect("HPGAPTOL row");
    assert_eq!(row.value.as_deref(), Some("0"));
    assert_eq!(row.kind.as_deref(), Some("real"));
    assert!(row.absent.is_none());
    assert_eq!(session.core.controller.borrow().session.hpgap_tol(), 0.0);
}

#[test]
fn setvar_and_sysvdlg_write_hpgaptol_persist_and_leave_the_drawing_untouched() {
    let config = Rc::new(RecordingConfig {
        persisted: RefCell::new(Vec::new()),
    });
    let session = session_with_config(config.clone());
    let before = drawing(&session).revision();

    // Report form reads the documented default.
    session
        .command("SETVAR HPGAPTOL")
        .expect("HPGAPTOL is in the modelled closed set");
    assert_eq!(row_value(&session).as_deref(), Some("0"));

    // `SETVAR HPGAPTOL 0.5` persists the root leaf and updates the session mirror.
    session
        .command("SETVAR HPGAPTOL 0.5")
        .expect("SETVAR HPGAPTOL 0.5 writes through the host preference");
    assert_eq!(session.core.controller.borrow().session.hpgap_tol(), 0.5);
    let persisted = config
        .persisted
        .borrow()
        .last()
        .cloned()
        .expect("the write persists");
    let document: serde_json::Value =
        serde_json::from_str(&persisted).expect("persisted preference is JSON");
    assert_eq!(document["hpgapTol"].as_f64(), Some(0.5));
    assert_eq!(row_value(&session).as_deref(), Some("0.5"));

    // `0.50` parses to the same tolerance and renders without trailing zeros.
    session
        .command("SETVAR HPGAPTOL 0.50")
        .expect("0.50 is a valid plain decimal");
    assert_eq!(row_value(&session).as_deref(), Some("0.5"));

    // The typed SYSVDLG single edits take the same persisted path.
    for (text, expected) in [("0", 0.0f64), ("0.25", 0.25), ("2.5", 2.5)] {
        session
            .command(&format!("SYSVDLG HPGAPTOL {text}"))
            .expect("SYSVDLG HPGAPTOL writes through the host preference");
        assert_eq!(
            session.core.controller.borrow().session.hpgap_tol(),
            expected
        );
        let persisted = config
            .persisted
            .borrow()
            .last()
            .cloned()
            .expect("the SYSVDLG write persists");
        let document: serde_json::Value = serde_json::from_str(&persisted).expect("JSON");
        assert_eq!(document["hpgapTol"].as_f64(), Some(expected));
    }

    assert_eq!(
        drawing(&session).revision(),
        before,
        "the drawing is untouched"
    );
}

#[test]
fn out_of_grammar_hpgaptol_values_are_refused_without_writing() {
    let config = Rc::new(RecordingConfig {
        persisted: RefCell::new(Vec::new()),
    });
    let session = session_with_config(config.clone());
    for line in [
        "SETVAR HPGAPTOL -0.5",
        "SETVAR HPGAPTOL +0.5",
        "SETVAR HPGAPTOL .5",
        "SETVAR HPGAPTOL 5.",
        "SETVAR HPGAPTOL 1e-3",
        "SETVAR HPGAPTOL ON",
        "SETVAR HPGAPTOL 0.5 1",
        "SYSVDLG HPGAPTOL -1",
        "SYSVDLG HPGAPTOL 1e-3",
        "SYSVDLG HPGAPTOL ON",
    ] {
        let error = session.command(line).unwrap_err();
        assert!(
            error.contains("setvar.invalid_value") || error.contains("sysvdlg.invalid_value"),
            "{line}: {error}"
        );
        assert!(
            error.contains("HPGAPTOL"),
            "{line}: the refusal names HPGAPTOL: {error}"
        );
    }
    assert!(
        config.persisted.borrow().is_empty(),
        "a refused value writes no preference"
    );
    assert_eq!(
        session.core.controller.borrow().session.hpgap_tol(),
        0.0,
        "still default 0"
    );
    assert_eq!(row_value(&session).as_deref(), Some("0"));
}

#[test]
fn hpgaptol_parser_mirror_accepts_only_plain_non_negative_decimals() {
    for (text, expected) in [
        ("0", 0.0f64),
        ("0.0", 0.0),
        ("0.5", 0.5),
        ("0.50", 0.5),
        (" 0.5 ", 0.5),
        ("10", 10.0),
    ] {
        assert_eq!(
            cad_app::SessionState::parse_hpgap_tol(text),
            Some(expected),
            "{text:?}"
        );
    }
    for bad in [
        "", " ", "-0.5", "+0.5", ".5", "5.", "1e-3", "ON", "0.5 1", "NaN", "inf", "1e999",
    ] {
        assert_eq!(cad_app::SessionState::parse_hpgap_tol(bad), None, "{bad:?}");
    }
    let mut session_state =
        cad_app::SessionState::new(cad_domain::DocumentId(1), cad_app::AppMode::Work);
    assert_eq!(session_state.hpgap_tol(), 0.0);
    for value in [0.0f64, 0.5, 10.0] {
        session_state.set_hpgap_tol(value).expect("valid value");
        assert_eq!(session_state.hpgap_tol(), value);
    }
    assert!(session_state.set_hpgap_tol(-0.5).is_err());
    assert!(session_state.set_hpgap_tol(f64::NAN).is_err());
    assert_eq!(
        session_state.hpgap_tol(),
        10.0,
        "a refused setter keeps the value"
    );
    assert_eq!(cad_app::SessionState::format_hpgap_tol(0.0), "0");
    assert_eq!(cad_app::SessionState::format_hpgap_tol(0.5), "0.5");
    assert_eq!(cad_app::SessionState::format_hpgap_tol(10.0), "10");
}

#[test]
fn sysvar_monitor_can_watch_hpgaptol_through_the_closed_set() {
    let session = session(Rc::new(FakeFiles {
        events: RefCell::new(Vec::new()),
    }));
    session
        .command("SYSVARMONITOR ADD HPGAPTOL")
        .expect("HPGAPTOL is in the watchable closed set");
    session
        .command("SETVAR HPGAPTOL 0.5")
        .expect("SETVAR HPGAPTOL 0.5 writes");
    session
        .command("SYSVARMONITOR LIST HPGAPTOL")
        .expect("SYSVARMONITOR LIST reports HPGAPTOL");
    session
        .command("SYSVARMONITOR REMOVE HPGAPTOL")
        .expect("SYSVARMONITOR REMOVE stops watching");
}
