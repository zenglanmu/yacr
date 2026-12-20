//! The `HPASSOC` hatch-associativity switch at the `cad-ui-core` boundary:
//! `SETVAR`/`SYSVDLG` read and write, the durable root `hatchAssoc` preference
//! write, the status row and the strict 0/1 refusals. The session-only nature
//! (no drawing revision, no undo) is pinned here too.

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
fn hpassoc_defaults_to_one_and_projects_through_the_status_row() {
    let session = session(Rc::new(FakeFiles {
        events: RefCell::new(Vec::new()),
    }));
    let status = session.snapshot(None, None, 0);
    let row = status
        .system_variables
        .iter()
        .find(|row| row.name == "HPASSOC")
        .expect("HPASSOC row");
    assert_eq!(row.value.as_deref(), Some("1"));
    assert_eq!(row.kind.as_deref(), Some("integer"));
    assert!(row.absent.is_none());
    assert!(session.core.controller.borrow().session.hatch_assoc());
}

#[test]
fn setvar_and_sysvdlg_write_hpassoc_persist_and_leave_the_drawing_untouched() {
    let config = Rc::new(RecordingConfig {
        persisted: RefCell::new(Vec::new()),
    });
    let session = session_with_config(config.clone());
    let before = drawing(&session).revision();

    // Report form reads the documented default.
    session
        .command("SETVAR HPASSOC")
        .expect("HPASSOC is in the modelled closed set");
    let status = session.snapshot(None, None, 0);
    let row = status
        .system_variables
        .iter()
        .find(|row| row.name == "HPASSOC")
        .expect("HPASSOC row");
    assert_eq!(row.value.as_deref(), Some("1"));

    // `SETVAR HPASSOC 0` persists the root leaf and updates the session mirror.
    session
        .command("SETVAR HPASSOC 0")
        .expect("SETVAR HPASSOC 0 writes through the host preference");
    assert!(!session.core.controller.borrow().session.hatch_assoc());
    let persisted = config
        .persisted
        .borrow()
        .last()
        .cloned()
        .expect("the write persists");
    let document: serde_json::Value =
        serde_json::from_str(&persisted).expect("persisted preference is JSON");
    assert_eq!(document["hatchAssoc"], serde_json::json!(false));
    let status = session.snapshot(None, None, 0);
    let row = status
        .system_variables
        .iter()
        .find(|row| row.name == "HPASSOC")
        .expect("HPASSOC row");
    assert_eq!(row.value.as_deref(), Some("0"));

    // The typed SYSVDLG single edit takes the same persisted path.
    session
        .command("SYSVDLG HPASSOC 1")
        .expect("SYSVDLG HPASSOC 1 writes through the host preference");
    assert!(session.core.controller.borrow().session.hatch_assoc());
    let persisted = config
        .persisted
        .borrow()
        .last()
        .cloned()
        .expect("the SYSVDLG write persists");
    let document: serde_json::Value = serde_json::from_str(&persisted).expect("JSON");
    assert_eq!(document["hatchAssoc"], serde_json::json!(true));

    assert_eq!(
        drawing(&session).revision(),
        before,
        "the drawing is untouched"
    );
}

#[test]
fn out_of_domain_hpassoc_values_are_refused_without_writing() {
    let config = Rc::new(RecordingConfig {
        persisted: RefCell::new(Vec::new()),
    });
    let session = session_with_config(config.clone());
    for (line, name) in [
        ("SETVAR HPASSOC 2", "HPASSOC"),
        ("SETVAR HPASSOC -1", "HPASSOC"),
        ("SETVAR HPASSOC 1.0", "HPASSOC"),
        ("SETVAR HPASSOC ON", "HPASSOC"),
        ("SETVAR HPASSOC 1 0", "HPASSOC"),
        ("SYSVDLG HPASSOC 2", "HPASSOC"),
        ("SYSVDLG HPASSOC ON", "HPASSOC"),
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
    assert!(
        session.core.controller.borrow().session.hatch_assoc(),
        "still default 1"
    );
    let status = session.snapshot(None, None, 0);
    let row = status
        .system_variables
        .iter()
        .find(|row| row.name == "HPASSOC")
        .expect("HPASSOC row");
    assert_eq!(row.value.as_deref(), Some("1"));
}
