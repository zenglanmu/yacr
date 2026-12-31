//! `VIEWBASE`/`VIEWPROJ` typed-argument grammar (Round 60).
//!
//! The session parser owns the direction/scale/HIDDEN syntax and refuses a bad
//! form with `viewbase.argument`/`viewbase.scale` or
//! `viewproj.argument`/`viewproj.scale` before dispatch. The host
//! (`cad-app::app_drawing_viewbase`) remains the authority for the selection,
//! sheet layout, exact-body, parent-view and budget refusals. `VIEWUPDATE` is
//! payload-free and is never an argument selector.

#![allow(unused_imports, unused_macros)]
use std::cell::RefCell;
use std::rc::Rc;

use super::super::super::*;
use super::super::test_support::*;
use cad_app::CommandId;

fn viewbase_session() -> CadSession {
    session(Rc::new(FakeFiles {
        events: RefCell::new(Vec::new()),
    }))
}

fn viewbase_parse(session: &CadSession, command: &str, argument: &str) -> Result<(), String> {
    let text = format!("{command} {argument}");
    if command == "VIEWBASE" {
        session.viewbase_argument(argument, &text)
    } else {
        session.viewproj_argument(argument, &text)
    }
}

#[test]
pub(crate) fn viewbase_and_viewproj_are_admitted_typed_argument_selectors() {
    assert!(ARGUMENT_SELECTORS.contains(&"VIEWBASE"));
    assert!(ARGUMENT_SELECTORS.contains(&"VIEWPROJ"));
    assert!(!ARGUMENT_SELECTORS.contains(&"VIEWUPDATE"));
    assert_eq!(
        normalize_command("VIEWBASE"),
        Some(CommandId::ViewBase),
        "VIEWBASE is a real command, not the named refusal it used to be"
    );
    assert_eq!(
        normalize_command("VIEWPROJ"),
        Some(CommandId::ViewProjection)
    );
    assert_eq!(normalize_command("VIEWUPDATE"), Some(CommandId::ViewUpdate));
    assert_eq!(canonical_command_name("VIEWBASE"), Some("VIEWBASE"));
    assert_eq!(command_name(CommandId::ViewBase), Some("VIEWBASE"));
    assert_eq!(command_name(CommandId::ViewProjection), Some("VIEWPROJ"));
    assert_eq!(command_name(CommandId::ViewUpdate), Some("VIEWUPDATE"));
    for command in ["VIEWBASE", "VIEWPROJ"] {
        assert_eq!(
            typed_command_argument(&format!("{command} FRONT")),
            Some((command, "FRONT"))
        );
        assert_eq!(
            typed_command_argument(&format!(
                "  {}\tTOP scale 2 hidden  ",
                command.to_ascii_lowercase()
            )),
            Some((command, "TOP scale 2 hidden"))
        );
        // A bare name is never split into an argument line.
        assert_eq!(typed_command_argument(command), None);
        assert!(!crate::session::commands::REFUSAL_TABLE
            .iter()
            .any(|(name, _)| *name == command));
    }
    assert_eq!(typed_command_argument("VIEWUPDATE"), None);
    assert_eq!(typed_command_argument("VIEWUPDATE FRONT"), None);
}

#[test]
pub(crate) fn viewbase_and_viewproj_accept_every_direction_scale_and_hidden() {
    let session = viewbase_session();
    for command in ["VIEWBASE", "VIEWPROJ"] {
        for argument in [
            "FRONT",
            "back",
            "LEFT",
            "RIGHT",
            "TOP",
            "BOTTOM",
            "ISO",
            "dimetric",
            "TRIMETRIC",
            "FRONT SCALE 2",
            "front scale 0.5 hidden",
            "HIDDEN top SCALE 1",
            "iso hidden",
            "BOTTOM SCALE 1000 HIDDEN",
            "TOP SCALE 0.25",
        ] {
            let error = viewbase_parse(&session, command, argument).unwrap_err();
            assert!(
                !error.contains(".argument") && !error.contains(".scale"),
                "{command} {argument}: parses as a typed argument: {error}"
            );
            assert!(
                error.contains("drawing.no_sheet") || error.contains("drawing.no_view"),
                "{command} {argument}: reaches the host's sheet gate: {error}"
            );
        }
    }
}

#[test]
pub(crate) fn viewbase_and_viewproj_refuse_bad_forms_by_name() {
    let session = viewbase_session();
    for (command, code) in [("VIEWBASE", "viewbase"), ("VIEWPROJ", "viewproj")] {
        for argument in [
            "SIDE",
            "STANDARD",
            "FRONT STANDARD",
            "FRONT ROTATE 30",
            "FRONT SCALE",
            "FRONT 2",
            "FRONT SCALE 2 EXTRA",
            "FRONT bogus 2",
            "FRONT SCALE 2 SCALE 3",
            "FRONT HIDDEN HIDDEN",
            "FRONT HIDDEN 2",
        ] {
            let error = viewbase_parse(&session, command, argument).unwrap_err();
            let expected = format!("{code}.argument");
            assert!(
                error.contains(&expected),
                "{command} {argument}: expected {expected}, got {error}"
            );
        }
        for (argument, expected) in [
            ("FRONT SCALE 0", "viewbase.scale"),
            ("FRONT SCALE -1", "viewbase.scale"),
            ("FRONT SCALE NaN", "viewbase.scale"),
            ("FRONT SCALE inf", "viewbase.scale"),
            ("FRONT SCALE 1000.5", "viewbase.scale"),
            ("FRONT SCALE abc", "viewbase.scale"),
            ("ISO SCALE 0", "viewbase.scale"),
        ] {
            let error = viewbase_parse(&session, command, argument).unwrap_err();
            assert!(
                error.contains(expected),
                "{command} {argument}: expected {expected}, got {error}"
            );
        }
    }
}
