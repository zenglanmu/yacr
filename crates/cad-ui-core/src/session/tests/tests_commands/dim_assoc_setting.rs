//! The `DIMASSOC` dimension-associativity switch at the `cad-ui-core`
//! boundary: `SETVAR`/`SYSVDLG` read and write, the durable root `dimAssoc`
//! preference write, the status row and the strict 0/1/2 refusals. The
//! session-only nature (no drawing revision, no undo) is pinned here too.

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
        .find(|row| row.name == "DIMASSOC")
        .and_then(|row| row.value)
}

#[test]
fn dimassoc_defaults_to_two_and_projects_through_the_status_row() {
    let session = session(Rc::new(FakeFiles {
        events: RefCell::new(Vec::new()),
    }));
    let status = session.snapshot(None, None, 0);
    let row = status
        .system_variables
        .iter()
        .find(|row| row.name == "DIMASSOC")
        .expect("DIMASSOC row");
    assert_eq!(row.value.as_deref(), Some("2"));
    assert_eq!(row.kind.as_deref(), Some("integer"));
    assert!(row.absent.is_none());
    assert_eq!(session.core.controller.borrow().session.dim_assoc(), 2);
}

#[test]
fn setvar_and_sysvdlg_write_dimassoc_persist_and_leave_the_drawing_untouched() {
    let config = Rc::new(RecordingConfig {
        persisted: RefCell::new(Vec::new()),
    });
    let session = session_with_config(config.clone());
    let before = drawing(&session).revision();

    // Report form reads the documented default.
    session
        .command("SETVAR DIMASSOC")
        .expect("DIMASSOC is in the modelled closed set");
    assert_eq!(row_value(&session).as_deref(), Some("2"));

    // `SETVAR DIMASSOC 0` persists the root leaf and updates the session mirror.
    session
        .command("SETVAR DIMASSOC 0")
        .expect("SETVAR DIMASSOC 0 writes through the host preference");
    assert_eq!(session.core.controller.borrow().session.dim_assoc(), 0);
    let persisted = config
        .persisted
        .borrow()
        .last()
        .cloned()
        .expect("the write persists");
    let document: serde_json::Value =
        serde_json::from_str(&persisted).expect("persisted preference is JSON");
    assert_eq!(document["dimAssoc"], serde_json::json!(0));
    assert_eq!(row_value(&session).as_deref(), Some("0"));

    // The typed SYSVDLG single edits take the same persisted path.
    for (text, expected) in [("1", 1u8), ("2", 2u8)] {
        session
            .command(&format!("SYSVDLG DIMASSOC {text}"))
            .expect("SYSVDLG DIMASSOC writes through the host preference");
        assert_eq!(
            session.core.controller.borrow().session.dim_assoc(),
            expected
        );
        let persisted = config
            .persisted
            .borrow()
            .last()
            .cloned()
            .expect("the SYSVDLG write persists");
        let document: serde_json::Value = serde_json::from_str(&persisted).expect("JSON");
        assert_eq!(document["dimAssoc"], serde_json::json!(expected));
    }

    assert_eq!(
        drawing(&session).revision(),
        before,
        "the drawing is untouched"
    );
}

#[test]
fn out_of_domain_dimassoc_values_are_refused_without_writing() {
    let config = Rc::new(RecordingConfig {
        persisted: RefCell::new(Vec::new()),
    });
    let session = session_with_config(config.clone());
    for line in [
        "SETVAR DIMASSOC 3",
        "SETVAR DIMASSOC -1",
        "SETVAR DIMASSOC 1.0",
        "SETVAR DIMASSOC ON",
        "SETVAR DIMASSOC 2 1",
        "SYSVDLG DIMASSOC 3",
        "SYSVDLG DIMASSOC ON",
    ] {
        let error = session.command(line).unwrap_err();
        assert!(
            error.contains("setvar.invalid_value") || error.contains("sysvdlg.invalid_value"),
            "{line}: {error}"
        );
        assert!(
            error.contains("DIMASSOC"),
            "{line}: the refusal names DIMASSOC: {error}"
        );
    }
    assert!(
        config.persisted.borrow().is_empty(),
        "a refused value writes no preference"
    );
    assert_eq!(
        session.core.controller.borrow().session.dim_assoc(),
        2,
        "still default 2"
    );
    assert_eq!(row_value(&session).as_deref(), Some("2"));
}

#[test]
fn dimassoc_parser_mirror_accepts_only_the_three_documented_integers() {
    for (text, expected) in [("0", 0u8), ("1", 1u8), ("2", 2u8), (" 2 ", 2u8)] {
        assert_eq!(
            cad_app::SessionState::parse_dim_assoc(text),
            Some(expected),
            "{text:?}"
        );
    }
    for bad in ["", "3", "-1", "1.0", "ON", "2 1", "DIMASSOC"] {
        assert_eq!(cad_app::SessionState::parse_dim_assoc(bad), None, "{bad:?}");
    }
    let mut session_state =
        cad_app::SessionState::new(cad_domain::DocumentId(1), cad_app::AppMode::Work);
    assert_eq!(session_state.dim_assoc(), 2);
    for value in [0u8, 1, 2] {
        session_state.set_dim_assoc(value).expect("valid value");
        assert_eq!(session_state.dim_assoc(), value);
    }
    assert!(session_state.set_dim_assoc(3).is_err());
    assert_eq!(
        session_state.dim_assoc(),
        2,
        "a refused setter keeps the value"
    );
    assert!(session_state.dim_assoc_creation_associates());
    session_state.set_dim_assoc(1).unwrap();
    assert!(!session_state.dim_assoc_creation_associates());
}

#[test]
fn sysvar_monitor_can_watch_dimassoc_through_the_closed_set() {
    let session = session(Rc::new(FakeFiles {
        events: RefCell::new(Vec::new()),
    }));
    session
        .command("SYSVARMONITOR ADD DIMASSOC")
        .expect("DIMASSOC is in the watchable closed set");
    session
        .command("SETVAR DIMASSOC 0")
        .expect("SETVAR DIMASSOC 0 writes");
    session
        .command("SYSVARMONITOR LIST DIMASSOC")
        .expect("SYSVARMONITOR LIST reports DIMASSOC");
    session
        .command("SYSVARMONITOR REMOVE DIMASSOC")
        .expect("SYSVARMONITOR REMOVE stops watching");
}
