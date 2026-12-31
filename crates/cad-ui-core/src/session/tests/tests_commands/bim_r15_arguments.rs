//! Round-16 BIM typed lines: `GLOBALPARAM ...`,
//! `SECTIONBOX <x1> <y1> <z1> <x2> <y2> <z2>`, `SCOPECROP <name...>` and
//! `ROOMTAG <x> <y> <name...>`.

#![allow(unused_imports, unused_macros)]
use super::super::super::*;
use super::super::test_support::*;
use cad_app::{
    ArchCommand, CommandId, CommandPayload, GlobalParamInput, RoomTagInput, ScopeCropInput,
    SectionBoxInput,
};

use crate::session::commands::{ARGUMENT_SELECTORS, COMMAND_TABLE};
use crate::session::drawing_arguments::{
    parse_global_param_argument, parse_room_tag_argument, parse_scope_crop_argument,
    parse_section_box_argument,
};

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

fn global_param(action: &str, name: Option<&str>, formula: Option<&str>) -> ArchCommand {
    ArchCommand::GlobalParam(GlobalParamInput {
        action: action.to_string(),
        name: name.map(str::to_string),
        formula: formula.map(str::to_string),
    })
}

#[test]
fn round16_selectors_are_canonical_and_admitted_for_arguments() {
    for (selector, id) in [
        ("GLOBALPARAM", CommandId::GlobalParam),
        ("SECTIONBOX", CommandId::SectionBox),
        ("SCOPECROP", CommandId::ScopeCrop),
        ("ROOMTAG", CommandId::RoomTag),
    ] {
        assert_eq!(normalize_command(selector), Some(id), "{selector}");
        assert_eq!(
            canonical_command_name(selector),
            Some(selector),
            "{selector}"
        );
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
    // The three round-16 writes are Work-only; SCOPECROP is view state only and
    // stays Viewer-legal like VIEWRANGE.
    assert!(CommandId::GlobalParam.requires_work_mode());
    assert!(CommandId::SectionBox.requires_work_mode());
    assert!(CommandId::RoomTag.requires_work_mode());
    assert!(!CommandId::ScopeCrop.requires_work_mode());
    let round16 = &ARGUMENT_SELECTORS[ARGUMENT_SELECTORS.len() - 26..ARGUMENT_SELECTORS.len() - 22];
    assert_eq!(
        round16,
        &["GLOBALPARAM", "SECTIONBOX", "SCOPECROP", "ROOMTAG"][..]
    );
    let round17 = &ARGUMENT_SELECTORS[ARGUMENT_SELECTORS.len() - 22..ARGUMENT_SELECTORS.len() - 20];
    assert_eq!(round17, &["KEYNOTELEADER", "SPOTELEVATION"][..]);
    let round18 = &ARGUMENT_SELECTORS[ARGUMENT_SELECTORS.len() - 20..ARGUMENT_SELECTORS.len() - 17];
    assert_eq!(round18, &["KEYNOTEKEY", "SETTYPE", "SPOTCOORDINATE"][..]);
    let round19 = &ARGUMENT_SELECTORS[ARGUMENT_SELECTORS.len() - 17..ARGUMENT_SELECTORS.len() - 16];
    assert_eq!(round19, &["DETAIL"][..]);
    let round20 = &ARGUMENT_SELECTORS[ARGUMENT_SELECTORS.len() - 16..ARGUMENT_SELECTORS.len() - 14];
    assert_eq!(round20, &["AREATAG", "SPACETAG"][..]);
    let round21 = &ARGUMENT_SELECTORS[ARGUMENT_SELECTORS.len() - 14..ARGUMENT_SELECTORS.len() - 13];
    assert_eq!(round21, &["SCHEDULEREFRESH"][..]);
    let round22 = &ARGUMENT_SELECTORS[ARGUMENT_SELECTORS.len() - 13..ARGUMENT_SELECTORS.len() - 12];
    assert_eq!(round22, &["LEGENDREFRESH"][..]);
}

#[test]
fn round16_typed_lines_split_their_selector_and_preserve_the_argument() {
    assert_eq!(
        typed_command_argument("GLOBALPARAM ADD Width 12.5"),
        Some(("GLOBALPARAM", "ADD Width 12.5"))
    );
    assert_eq!(
        typed_command_argument("globalparam list"),
        Some(("GLOBALPARAM", "list"))
    );
    assert_eq!(
        typed_command_argument("SECTIONBOX 1 2 3 4 5 6"),
        Some(("SECTIONBOX", "1 2 3 4 5 6"))
    );
    assert_eq!(
        typed_command_argument("sectionbox -1.5 +2 0 -3 +4 5.25"),
        Some(("SECTIONBOX", "-1.5 +2 0 -3 +4 5.25"))
    );
    assert_eq!(
        typed_command_argument("SCOPECROP Box A"),
        Some(("SCOPECROP", "Box A"))
    );
    assert_eq!(
        typed_command_argument("ROOMTAG 1 2 Room 101"),
        Some(("ROOMTAG", "1 2 Room 101"))
    );
    assert!(typed_command_argument("GLOBALPARAM").is_none());
    assert!(typed_command_argument("SECTIONBOX").is_none());
    assert!(typed_command_argument("SCOPECROP").is_none());
    assert!(typed_command_argument("ROOMTAG").is_none());
}

#[test]
fn global_param_parser_handles_actions_formulas_and_errors() {
    for (argument, expected) in [
        ("", global_param("LIST", None, None)),
        ("   ", global_param("LIST", None, None)),
        ("LIST", global_param("LIST", None, None)),
        ("list", global_param("LIST", None, None)),
        (
            "ADD Width 12.5",
            global_param("ADD", Some("Width"), Some("12.5")),
        ),
        (
            "add Area Width * Height",
            global_param("ADD", Some("Area"), Some("Width * Height")),
        ),
        (
            "ADD Total Width   +   Height",
            global_param("ADD", Some("Total"), Some("Width + Height")),
        ),
        (
            "SET Width 12.5",
            global_param("SET", Some("Width"), Some("12.5")),
        ),
        (
            "set Area Width * Height",
            global_param("SET", Some("Area"), Some("Width * Height")),
        ),
        ("DELETE Width", global_param("DELETE", Some("Width"), None)),
        ("delete Width", global_param("DELETE", Some("Width"), None)),
    ] {
        assert_eq!(
            architecture(
                parse_global_param_argument(argument, &format!("GLOBALPARAM {argument}"))
                    .expect(argument)
            ),
            expected,
            "{argument}"
        );
    }
    for (argument, code) in [
        ("BOGUS", "globalparam.action"),
        ("RENAME Width 1", "globalparam.action"),
        ("LIST Width", "globalparam.payload"),
        ("DELETE", "globalparam.payload"),
        ("DELETE Width extra", "globalparam.payload"),
        ("ADD Width", "globalparam.payload"),
        ("SET Width", "globalparam.payload"),
        ("ADD", "globalparam.payload"),
    ] {
        let reason = refusal(
            parse_global_param_argument(argument, &format!("GLOBALPARAM {argument}")),
            argument,
        );
        assert!(reason.starts_with(code), "{argument}: {reason}");
    }
}

#[test]
fn section_box_parser_takes_exactly_six_signed_decimals() {
    assert_eq!(
        architecture(
            parse_section_box_argument("1 2 3 4 5 6", "SECTIONBOX 1 2 3 4 5 6").expect("box")
        ),
        ArchCommand::SectionBox(SectionBoxInput {
            x1: 1.0,
            y1: 2.0,
            z1: 3.0,
            x2: 4.0,
            y2: 5.0,
            z2: 6.0,
        })
    );
    assert_eq!(
        architecture(
            parse_section_box_argument(
                " -1.5 +2 0 -3.25 +4.5 0.5 ",
                "SECTIONBOX -1.5 +2 0 -3.25 +4.5 0.5"
            )
            .expect("signed box")
        ),
        ArchCommand::SectionBox(SectionBoxInput {
            x1: -1.5,
            y1: 2.0,
            z1: 0.0,
            x2: -3.25,
            y2: 4.5,
            z2: 0.5,
        })
    );
    for argument in [
        "",
        "1 2 3",
        "1 2 3 4 5",
        "1 2 3 4 5 6 7",
        "1 2 x 4 5 6",
        "NaN 2 3 4 5 6",
    ] {
        let reason = refusal(
            parse_section_box_argument(argument, &format!("SECTIONBOX {argument}")),
            argument,
        );
        assert!(
            reason.starts_with("sectionbox.payload"),
            "{argument}: {reason}"
        );
    }
}

#[test]
fn scope_crop_parser_takes_the_trimmed_name_with_spaces_and_bounds_it() {
    for (argument, name) in [
        ("Box A", "Box A"),
        ("  Two  Spaces  ", "Two  Spaces"),
        ("Box_1-2.3", "Box_1-2.3"),
    ] {
        assert_eq!(
            architecture(
                parse_scope_crop_argument(argument, &format!("SCOPECROP {argument}"))
                    .expect(argument)
            ),
            ArchCommand::ScopeCrop(ScopeCropInput {
                name: name.to_string(),
            }),
            "{argument}"
        );
    }
    let long = "N".repeat(65);
    for argument in ["", "   ", long.as_str(), "Box\tA", "Box\u{0007}A"] {
        let reason = refusal(
            parse_scope_crop_argument(argument, &format!("SCOPECROP {argument}")),
            argument,
        );
        assert!(
            reason.starts_with("scopecrop.name"),
            "{argument:?}: {reason}"
        );
    }
}

#[test]
fn room_tag_parser_takes_two_decimals_and_a_spaced_name() {
    for (argument, x, y, name) in [
        ("1 2 Room 101", 1.0, 2.0, "Room 101"),
        ("-1.5 +2 Conference Room A", -1.5, 2.0, "Conference Room A"),
        ("0 0 Lobby", 0.0, 0.0, "Lobby"),
        ("  0.5   -0.5   Padded   Name  ", 0.5, -0.5, "Padded Name"),
        ("1 2 Room\t101", 1.0, 2.0, "Room 101"),
    ] {
        assert_eq!(
            architecture(
                parse_room_tag_argument(argument, &format!("ROOMTAG {argument}")).expect(argument)
            ),
            ArchCommand::RoomTag(RoomTagInput {
                x,
                y,
                name: name.to_string(),
            }),
            "{argument}"
        );
    }
    for argument in ["", "1", "1 2", "x 2 Room", "1 y Room", "NaN 2 Room"] {
        let reason = refusal(
            parse_room_tag_argument(argument, &format!("ROOMTAG {argument}")),
            argument,
        );
        assert!(
            reason.starts_with("roomtag.payload"),
            "{argument}: {reason}"
        );
    }
    let long = "R".repeat(65);
    let reason = refusal(
        parse_room_tag_argument(&long, &format!("ROOMTAG {long}")),
        &long,
    );
    assert!(reason.starts_with("roomtag.payload"), "{long:?}: {reason}");
    let long_named = format!("1 2 {long}");
    for argument in [long_named.as_str(), "1 2 Room\u{0007}101"] {
        let reason = refusal(
            parse_room_tag_argument(argument, &format!("ROOMTAG {argument}")),
            argument,
        );
        assert!(reason.starts_with("roomtag.name"), "{argument:?}: {reason}");
    }
}

#[test]
fn the_session_round16_argument_methods_route_their_typed_lines() {
    let session = session(Rc::new(FakeFiles {
        events: RefCell::new(Vec::new()),
    }));
    if let Err(error) = session.global_param_argument("LIST", "GLOBALPARAM LIST") {
        assert!(!error.starts_with("globalparam."), "{error}");
    }
    if let Err(error) = session.global_param_argument("", "GLOBALPARAM") {
        assert!(!error.starts_with("globalparam."), "{error}");
    }
    if let Err(error) = session.section_box_argument("1 2 3 4 5 6", "SECTIONBOX 1 2 3 4 5 6") {
        assert!(!error.starts_with("sectionbox."), "{error}");
    }
    if let Err(error) = session.scope_crop_argument("Box A", "SCOPECROP Box A") {
        assert!(!error.starts_with("scopecrop.name"), "{error}");
        assert!(!error.starts_with("scopecrop.payload"), "{error}");
    }
    if let Err(error) = session.room_tag_argument("1 2 Room 101", "ROOMTAG 1 2 Room 101") {
        assert!(!error.starts_with("roomtag."), "{error}");
    }
    // The bare GLOBALPARAM selector carries its typed LIST payload instead of
    // falling through to the payload-free command path.
    let _ = session.command("GLOBALPARAM");
    let error = session
        .global_param_argument("BOGUS", "GLOBALPARAM BOGUS")
        .expect_err("an unknown action is refused");
    assert!(error.starts_with("globalparam.action"), "{error}");
    let error = session
        .section_box_argument("1 2 3", "SECTIONBOX 1 2 3")
        .expect_err("three coordinates are refused");
    assert!(error.starts_with("sectionbox.payload"), "{error}");
    let error = session
        .scope_crop_argument("   ", "SCOPECROP")
        .expect_err("an empty name is refused");
    assert!(error.starts_with("scopecrop.name"), "{error}");
    let error = session
        .room_tag_argument("1 2", "ROOMTAG 1 2")
        .expect_err("a missing name is refused");
    assert!(error.starts_with("roomtag.payload"), "{error}");
}
