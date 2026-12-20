//! The `ZOOMWHEEL` mouse-wheel zoom direction at the `cad-ui-core` boundary:
//! the strict `0`/`1` grammar, the persisted root `zoomWheel` preference, the
//! session mirror seeding, and the fact that the drawing is untouched.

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

#[test]
fn zoom_wheel_defaults_to_zero_and_reports_the_session_mirror() {
    let session = session(Rc::new(FakeFiles {
        events: RefCell::new(Vec::new()),
    }));
    let before = drawing(&session).revision();
    assert_eq!(row_value(&session, "ZOOMWHEEL").as_deref(), Some("0"));
    assert!(!session
        .core
        .controller
        .borrow()
        .session
        .zoom_wheel_reversed());
    assert!(session.command("SETVAR ZOOMWHEEL").is_ok());
    assert_eq!(drawing(&session).revision(), before);
}

#[test]
fn zoom_wheel_writes_the_root_preference_and_the_drawing_is_untouched() {
    let config = Rc::new(RecordingConfig {
        persisted: RefCell::new(Vec::new()),
    });
    let session = session_with_config(config.clone());
    let before = drawing(&session).revision();

    session
        .command("SETVAR ZOOMWHEEL 1")
        .expect("ZOOMWHEEL 1 writes through the host preference");
    assert!(session
        .core
        .controller
        .borrow()
        .session
        .zoom_wheel_reversed());
    let persisted = config
        .persisted
        .borrow()
        .last()
        .cloned()
        .expect("persisted");
    let document: serde_json::Value =
        serde_json::from_str(&persisted).expect("persisted preference is JSON");
    assert_eq!(document["zoomWheel"], serde_json::json!(true));
    assert_eq!(row_value(&session, "ZOOMWHEEL").as_deref(), Some("1"));

    session
        .command("SYSVDLG ZOOMWHEEL 0")
        .expect("SYSVDLG ZOOMWHEEL 0 writes through the host preference");
    assert!(!session
        .core
        .controller
        .borrow()
        .session
        .zoom_wheel_reversed());
    let persisted = config
        .persisted
        .borrow()
        .last()
        .cloned()
        .expect("persisted");
    let document: serde_json::Value = serde_json::from_str(&persisted).expect("JSON");
    assert_eq!(document["zoomWheel"], serde_json::json!(false));
    assert_eq!(row_value(&session, "ZOOMWHEEL").as_deref(), Some("0"));
    assert_eq!(
        drawing(&session).revision(),
        before,
        "the drawing is untouched"
    );
}

#[test]
fn invalid_zoom_wheel_values_are_refused_without_writing() {
    let config = Rc::new(RecordingConfig {
        persisted: RefCell::new(Vec::new()),
    });
    let session = session_with_config(config.clone());
    for line in [
        "SETVAR ZOOMWHEEL 2",
        "SETVAR ZOOMWHEEL -1",
        "SETVAR ZOOMWHEEL 1.0",
        "SETVAR ZOOMWHEEL ON",
        "SETVAR ZOOMWHEEL 1 0",
        "SYSVDLG ZOOMWHEEL 2",
        "SYSVDLG ZOOMWHEEL ON",
    ] {
        let error = session.command(line).unwrap_err();
        assert!(error.contains("invalid_value"), "{line}: {error}");
        assert!(error.contains("ZOOMWHEEL"), "{line}: {error}");
    }
    assert!(
        config.persisted.borrow().is_empty(),
        "refusals write no preference"
    );
    assert!(!session
        .core
        .controller
        .borrow()
        .session
        .zoom_wheel_reversed());
}
