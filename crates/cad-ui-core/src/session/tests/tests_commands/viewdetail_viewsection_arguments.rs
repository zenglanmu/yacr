//! `VIEWDETAIL`/`VIEWSECTION` typed-argument grammar (Round 61).
//!
//! The session parser owns the coordinate/radius/cut-line/ANGLE/SCALE/HIDDEN
//! syntax and refuses a bad form with `viewdetail.*` / `viewsection.*` before
//! dispatch. The host (`cad-app::app_drawing_viewbase::derived`) remains the
//! authority for the parent-view lookup, radius/cut-line range, the
//! empty/budget refusals and the layer allocation.

#![allow(unused_imports, unused_macros)]
use std::cell::RefCell;
use std::rc::Rc;

use super::super::super::*;
use super::super::test_support::*;
use cad_app::CommandId;

fn view_session() -> CadSession {
    session(Rc::new(FakeFiles {
        events: RefCell::new(Vec::new()),
    }))
}

fn view_parse(session: &CadSession, command: &str, argument: &str) -> Result<(), String> {
    let text = format!("{command} {argument}");
    match command {
        "VIEWDETAIL" => session.viewdetail_argument(argument, &text),
        _ => session.viewsection_argument(argument, &text),
    }
}

#[test]
pub(crate) fn viewdetail_and_viewsection_are_admitted_typed_argument_selectors() {
    assert!(ARGUMENT_SELECTORS.contains(&"VIEWDETAIL"));
    assert!(ARGUMENT_SELECTORS.contains(&"VIEWSECTION"));
    assert_eq!(
        normalize_command("VIEWDETAIL"),
        Some(CommandId::ViewDetail),
        "VIEWDETAIL is a real command, not the named refusal it used to be"
    );
    assert_eq!(
        normalize_command("VIEWSECTION"),
        Some(CommandId::ViewSection)
    );
    assert_eq!(canonical_command_name("VIEWDETAIL"), Some("VIEWDETAIL"));
    assert_eq!(canonical_command_name("VIEWSECTION"), Some("VIEWSECTION"));
    assert_eq!(command_name(CommandId::ViewDetail), Some("VIEWDETAIL"));
    assert_eq!(command_name(CommandId::ViewSection), Some("VIEWSECTION"));
    for command in ["VIEWDETAIL", "VIEWSECTION"] {
        assert!(
            !crate::session::commands::REFUSAL_TABLE
                .iter()
                .any(|(name, _)| *name == command),
            "{command} graduated out of the refusal table"
        );
    }
    assert_eq!(
        typed_command_argument("VIEWDETAIL 0 0 5"),
        Some(("VIEWDETAIL", "0 0 5"))
    );
    assert_eq!(
        typed_command_argument("  viewsection 0 0 10 0 scale 2  "),
        Some(("VIEWSECTION", "0 0 10 0 scale 2"))
    );
    assert_eq!(typed_command_argument("VIEWDETAIL"), None);
    assert_eq!(typed_command_argument("VIEWSECTION"), None);
}

#[test]
pub(crate) fn viewdetail_accepts_coordinates_scale_and_hidden_in_any_order() {
    let session = view_session();
    for argument in [
        "0 0 5",
        "-2.5 3.25 1.5",
        "0 0 5 SCALE 2",
        "0 0 5 scale 0.5 hidden",
        "1 2 3 HIDDEN SCALE 1",
        "0 0 10000 HIDDEN",
        "0 0 5 HIDDEN SCALE 1000",
    ] {
        let error = view_parse(&session, "VIEWDETAIL", argument).unwrap_err();
        assert!(
            !error.contains(".argument") && !error.contains(".scale"),
            "VIEWDETAIL {argument}: parses as a typed argument: {error}"
        );
        assert!(
            error.contains("drawing.no_sheet") || error.contains("drawing.no_view"),
            "VIEWDETAIL {argument}: reaches the host's sheet gate: {error}"
        );
    }
}

#[test]
pub(crate) fn viewdetail_refuses_bad_forms_by_name() {
    let session = view_session();
    for argument in [
        "",
        "0 0",
        "0 0 5 EXTRA",
        "0 0 5 2",
        "0 0 five",
        "0 0 5 SCALE",
        "0 0 5 SCALE 2 SCALE 3",
        "0 0 5 HIDDEN HIDDEN",
        "0 0 5 HIDDEN 2",
        "0 0 5 ROTATE 30",
        "0 0 5 nan",
        "0 0 5 inf",
    ] {
        let error = view_parse(&session, "VIEWDETAIL", argument).unwrap_err();
        let expected = "viewdetail.argument";
        assert!(
            error.contains(expected),
            "VIEWDETAIL {argument:?}: expected {expected}, got {error}"
        );
    }
    for argument in [
        "0 0 5 SCALE 0",
        "0 0 5 SCALE -1",
        "0 0 5 SCALE NaN",
        "0 0 5 SCALE inf",
        "0 0 5 SCALE 1000.5",
        "0 0 5 SCALE abc",
    ] {
        let expected = "viewdetail.scale";
        let error = view_parse(&session, "VIEWDETAIL", argument).unwrap_err();
        assert!(
            error.contains(expected),
            "VIEWDETAIL {argument:?}: expected {expected}, got {error}"
        );
    }
}

#[test]
pub(crate) fn viewsection_accepts_cut_line_angle_scale_and_hidden_in_any_order() {
    let session = view_session();
    for argument in [
        "0 0 10 0",
        "-2.5 3.25 1.5 7",
        "0 0 10 0 ANGLE 30",
        "0 0 10 0 angle -45 scale 2 hidden",
        "0 0 10 0 HIDDEN ANGLE 720 SCALE 0.5",
        "0 0 10 0 SCALE 1000 HIDDEN",
        "0 0 10 0 ANGLE 0",
    ] {
        let error = view_parse(&session, "VIEWSECTION", argument).unwrap_err();
        assert!(
            !error.contains(".argument") && !error.contains(".scale") && !error.contains(".angle"),
            "VIEWSECTION {argument}: parses as a typed argument: {error}"
        );
        assert!(
            error.contains("drawing.no_sheet") || error.contains("drawing.no_view"),
            "VIEWSECTION {argument}: reaches the host's sheet gate: {error}"
        );
    }
}

#[test]
pub(crate) fn viewsection_refuses_bad_forms_by_name() {
    let session = view_session();
    for argument in [
        "",
        "0 0 10",
        "0 0 10 0 EXTRA",
        "0 0 10 0 5",
        "0 0 10 zero",
        "0 0 10 0 ANGLE",
        "0 0 10 0 ANGLE 30 ANGLE 40",
        "0 0 10 0 SCALE 2 SCALE 3",
        "0 0 10 0 HIDDEN HIDDEN",
        "0 0 10 0 HIDDEN 2",
        "0 0 10 0 PATTERN ANSI31",
        "0 0 10 0 nan",
    ] {
        let error = view_parse(&session, "VIEWSECTION", argument).unwrap_err();
        let expected = "viewsection.argument";
        assert!(
            error.contains(expected),
            "VIEWSECTION {argument:?}: expected {expected}, got {error}"
        );
    }
    for argument in [
        "0 0 10 0 SCALE 0",
        "0 0 10 0 SCALE -1",
        "0 0 10 0 SCALE NaN",
        "0 0 10 0 SCALE inf",
        "0 0 10 0 SCALE 1000.5",
        "0 0 10 0 SCALE abc",
    ] {
        let expected = "viewsection.scale";
        let error = view_parse(&session, "VIEWSECTION", argument).unwrap_err();
        assert!(
            error.contains(expected),
            "VIEWSECTION {argument:?}: expected {expected}, got {error}"
        );
    }
    for argument in [
        "0 0 10 0 ANGLE NaN",
        "0 0 10 0 ANGLE inf",
        "0 0 10 0 ANGLE abc",
    ] {
        let expected = "viewsection.angle";
        let error = view_parse(&session, "VIEWSECTION", argument).unwrap_err();
        assert!(
            error.contains(expected),
            "VIEWSECTION {argument:?}: expected {expected}, got {error}"
        );
    }
}
