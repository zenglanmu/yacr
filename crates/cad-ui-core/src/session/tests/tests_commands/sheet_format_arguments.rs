//! Typed `MAKEDRAWING [<format>]` / `NEWSHEET [<format>]` lines: admission,
//! grammar and the stable refusal code. The host owns sheet creation, the drawn
//! frame and the payload refusal (`drawing.sheet_payload`).

use std::cell::RefCell;
use std::rc::Rc;

use super::super::super::*;
use super::super::test_support::*;
use cad_app::{CommandId, SheetFormat};

use crate::session::drawing_arguments::{
    parse_required_sheet_format_argument, parse_sheet_format_argument,
};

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
        ("ANSI_A", SheetFormat::AnsiA),
        ("ansi_b", SheetFormat::AnsiB),
        ("ANSI_C", SheetFormat::AnsiC),
        ("ansi_d", SheetFormat::AnsiD),
        (" ANSI_E ", SheetFormat::AnsiE),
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
        for argument in [
            "A5",
            "A4 X",
            "",
            "A",
            "A40",
            "A4,A3",
            "A3 ALL",
            "ALL",
            "ANSI",
            "ANSI_F",
            "ANSI A",
            "ANSI_",
            "ANSI_AA",
            "ansi_a ansi_b",
        ] {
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

#[test]
fn sheetformat_requires_a_sheet_format_token_with_an_optional_all_keyword() {
    assert_eq!(
        normalize_command("SHEETFORMAT"),
        Some(CommandId::SheetFormat)
    );
    assert!(ARGUMENT_SELECTORS.contains(&"SHEETFORMAT"));
    assert_eq!(
        typed_command_argument("SHEETFORMAT A3"),
        Some(("SHEETFORMAT", "A3"))
    );
    assert_eq!(
        typed_command_argument("sheetformat a0"),
        Some(("SHEETFORMAT", "a0"))
    );
    assert_eq!(
        typed_command_argument("SHEETFORMAT A3 ALL"),
        Some(("SHEETFORMAT", "A3 ALL"))
    );
    assert_eq!(
        typed_command_argument("sheetformat a2 all"),
        Some(("SHEETFORMAT", "a2 all"))
    );
    // A bare line stays name-only and never reaches the argument parser; the
    // host refuses the missing format payload (`drawing.sheet_format_payload`).
    assert_eq!(typed_command_argument("SHEETFORMAT"), None);

    for (token, expected) in [
        ("A4", SheetFormat::A4),
        ("a4", SheetFormat::A4),
        ("A3", SheetFormat::A3),
        ("a2", SheetFormat::A2),
        ("A1", SheetFormat::A1),
        ("a0", SheetFormat::A0),
        (" A3 ", SheetFormat::A3),
        ("ANSI_A", SheetFormat::AnsiA),
        ("ansi_b", SheetFormat::AnsiB),
        ("ANSI_C", SheetFormat::AnsiC),
        ("ansi_d", SheetFormat::AnsiD),
        (" ANSI_E ", SheetFormat::AnsiE),
    ] {
        let text = format!("SHEETFORMAT {token}");
        assert_eq!(
            parse_required_sheet_format_argument("SHEETFORMAT", token, &text),
            Ok((expected, false)),
            "{text}"
        );
    }
    for (token, expected) in [
        ("A4 ALL", SheetFormat::A4),
        ("a3 all", SheetFormat::A3),
        ("A3 All", SheetFormat::A3),
        (" A2  aLl ", SheetFormat::A2),
        ("A1 ALL", SheetFormat::A1),
        ("a0 all", SheetFormat::A0),
        ("ANSI_A ALL", SheetFormat::AnsiA),
        ("ansi_b all", SheetFormat::AnsiB),
        ("ANSI_C All", SheetFormat::AnsiC),
        ("ansi_d ALL", SheetFormat::AnsiD),
        (" ANSI_E  all ", SheetFormat::AnsiE),
    ] {
        let text = format!("SHEETFORMAT {token}");
        assert_eq!(
            parse_required_sheet_format_argument("SHEETFORMAT", token, &text),
            Ok((expected, true)),
            "{text}"
        );
    }
    for argument in [
        "",
        "A5",
        "A4 X",
        "A",
        "A40",
        "A4,A3",
        "a4 a3",
        "ALL",
        "A3 FOO",
        "A3 ALL X",
        "A3 ALL ALL",
        "ALL A3",
        "A4 ALLX",
        "ANSI",
        "ANSI_F",
        "ANSI_F ALL",
        "ANSI A",
        "ANSI A ALL",
        "ANSI_",
        "ANSI_AA",
        "ANSI_A ALL X",
        "ANSI_A ALL ALL",
    ] {
        let text = if argument.is_empty() {
            "SHEETFORMAT".to_string()
        } else {
            format!("SHEETFORMAT {argument}")
        };
        let error = match parse_required_sheet_format_argument("SHEETFORMAT", argument, &text) {
            Ok(_) => panic!("{text} must be refused"),
            Err(reason) => reason,
        };
        assert!(
            error.starts_with("drawing.sheet_format:"),
            "unexpected code: {error}"
        );
        assert!(
            error.contains("SHEETFORMAT takes a sheet format A4, A3, A2, A1 or A0 [ALL];"),
            "{error}"
        );
        assert!(
            !error.contains("optional"),
            "SHEETFORMAT's format is required: {error}"
        );
        assert!(error.ends_with(&format!("got {text}")), "{error}");
    }
}

#[test]
fn sheetformat_session_argument_dispatches_the_required_format() {
    let session = blank_session();
    for token in [
        "A4",
        "a3",
        "A2",
        "A1",
        "a0",
        "A2 ALL",
        "a3 all",
        " A1  ALL ",
        "ANSI_A",
        "ansi_b",
        "ANSI_C ALL",
        "ansi_e all",
        " ANSI_D  ALL ",
    ] {
        let text = format!("SHEETFORMAT {token}");
        if let Err(error) = session.required_sheet_format_argument(
            "SHEETFORMAT",
            CommandId::SheetFormat,
            token,
            &text,
        ) {
            assert!(
                !error.contains("drawing.sheet_format")
                    && !error.contains("unsupported CAD command"),
                "{text} was refused before dispatch: {error}"
            );
        }
    }
    let error = session
        .required_sheet_format_argument(
            "SHEETFORMAT",
            CommandId::SheetFormat,
            "A9",
            "SHEETFORMAT A9",
        )
        .expect_err("A9 must be refused");
    assert!(error.starts_with("drawing.sheet_format:"), "{error}");
    for argument in [
        "A9 ALL",
        "A3 FOO",
        "ALL",
        "A3 ALL X",
        "ANSI_F",
        "ANSI_F ALL",
        "ANSI",
        "ANSI A",
        "ANSI A ALL",
        "ANSI_",
        "ANSI_AA",
    ] {
        let text = format!("SHEETFORMAT {argument}");
        let error = match session.required_sheet_format_argument(
            "SHEETFORMAT",
            CommandId::SheetFormat,
            argument,
            &text,
        ) {
            Ok(()) => panic!("{text} must be refused"),
            Err(reason) => reason,
        };
        assert!(error.starts_with("drawing.sheet_format:"), "{error}");
    }
}

#[test]
fn invalid_ansi_tokens_are_refused_before_dispatch_and_leave_the_sheet_unchanged() {
    let session = blank_session();
    session
        .command("MAKEDRAWING")
        .expect("MAKEDRAWING creates the first standard A4 sheet");
    assert_eq!(
        session.snapshot(None, None, 0).sheet_format.as_deref(),
        Some("A4")
    );
    for argument in [
        "ANSI_F",
        "ANSI_F ALL",
        "ANSI",
        "ANSI A",
        "ANSI A ALL",
        "ANSI_",
        "ANSI_AA",
    ] {
        let text = format!("SHEETFORMAT {argument}");
        let error = session
            .required_sheet_format_argument(
                "SHEETFORMAT",
                CommandId::SheetFormat,
                argument,
                &text,
            )
            .expect_err("invalid ANSI token is refused");
        assert!(error.starts_with("drawing.sheet_format:"), "{error}");
    }
    for argument in ["ANSI_F", "ANSI", "ANSI A"] {
        let text = format!("MAKEDRAWING {argument}");
        let error = session
            .sheet_format_argument("MAKEDRAWING", CommandId::MakeDrawing, argument, &text)
            .expect_err("invalid ANSI token is refused");
        assert!(error.starts_with("drawing.sheet_format:"), "{error}");
    }
    assert_eq!(
        session.snapshot(None, None, 0).sheet_format.as_deref(),
        Some("A4"),
        "the refused lines never migrated the sheet"
    );
}
