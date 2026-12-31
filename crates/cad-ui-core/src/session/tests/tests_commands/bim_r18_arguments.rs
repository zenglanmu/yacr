//! Round-20 BIM typed lines: `AREATAG <x> <y> <name...>`,
//! `SPACETAG <x> <y> <name...>`.

#![allow(unused_imports, unused_macros)]
use super::super::super::*;
use super::super::test_support::*;
use cad_app::{ArchCommand, AreaTagInput, CommandId, CommandPayload, SpaceTagInput};

use crate::session::commands::{
    AREATAG_SELECTOR, ARGUMENT_SELECTORS, COMMAND_TABLE, SPACETAG_SELECTOR,
};
use crate::session::drawing_arguments::{parse_area_tag_argument, parse_space_tag_argument};

fn architecture(payload: CommandPayload) -> ArchCommand {
    match payload {
        CommandPayload::Architecture(arch) => arch,
        _ => panic!("expected an architecture payload"),
    }
}

fn refusal(result: Result<CommandPayload, String>, context: &str) -> String {
    match result {
        Err(reason) => reason,
        Ok(_) => panic!("expected a refusal for {context}"),
    }
}

#[test]
fn round20_selectors_are_canonical_work_only_and_admitted_for_arguments() {
    for (selector, id) in [
        (AREATAG_SELECTOR, CommandId::AreaTag),
        (SPACETAG_SELECTOR, CommandId::SpaceTag),
    ] {
        assert_eq!(normalize_command(selector), Some(id), "{selector}");
        assert_eq!(
            canonical_command_name(selector),
            Some(selector),
            "{selector}"
        );
        assert!(id.requires_work_mode(), "{selector}: Work-only");
        assert!(
            ARGUMENT_SELECTORS.contains(&selector),
            "{selector}: selector is admitted for typed arguments"
        );
        assert_eq!(
            COMMAND_TABLE
                .iter()
                .filter(|(name, mapped)| *name == selector && *mapped == id)
                .count(),
            1,
            "{selector}: one command-table row"
        );
    }
    assert_eq!(AREATAG_SELECTOR, "AREATAG");
    assert_eq!(SPACETAG_SELECTOR, "SPACETAG");
    assert_eq!(
        &ARGUMENT_SELECTORS[ARGUMENT_SELECTORS.len() - 16..ARGUMENT_SELECTORS.len() - 14],
        &["AREATAG", "SPACETAG"][..]
    );
    assert_eq!(
        &ARGUMENT_SELECTORS[ARGUMENT_SELECTORS.len() - 14..ARGUMENT_SELECTORS.len() - 13],
        &["SCHEDULEREFRESH"][..]
    );
    assert_eq!(
        &ARGUMENT_SELECTORS[ARGUMENT_SELECTORS.len() - 13..ARGUMENT_SELECTORS.len() - 12],
        &["LEGENDREFRESH"][..]
    );
}

#[test]
fn round20_typed_lines_split_their_selector_and_preserve_the_argument() {
    assert_eq!(
        typed_command_argument("AREATAG 1 2 Kitchen & Dining"),
        Some(("AREATAG", "1 2 Kitchen & Dining"))
    );
    assert_eq!(
        typed_command_argument("areatag -1.5 +2.25 Open Office"),
        Some(("AREATAG", "-1.5 +2.25 Open Office"))
    );
    assert_eq!(
        typed_command_argument("SPACETAG 1 2 Room 101"),
        Some(("SPACETAG", "1 2 Room 101"))
    );
    assert_eq!(
        typed_command_argument("spacetag 0 0 Stair A"),
        Some(("SPACETAG", "0 0 Stair A"))
    );
    assert!(typed_command_argument("AREATAG").is_none());
    assert!(typed_command_argument("SPACETAG").is_none());
}

#[test]
fn area_tag_parser_builds_the_exact_payload_and_preserves_case() {
    for (argument, x, y, name) in [
        ("1 2 Kitchen", 1.0, 2.0, "Kitchen"),
        ("-1.5 +2.25 Open Office", -1.5, 2.25, "Open Office"),
        ("0 0 Kitchen & Dining", 0.0, 0.0, "Kitchen & Dining"),
        (
            "1000000 -1000000 Aa-9_2 Zone",
            1000000.0,
            -1000000.0,
            "Aa-9_2 Zone",
        ),
    ] {
        assert_eq!(
            architecture(
                parse_area_tag_argument(argument, &format!("AREATAG {argument}")).expect(argument)
            ),
            ArchCommand::AreaTag(AreaTagInput {
                x,
                y,
                name: name.to_string(),
            }),
            "{argument}"
        );
    }
    // The inner whitespace of the name collapses to single spaces.
    assert_eq!(
        architecture(parse_area_tag_argument("1 2 A   B", "AREATAG 1 2 A   B").expect("spaces")),
        ArchCommand::AreaTag(AreaTagInput {
            x: 1.0,
            y: 2.0,
            name: "A B".to_string(),
        })
    );
    // 64 characters is accepted; 65 is refused under the name marker.
    let max_name = "N".repeat(64);
    assert_eq!(
        architecture(
            parse_area_tag_argument(&format!("1 2 {max_name}"), "AREATAG max name")
                .expect("64 characters")
        ),
        ArchCommand::AreaTag(AreaTagInput {
            x: 1.0,
            y: 2.0,
            name: max_name,
        })
    );
    let long_name = "N".repeat(65);
    let reason = refusal(
        parse_area_tag_argument(&format!("1 2 {long_name}"), "AREATAG long name"),
        "65 characters",
    );
    assert!(reason.starts_with("areatag.name"), "{reason}");
}

#[test]
fn area_tag_parser_refuses_bad_token_counts_numbers_names_and_controls() {
    // Fewer than three tokens and non-decimal coordinates refuse the payload
    // marker before any payload exists.
    for argument in [
        "",
        "1",
        "1 2",
        "x 2 Kitchen",
        "1 y Kitchen",
        "1.2.3 2 Kitchen",
        "1e3 2 Kitchen",
        ".5 2 Kitchen",
        "NaN 2 Kitchen",
    ] {
        let reason = refusal(
            parse_area_tag_argument(argument, &format!("AREATAG {argument}")),
            argument,
        );
        assert!(
            reason.starts_with("areatag.payload"),
            "{argument:?}: {reason}"
        );
    }
    // A control character inside the name refuses the name marker.
    let control = "1 2 Room\u{0007}101";
    let reason = refusal(
        parse_area_tag_argument(control, &format!("AREATAG {control}")),
        control,
    );
    assert!(reason.starts_with("areatag.name"), "{reason}");
    let del = "1 2 Room\u{007f}101";
    let reason = refusal(parse_area_tag_argument(del, del), del);
    assert!(reason.starts_with("areatag.name"), "{reason}");
}

#[test]
fn space_tag_parser_builds_the_exact_payload_and_refuses_by_marker() {
    for (argument, x, y, name) in [
        ("1 2 Room 101", 1.0, 2.0, "Room 101"),
        ("-1.5 +2 Stair A", -1.5, 2.0, "Stair A"),
        ("0 0 Open Office", 0.0, 0.0, "Open Office"),
    ] {
        assert_eq!(
            architecture(
                parse_space_tag_argument(argument, &format!("SPACETAG {argument}"))
                    .expect(argument)
            ),
            ArchCommand::SpaceTag(SpaceTagInput {
                x,
                y,
                name: name.to_string(),
            }),
            "{argument}"
        );
    }
    let max_name = "S".repeat(64);
    assert_eq!(
        architecture(
            parse_space_tag_argument(&format!("1 2 {max_name}"), "SPACETAG max name")
                .expect("64 characters")
        ),
        ArchCommand::SpaceTag(SpaceTagInput {
            x: 1.0,
            y: 2.0,
            name: max_name,
        })
    );
    let long_name = "S".repeat(65);
    let reason = refusal(
        parse_space_tag_argument(&format!("1 2 {long_name}"), "SPACETAG long name"),
        "65 characters",
    );
    assert!(reason.starts_with("spacetag.name"), "{reason}");
    for argument in ["", "1", "1 2", "1 two Room", "1 2 Room\u{0007}"] {
        let reason = refusal(
            parse_space_tag_argument(argument, &format!("SPACETAG {argument}")),
            argument,
        );
        assert!(
            reason.starts_with("spacetag.payload") || reason.starts_with("spacetag.name"),
            "{argument:?}: {reason}"
        );
    }
}

#[test]
fn the_session_round20_argument_methods_route_their_typed_lines() {
    let session = session(Rc::new(FakeFiles {
        events: RefCell::new(Vec::new()),
    }));
    if let Err(error) = session.area_tag_argument("1 2 Kitchen", "AREATAG 1 2 Kitchen") {
        assert!(!error.starts_with("areatag."), "{error}");
    }
    if let Err(error) = session.space_tag_argument("1 2 Room 101", "SPACETAG 1 2 Room 101") {
        assert!(!error.starts_with("spacetag."), "{error}");
    }
    let error = session
        .area_tag_argument("1 2", "AREATAG 1 2")
        .expect_err("a missing name is refused");
    assert!(error.starts_with("areatag.payload"), "{error}");
    let error = session
        .space_tag_argument("1 x Room", "SPACETAG 1 x Room")
        .expect_err("a non-decimal y is refused");
    assert!(error.starts_with("spacetag.payload"), "{error}");
}
