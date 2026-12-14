//! The typed `REPLACECOMPONENT <name>` line: the whole trimmed tail is the
//! block name (spaces included).
//!
//! These tests pin the session-side admission only: the tail is passed to the
//! host verbatim, while an empty/over-long/control-bearing name is refused by
//! name before any dispatch. Block resolution, the selection rules and the
//! transaction belong to `cad-app`.

use std::cell::RefCell;
use std::rc::Rc;

use super::super::super::*;
use super::super::test_support::*;

fn blank_session() -> CadSession {
    session(Rc::new(FakeFiles {
        events: RefCell::new(Vec::new()),
    }))
}

#[test]
fn the_selector_is_admitted_and_the_whole_tail_is_the_block_name() {
    assert_eq!(
        normalize_command("REPLACECOMPONENT"),
        Some(CommandId::ReplaceComponent)
    );
    assert_eq!(
        normalize_command("replacecomponent"),
        Some(CommandId::ReplaceComponent)
    );
    assert!(CommandId::ReplaceComponent.requires_work_mode());
    assert!(ARGUMENT_SELECTORS.contains(&"REPLACECOMPONENT"));
    // The selector takes an argument: the bare name is not a typed line.
    assert_eq!(typed_command_argument("REPLACECOMPONENT"), None);

    let session = blank_session();
    // A name with an internal space is accepted as one block name: the tail is
    // not split, so it reaches the host's selection gate (the blank demo has no
    // selection) instead of being refused as a malformed name.
    let error = session
        .replacecomponent_argument("Weldment Bracket", "REPLACECOMPONENT Weldment Bracket")
        .unwrap_err();
    assert!(
        error.contains("assembly.replace.selection"),
        "the whole tail passes name validation: {error}"
    );
    assert!(
        !error.contains("assembly.replace.name"),
        "a spaced name is not a malformed name: {error}"
    );
}

#[test]
fn an_empty_or_control_bearing_name_is_refused_by_name() {
    let session = blank_session();
    for (argument, text) in [
        ("", "REPLACECOMPONENT"),
        ("   ", "REPLACECOMPONENT    "),
        ("bad\nname", "REPLACECOMPONENT bad\nname"),
        ("bad\u{0}name", "REPLACECOMPONENT bad\u{0}name"),
    ] {
        let error = session
            .replacecomponent_argument(argument, text)
            .unwrap_err();
        assert!(
            error.contains("assembly.replace.name"),
            "{argument:?}: {error}"
        );
    }
    // The bound is UTF-8 bytes: 129 ASCII bytes is over the limit.
    let long = "x".repeat(129);
    let error = session
        .replacecomponent_argument(&long, &format!("REPLACECOMPONENT {long}"))
        .unwrap_err();
    assert!(error.contains("assembly.replace.name"), "{error}");
}
