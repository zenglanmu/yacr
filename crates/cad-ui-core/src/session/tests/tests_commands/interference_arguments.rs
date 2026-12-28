//! The typed `INTERFERENCECHECK IGNOREHIDDEN` line: bare keeps the name-only
//! command, the typed form takes exactly one case-insensitive `IGNOREHIDDEN`
//! keyword and dispatches the hidden-filter payload. The hidden definition and
//! the filtered 2..=8 limit stay in the host (`interference.selection`).

use std::cell::RefCell;
use std::rc::Rc;

use super::super::super::*;
use super::super::test_support::*;
use crate::session::drawing_arguments::parse_interference_hidden_argument;
use cad_app::{CommandId, CommandPayload};

fn blank_session() -> CadSession {
    session(Rc::new(FakeFiles {
        events: RefCell::new(Vec::new()),
    }))
}

#[test]
fn interference_check_accepts_only_the_optional_ignorehidden_keyword() {
    assert_eq!(
        normalize_command("INTERFERENCECHECK"),
        Some(CommandId::InterferenceCheck)
    );
    assert_eq!(
        normalize_command("interferencecheck"),
        Some(CommandId::InterferenceCheck)
    );
    assert!(ARGUMENT_SELECTORS.contains(&"INTERFERENCECHECK"));
    // Bare INTERFERENCECHECK has no typed argument: it keeps the name-only path
    // and its legacy payload (None or ignore_hidden: false).
    assert_eq!(typed_command_argument("INTERFERENCECHECK"), None);
    assert_eq!(
        typed_command_argument("INTERFERENCECHECK IGNOREHIDDEN"),
        Some(("INTERFERENCECHECK", "IGNOREHIDDEN"))
    );
    assert_eq!(
        typed_command_argument("  interferencECHECK\tignorehidden "),
        Some(("INTERFERENCECHECK", "ignorehidden"))
    );
    for token in [
        "IGNOREHIDDEN",
        "ignorehidden",
        "IgnoreHidden",
        "  ignorehidden  ",
    ] {
        assert_eq!(
            parse_interference_hidden_argument(token),
            Ok(true),
            "{token:?}"
        );
    }
    for refused in [
        "",
        "X",
        "IGNOREHIDDEN X",
        "IGNOREHIDDEN IGNOREHIDDEN",
        "IGNOREHIDDENX",
        "SHOWHIDDEN",
    ] {
        let reason = parse_interference_hidden_argument(refused).expect_err(refused);
        assert!(
            reason.starts_with(
                "interference.argument: INTERFERENCECHECK takes an optional IGNOREHIDDEN keyword"
            ),
            "{refused:?}: {reason}"
        );
    }
    // The typed line carries the hidden flag in the payload.
    assert!(matches!(
        CommandPayload::InterferenceCheck {
            ignore_hidden: false
        },
        CommandPayload::InterferenceCheck {
            ignore_hidden: false
        }
    ));
    assert!(matches!(
        CommandPayload::InterferenceCheck {
            ignore_hidden: true
        },
        CommandPayload::InterferenceCheck {
            ignore_hidden: true
        }
    ));
}

#[test]
fn every_other_interference_argument_is_refused_before_dispatch() {
    let session = blank_session();
    for refused in [
        "INTERFERENCECHECK FOO",
        "INTERFERENCECHECK IGNOREHIDDEN X",
        "INTERFERENCECHECK IGNOREHIDDEN IGNOREHIDDEN",
        "INTERFERENCECHECK 1",
        "INTERFERENCECHECK ignorehidden extra",
    ] {
        let text = match session.command(refused) {
            Err(text) => text,
            Ok(()) => panic!("{refused} must be refused"),
        };
        assert!(
            text.starts_with(
                "interference.argument: INTERFERENCECHECK takes an optional IGNOREHIDDEN keyword"
            ),
            "{refused}: {text}"
        );
        assert!(
            text.ends_with(&format!("got {refused}")),
            "{refused}: {text}"
        );
    }
}

#[test]
fn interference_ignorehidden_reaches_the_host_handler() {
    let session = blank_session();
    for line in [
        "INTERFERENCECHECK IGNOREHIDDEN",
        "interferencECHECK ignorehidden",
    ] {
        let text = match session.command(line) {
            Err(text) => text,
            Ok(()) => panic!("no document should refuse {line}"),
        };
        assert!(!text.is_empty(), "{line}: {text}");
        assert!(
            !text.contains("interference.argument"),
            "the valid line must pass the session grammar: {line}: {text}"
        );
        assert!(
            !text.contains("interference.invalid_payload"),
            "the valid line must dispatch the typed payload: {line}: {text}"
        );
        assert!(!text.contains("unsupported CAD command"), "{line}: {text}");
    }
}
