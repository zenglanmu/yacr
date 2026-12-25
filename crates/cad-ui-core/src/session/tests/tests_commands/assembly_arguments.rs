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
use crate::session::assembly_arguments::parse_componentpattern_argument;
use cad_app::{ComponentPatternInput, ComponentPatternMode};
use cad_domain::Point3;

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

#[test]
fn the_component_pattern_selector_and_linear_grammar_are_real_and_work_only() {
    assert_eq!(
        normalize_command("COMPONENTPATTERN"),
        Some(CommandId::ComponentPattern)
    );
    assert_eq!(
        normalize_command("componentpattern"),
        Some(CommandId::ComponentPattern)
    );
    assert_eq!(
        canonical_command_name("COMPONENTPATTERN"),
        Some("COMPONENTPATTERN")
    );
    assert!(CommandId::ComponentPattern.requires_work_mode());
    assert!(ARGUMENT_SELECTORS.contains(&"COMPONENTPATTERN"));
    // The bare selector is not a typed line; it still normalizes and reaches
    // the host's payload refusal instead of turning into a guessed pattern.
    assert_eq!(typed_command_argument("COMPONENTPATTERN"), None);

    assert_eq!(
        parse_componentpattern_argument("LINEAR 3 10 0 0"),
        Ok(ComponentPatternInput {
            count: 3,
            mode: ComponentPatternMode::Linear {
                offset: Point3 {
                    x: 10.0,
                    y: 0.0,
                    z: 0.0
                },
            },
        })
    );
    assert_eq!(
        parse_componentpattern_argument("linear 64 -1.5 2.25 0.5"),
        Ok(ComponentPatternInput {
            count: 64,
            mode: ComponentPatternMode::Linear {
                offset: Point3 {
                    x: -1.5,
                    y: 2.25,
                    z: 0.5
                },
            },
        })
    );
    assert_eq!(
        parse_componentpattern_argument("CIRCULAR 4 90 0 0 0"),
        Ok(ComponentPatternInput {
            count: 4,
            mode: ComponentPatternMode::Circular {
                angle_deg: 90.0,
                center: Point3 {
                    x: 0.0,
                    y: 0.0,
                    z: 0.0
                },
            },
        })
    );
    assert_eq!(
        parse_componentpattern_argument("circular 64 -360 5 -4 2.5"),
        Ok(ComponentPatternInput {
            count: 64,
            mode: ComponentPatternMode::Circular {
                angle_deg: -360.0,
                center: Point3 {
                    x: 5.0,
                    y: -4.0,
                    z: 2.5
                },
            },
        })
    );
    for refused in [
        "",
        "LINEAR",
        "POLAR 3 10 0 0",
        "LINEAR 3 10 0",
        "LINEAR 3 10 0 0 0",
        "LINEAR 1 10 0 0",
        "LINEAR 65 10 0 0",
        "LINEAR 0 10 0 0",
        "LINEAR x 10 0 0",
        "LINEAR 3 NaN 0 0",
        "LINEAR 3 inf 0 0",
        "LINEAR 3 0 zero 0",
        "LINEAR 3 0 0 0",
        "CIRCULAR",
        "CIRCULAR 3 90 0 0",
        "CIRCULAR 3 90 0 0 0 0",
        "CIRCULAR 1 90 0 0 0",
        "CIRCULAR 65 90 0 0 0",
        "CIRCULAR x 90 0 0 0",
        "CIRCULAR 3 0 0 0 0",
        "CIRCULAR 3 360.1 0 0 0",
        "CIRCULAR 3 -360.1 0 0 0",
        "CIRCULAR 3 NaN 0 0 0",
        "CIRCULAR 3 90 NaN 0 0",
        "CIRCULAR 3 90 0 inf 0",
    ] {
        assert!(
            parse_componentpattern_argument(refused).is_err(),
            "{refused:?}"
        );
    }
}

#[test]
fn the_component_pattern_session_line_reaches_the_host_or_names_the_grammar_refusal() {
    let session = blank_session();
    // A well-formed line passes the session grammar and reaches the host's
    // selection gate on the blank demo document.
    let error = session
        .componentpattern_argument("LINEAR 3 10 0 0", "COMPONENTPATTERN LINEAR 3 10 0 0")
        .unwrap_err();
    assert!(
        error.contains("componentpattern.selection"),
        "the valid line reaches the host: {error}"
    );
    let error = session
        .componentpattern_argument("LINEAR 1 10 0 0", "COMPONENTPATTERN LINEAR 1 10 0 0")
        .unwrap_err();
    assert!(
        error.contains("componentpattern.count"),
        "the invalid count is named locally: {error}"
    );
    let error = session
        .componentpattern_argument("LINEAR 3 0 0 0", "COMPONENTPATTERN LINEAR 3 0 0 0")
        .unwrap_err();
    assert!(
        error.contains("componentpattern.offset"),
        "the zero offset is named locally: {error}"
    );

    // The circular form reaches the same host selection gate.
    let error = session
        .componentpattern_argument(
            "CIRCULAR 4 90 0 0 0",
            "COMPONENTPATTERN CIRCULAR 4 90 0 0 0",
        )
        .unwrap_err();
    assert!(
        error.contains("componentpattern.selection"),
        "the valid circular line reaches the host: {error}"
    );
    let error = session
        .componentpattern_argument("CIRCULAR 3 0 0 0 0", "COMPONENTPATTERN CIRCULAR 3 0 0 0 0")
        .unwrap_err();
    assert!(
        error.contains("componentpattern.angle"),
        "the zero angle is named locally: {error}"
    );
    let error = session
        .componentpattern_argument(
            "CIRCULAR 3 90 0 NaN 0",
            "COMPONENTPATTERN CIRCULAR 3 90 0 NaN 0",
        )
        .unwrap_err();
    assert!(
        error.contains("componentpattern.center"),
        "the non-finite center is named locally: {error}"
    );
}
