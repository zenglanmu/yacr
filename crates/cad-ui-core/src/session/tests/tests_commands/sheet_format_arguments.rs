//! Typed `MAKEDRAWING [<format>]` / `NEWSHEET [<format>]` lines: admission,
//! grammar and the stable refusal code. The host owns sheet creation, the drawn
//! frame and the payload refusal (`drawing.sheet_payload`).

use std::cell::RefCell;
use std::rc::Rc;

use super::super::super::*;
use super::super::test_support::*;
use cad_app::{CommandId, SheetFormat};

use crate::session::drawing_arguments::parse_sheet_format_argument;

fn blank_session() -> CadSession {
    session(Rc::new(FakeFiles {
        events: RefCell::new(Vec::new()),
    }))
}

#[test]
fn sheet_format_is_an_optional_argument_on_both_sheet_commands() {
    assert_eq!(
        normalize_command("MAKEDRAWING"),
        Some(CommandId::MakeDrawing)
    );
    assert_eq!(normalize_command("NEWSHEET"), Some(CommandId::NewSheet));
    assert!(ARGUMENT_SELECTORS.contains(&"MAKEDRAWING"));
    assert!(ARGUMENT_SELECTORS.contains(&"NEWSHEET"));
    assert_eq!(
        typed_command_argument("MAKEDRAWING A4"),
        Some(("MAKEDRAWING", "A4"))
    );
    assert_eq!(
        typed_command_argument("newsheet a3"),
        Some(("NEWSHEET", "a3"))
    );
    // A bare line stays name-only and never reaches the argument parser.
    assert_eq!(typed_command_argument("MAKEDRAWING"), None);
    assert_eq!(typed_command_argument("NEWSHEET"), None);

    for (token, expected) in [
        ("A4", SheetFormat::A4),
        ("a4", SheetFormat::A4),
        ("A3", SheetFormat::A3),
        ("a2", SheetFormat::A2),
        ("A1", SheetFormat::A1),
        ("a0", SheetFormat::A0),
        (" A3 ", SheetFormat::A3),
    ] {
        for selector in ["MAKEDRAWING", "NEWSHEET"] {
            let text = format!("{selector} {token}");
            assert_eq!(
                parse_sheet_format_argument(selector, token, &text),
                Ok(expected),
                "{text}"
            );
        }
    }
}

#[test]
fn sheet_format_refusals_name_the_optional_formats() {
    let session = blank_session();
    for selector in ["MAKEDRAWING", "NEWSHEET"] {
        for argument in ["A5", "A4 X", "", "A", "A40", "A4,A3"] {
            let text = format!("{selector} {argument}");
            let error = match parse_sheet_format_argument(selector, argument, &text) {
                Ok(_) => panic!("{text} must be refused"),
                Err(reason) => reason,
            };
            assert!(
                error.starts_with("drawing.sheet_format:"),
                "unexpected code: {error}"
            );
            assert!(
                error.contains(&format!(
                    "{selector} takes an optional sheet format A4, A3, A2, A1 or A0;"
                )),
                "{error}"
            );
            assert!(error.ends_with(&format!("got {text}")), "{error}");
        }
        // The session path records the same refusal before any dispatch.
        let error = session
            .sheet_format_argument(
                selector,
                if selector == "MAKEDRAWING" {
                    CommandId::MakeDrawing
                } else {
                    CommandId::NewSheet
                },
                "A9",
                &format!("{selector} A9"),
            )
            .expect_err("A9 must be refused");
        assert!(error.starts_with("drawing.sheet_format:"), "{error}");
    }
}

#[test]
fn sheet_format_accepts_a_format_without_a_parse_refusal() {
    let session = blank_session();
    for (selector, id) in [
        ("MAKEDRAWING", CommandId::MakeDrawing),
        ("NEWSHEET", CommandId::NewSheet),
    ] {
        let result = session.sheet_format_argument(selector, id, "A2", &format!("{selector} A2"));
        if let Err(error) = result {
            assert!(
                !error.contains("drawing.sheet_format")
                    && !error.contains("unsupported CAD command"),
                "{selector} A2 was refused before dispatch: {error}"
            );
        }
    }
}
