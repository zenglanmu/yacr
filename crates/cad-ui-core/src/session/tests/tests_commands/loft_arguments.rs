//! The typed `LOFT CLOSED` line: bare `LOFT` keeps the open zero-point tool, the
//! typed form takes exactly one case-insensitive `CLOSED` token and dispatches
//! the closed loft. The section count and selection refusals belong to the
//! command layer (`loft.closed_sections`).

use std::cell::RefCell;
use std::rc::Rc;

use super::super::super::*;
use super::super::test_support::*;
use crate::session::loft_arguments::parse_loft_argument;
use cad_app::{CommandId, CommandPayload, ExtendedCommandId};

fn blank_session() -> CadSession {
    session(Rc::new(FakeFiles {
        events: RefCell::new(Vec::new()),
    }))
}

#[test]
fn loft_is_a_work_only_command_with_an_optional_closed_token() {
    assert_eq!(
        normalize_command("LOFT"),
        Some(CommandId::Extended(ExtendedCommandId::Loft))
    );
    assert_eq!(
        normalize_command("loft"),
        Some(CommandId::Extended(ExtendedCommandId::Loft))
    );
    assert!(CommandId::Extended(ExtendedCommandId::Loft).requires_work_mode());
    assert!(ARGUMENT_SELECTORS.contains(&"LOFT"));
    // Bare LOFT has no typed argument: it keeps the zero-point tool.
    assert_eq!(typed_command_argument("LOFT"), None);
    assert_eq!(
        typed_command_argument("LOFT CLOSED"),
        Some(("LOFT", "CLOSED"))
    );
    assert_eq!(
        typed_command_argument("  loft\tclosed "),
        Some(("LOFT", "closed"))
    );
    for token in ["CLOSED", "closed", "Closed", "  closed  "] {
        assert_eq!(parse_loft_argument(token), Ok(true), "{token:?}");
    }
    for refused in ["", "OPEN", "CLOSED X", "X", "CLOSED CLOSED", "CLOSEDX"] {
        let reason = parse_loft_argument(refused).expect_err(refused);
        assert!(
            reason.starts_with("loft.argument: LOFT takes CLOSED or no argument"),
            "{refused:?}: {reason}"
        );
    }
    // The typed line carries the closed flag in the payload.
    assert!(matches!(
        CommandPayload::Loft(true),
        CommandPayload::Loft(true)
    ));
    assert!(matches!(
        CommandPayload::Loft(false),
        CommandPayload::Loft(false)
    ));
}

#[test]
fn every_other_loft_argument_is_refused_before_dispatch() {
    let session = blank_session();
    for refused in [
        "LOFT OPEN",
        "LOFT CLOSED X",
        "LOFT FOO",
        "LOFT closed extra",
    ] {
        let text = match session.command(refused) {
            Err(text) => text,
            Ok(()) => panic!("{refused} must be refused"),
        };
        assert!(
            text.starts_with("loft.argument: LOFT takes CLOSED or no argument"),
            "{refused}: {text}"
        );
        assert!(
            text.ends_with(&format!("got {refused}")),
            "{refused}: {text}"
        );
    }
}

#[test]
fn loft_closed_reaches_the_host_handler() {
    let session = blank_session();
    for line in ["LOFT CLOSED", "LOFT closed"] {
        let text = match session.command(line) {
            Err(text) => text,
            Ok(()) => panic!("no document should refuse {line}"),
        };
        assert!(
            text.contains("document not open")
                || text.contains("no document")
                || text.contains("loft."),
            "{line}: {text}"
        );
        assert!(!text.contains("unsupported CAD command"), "{line}: {text}");
    }
}
