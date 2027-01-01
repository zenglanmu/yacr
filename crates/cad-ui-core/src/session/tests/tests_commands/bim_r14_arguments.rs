//! Round-15 BIM typed lines: `VIEWFILTER ...`, `ROOMSEPARATOR <x1> <y1> <x2>
//! <y2>`, `AREABOUNDARY <x1> <y1> <x2> <y2>`, `PROPERTYLINE <x> <y> <width>
//! <height>` and `KEYNOTE <x> <y> <key>`.

#![allow(unused_imports, unused_macros)]
use super::super::super::*;
use super::super::test_support::*;
use cad_app::{
    ArchCommand, CommandId, CommandPayload, KeynoteInput, LineInput, RectInput, ViewFilterInput,
};

use crate::session::commands::{ARGUMENT_SELECTORS, COMMAND_TABLE};
use crate::session::drawing_arguments::{
    parse_area_boundary_argument, parse_keynote_argument, parse_property_line_argument,
    parse_room_separator_argument, parse_view_filter_argument,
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

fn view_filter(action: &str, name: Option<&str>, category: Option<&str>) -> ArchCommand {
    ArchCommand::ViewFilter(ViewFilterInput {
        action: action.to_string(),
        name: name.map(str::to_string),
        category: category.map(str::to_string),
        parameter: None,
        value: None,
    })
}

fn view_filter_param(
    action: &str,
    name: Option<&str>,
    category: Option<&str>,
    parameter: Option<&str>,
    value: Option<&str>,
) -> ArchCommand {
    ArchCommand::ViewFilter(ViewFilterInput {
        action: action.to_string(),
        name: name.map(str::to_string),
        category: category.map(str::to_string),
        parameter: parameter.map(str::to_string),
        value: value.map(str::to_string),
    })
}

#[test]
fn round15_selectors_are_canonical_work_only_and_admitted_for_arguments() {
    for (selector, id) in [
        ("VIEWFILTER", CommandId::ViewFilter),
        ("ROOMSEPARATOR", CommandId::RoomSeparator),
        ("AREABOUNDARY", CommandId::AreaBoundary),
        ("PROPERTYLINE", CommandId::PropertyLine),
        ("KEYNOTE", CommandId::Keynote),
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
    let round15 = &ARGUMENT_SELECTORS[ARGUMENT_SELECTORS.len() - 31..ARGUMENT_SELECTORS.len() - 26];
    assert_eq!(
        round15,
        &[
            "VIEWFILTER",
            "ROOMSEPARATOR",
            "AREABOUNDARY",
            "PROPERTYLINE",
            "KEYNOTE"
        ][..]
    );
    let round16 = &ARGUMENT_SELECTORS[ARGUMENT_SELECTORS.len() - 26..ARGUMENT_SELECTORS.len() - 22];
    assert_eq!(
        round16,
        &["GLOBALPARAM", "SECTIONBOX", "SCOPECROP", "ROOMTAG"][..]
    );
}

#[test]
fn round15_typed_lines_split_their_selector_and_preserve_the_argument() {
    assert_eq!(
        typed_command_argument("VIEWFILTER ADD Door Plan wall"),
        Some(("VIEWFILTER", "ADD Door Plan wall"))
    );
    assert_eq!(
        typed_command_argument("viewfilter list"),
        Some(("VIEWFILTER", "list"))
    );
    assert_eq!(
        typed_command_argument("ROOMSEPARATOR 1 2 3 4"),
        Some(("ROOMSEPARATOR", "1 2 3 4"))
    );
    assert_eq!(
        typed_command_argument("areaboundary -1.5 +2 0.25 4"),
        Some(("AREABOUNDARY", "-1.5 +2 0.25 4"))
    );
    assert_eq!(
        typed_command_argument("PROPERTYLINE 1 2 3 4"),
        Some(("PROPERTYLINE", "1 2 3 4"))
    );
    assert_eq!(
        typed_command_argument("KEYNOTE 1 2 A1"),
        Some(("KEYNOTE", "1 2 A1"))
    );
    assert!(typed_command_argument("VIEWFILTER").is_none());
    assert!(typed_command_argument("ROOMSEPARATOR").is_none());
    assert!(typed_command_argument("AREABOUNDARY").is_none());
    assert!(typed_command_argument("PROPERTYLINE").is_none());
    assert!(typed_command_argument("KEYNOTE").is_none());
}

#[test]
fn view_filter_parser_handles_actions_names_with_spaces_and_bare_list() {
    assert_eq!(
        architecture(parse_view_filter_argument("", "VIEWFILTER").expect("bare VIEWFILTER")),
        view_filter("LIST", None, None)
    );
    assert_eq!(
        architecture(parse_view_filter_argument("   ", "VIEWFILTER").expect("blank argument")),
        view_filter("LIST", None, None)
    );
    assert_eq!(
        architecture(parse_view_filter_argument("LIST", "VIEWFILTER LIST").expect("LIST")),
        view_filter("LIST", None, None)
    );
    assert_eq!(
        architecture(parse_view_filter_argument("list", "VIEWFILTER list").expect("lower LIST")),
        view_filter("LIST", None, None)
    );
    assert_eq!(
        architecture(parse_view_filter_argument("CLEAR", "VIEWFILTER CLEAR").expect("CLEAR")),
        view_filter("CLEAR", None, None)
    );
    assert_eq!(
        architecture(parse_view_filter_argument("clear", "VIEWFILTER clear").expect("lower CLEAR")),
        view_filter("CLEAR", None, None)
    );
    assert_eq!(
        architecture(
            parse_view_filter_argument("ADD Walls wall", "VIEWFILTER ADD Walls wall")
                .expect("simple ADD")
        ),
        view_filter("ADD", Some("Walls"), Some("wall"))
    );
    assert_eq!(
        architecture(
            parse_view_filter_argument("add Door Plan *", "VIEWFILTER add Door Plan *")
                .expect("ADD with a spaced name and the wildcard category")
        ),
        view_filter("ADD", Some("Door Plan"), Some("*"))
    );
    assert_eq!(
        architecture(
            parse_view_filter_argument(
                "ADD   Two   Words   wall",
                "VIEWFILTER ADD   Two   Words   wall"
            )
            .expect("ADD collapse")
        ),
        view_filter("ADD", Some("Two Words"), Some("wall"))
    );
    assert_eq!(
        architecture(
            parse_view_filter_argument("DELETE Door Plan", "VIEWFILTER DELETE Door Plan")
                .expect("DELETE")
        ),
        view_filter("DELETE", Some("Door Plan"), None)
    );
    assert_eq!(
        architecture(
            parse_view_filter_argument("apply Door Plan", "VIEWFILTER apply Door Plan")
                .expect("APPLY")
        ),
        view_filter("APPLY", Some("Door Plan"), None)
    );
    // Errors: payload shape, action word, name bounds, category bounds.
    for argument in ["ADD", "ADD Walls"] {
        let text = format!("VIEWFILTER {argument}");
        let reason = refusal(parse_view_filter_argument(argument, &text), argument);
        assert!(
            reason.starts_with("viewfilter.payload"),
            "{argument:?}: {reason}"
        );
    }
    for argument in ["CLEAR extra", "LIST Poll"] {
        let text = format!("VIEWFILTER {argument}");
        let reason = refusal(parse_view_filter_argument(argument, &text), argument);
        assert!(
            reason.starts_with("viewfilter.payload"),
            "{argument:?}: {reason}"
        );
    }
    for argument in ["BOGUS", "RENAME Walls", "ADDX Walls wall"] {
        let text = format!("VIEWFILTER {argument}");
        let reason = refusal(parse_view_filter_argument(argument, &text), argument);
        assert!(
            reason.starts_with("viewfilter.action"),
            "{argument:?}: {reason}"
        );
    }
    for argument in ["DELETE", "APPLY", "apply   "] {
        let text = format!("VIEWFILTER {argument}");
        let reason = refusal(parse_view_filter_argument(argument, &text), argument);
        assert!(
            reason.starts_with("viewfilter.name"),
            "{argument:?}: {reason}"
        );
    }
    let long_name = "N".repeat(65);
    let argument = format!("ADD {long_name} wall");
    let text = format!("VIEWFILTER {argument}");
    let reason = refusal(parse_view_filter_argument(&argument, &text), &argument);
    assert!(reason.starts_with("viewfilter.name"), "long name: {reason}");
    let long_category = "C".repeat(65);
    let argument = format!("ADD Walls {long_category}");
    let text = format!("VIEWFILTER {argument}");
    let reason = refusal(parse_view_filter_argument(&argument, &text), &argument);
    assert!(
        reason.starts_with("viewfilter.category"),
        "long category: {reason}"
    );
    let control_name = "ADD Wall\u{0007} wall".to_string();
    let text = format!("VIEWFILTER {control_name}");
    let reason = refusal(
        parse_view_filter_argument(&control_name, &text),
        "control name",
    );
    assert!(
        reason.starts_with("viewfilter.name"),
        "control name: {reason}"
    );
    let control_category = "ADD Walls wall\u{0007}".to_string();
    let text = format!("VIEWFILTER {control_category}");
    let reason = refusal(
        parse_view_filter_argument(&control_category, &text),
        "control category",
    );
    assert!(
        reason.starts_with("viewfilter.category"),
        "control category: {reason}"
    );
    // 64-character boundaries are accepted.
    let name_64 = "N".repeat(64);
    let category_64 = "C".repeat(64);
    let argument = format!("ADD {name_64} {category_64}");
    let text = format!("VIEWFILTER {argument}");
    assert_eq!(
        architecture(parse_view_filter_argument(&argument, &text).expect("64-character bounds")),
        view_filter("ADD", Some(name_64.as_str()), Some(category_64.as_str()))
    );
}

#[test]
fn view_filter_parser_accepts_optional_param_conditions() {
    assert_eq!(
        architecture(
            parse_view_filter_argument(
                "ADD Fire walls IfcWall PARAM FireRating 2h",
                "VIEWFILTER ADD Fire walls IfcWall PARAM FireRating 2h"
            )
            .expect("PARAM condition")
        ),
        view_filter_param(
            "ADD",
            Some("Fire walls"),
            Some("IfcWall"),
            Some("FireRating"),
            Some("2h")
        )
    );
    // The action and PARAM keyword are case-insensitive; the name, category,
    // parameter and value keep their typed case.
    assert_eq!(
        architecture(
            parse_view_filter_argument(
                "add Fire walls ifcWall param FireRating 2h",
                "VIEWFILTER add Fire walls ifcWall param FireRating 2h"
            )
            .expect("lowercase action/PARAM")
        ),
        view_filter_param(
            "ADD",
            Some("Fire walls"),
            Some("ifcWall"),
            Some("FireRating"),
            Some("2h")
        )
    );
    // The value may contain spaces: every token after the parameter is joined
    // with one space.
    assert_eq!(
        architecture(
            parse_view_filter_argument(
                "ADD  Fire   walls  *  PARAM  FireRating  2h   rated",
                "VIEWFILTER ADD  Fire   walls  *  PARAM  FireRating  2h   rated"
            )
            .expect("spaced value")
        ),
        view_filter_param(
            "ADD",
            Some("Fire walls"),
            Some("*"),
            Some("FireRating"),
            Some("2h rated")
        )
    );
    // The boundary lengths are accepted.
    let parameter_64 = "p".repeat(64);
    let value_128 = "v".repeat(128);
    let argument = format!("ADD Walls IfcWall PARAM {parameter_64} {value_128}");
    let text = format!("VIEWFILTER {argument}");
    assert_eq!(
        architecture(parse_view_filter_argument(&argument, &text).expect("boundaries")),
        view_filter_param(
            "ADD",
            Some("Walls"),
            Some("IfcWall"),
            Some(parameter_64.as_str()),
            Some(value_128.as_str())
        )
    );
    // Category-only ADD is unchanged.
    assert_eq!(
        architecture(
            parse_view_filter_argument("ADD Walls wall", "VIEWFILTER ADD Walls wall")
                .expect("category-only")
        ),
        view_filter_param("ADD", Some("Walls"), Some("wall"), None, None)
    );
}

#[test]
fn view_filter_parser_refuses_malformed_param_conditions() {
    for argument in [
        "ADD Walls IfcWall PARAM",
        "ADD Walls IfcWall PARAM FireRating",
        "ADD Walls PARAM FireRating 2h",
        "ADD PARAM FireRating 2h",
        "ADD Walls IfcWall PARAM FireRating 2h PARAM Other 1h",
    ] {
        let text = format!("VIEWFILTER {argument}");
        let reason = refusal(parse_view_filter_argument(argument, &text), argument);
        assert!(
            reason.starts_with("viewfilter.payload"),
            "{argument:?}: {reason}"
        );
    }
    let long_parameter = "p".repeat(65);
    let argument = format!("ADD Walls IfcWall PARAM {long_parameter} 2h");
    let text = format!("VIEWFILTER {argument}");
    let reason = refusal(parse_view_filter_argument(&argument, &text), &argument);
    assert!(
        reason.starts_with("viewfilter.parameter"),
        "long parameter: {reason}"
    );
    let long_value = "v".repeat(129);
    let argument = format!("ADD Walls IfcWall PARAM FireRating {long_value}");
    let text = format!("VIEWFILTER {argument}");
    let reason = refusal(parse_view_filter_argument(&argument, &text), &argument);
    assert!(
        reason.starts_with("viewfilter.value"),
        "long value: {reason}"
    );
    let control_value = "ADD Walls IfcWall PARAM FireRating 2\u{0007}h";
    let text = format!("VIEWFILTER {control_value}");
    let reason = refusal(
        parse_view_filter_argument(control_value, &text),
        "control value",
    );
    assert!(
        reason.starts_with("viewfilter.value"),
        "control value: {reason}"
    );
    // A bad name/category before PARAM still uses the original markers.
    let long_name = format!("ADD {} IfcWall PARAM FireRating 2h", "N".repeat(65));
    let text = format!("VIEWFILTER {long_name}");
    let reason = refusal(parse_view_filter_argument(&long_name, &text), &long_name);
    assert!(reason.starts_with("viewfilter.name"), "long name: {reason}");
    let long_category = format!("ADD Walls {} PARAM FireRating 2h", "C".repeat(65));
    let text = format!("VIEWFILTER {long_category}");
    let reason = refusal(
        parse_view_filter_argument(&long_category, &text),
        &long_category,
    );
    assert!(
        reason.starts_with("viewfilter.category"),
        "long category: {reason}"
    );
}

#[test]
fn boundary_and_property_line_parsers_take_exactly_four_signed_decimals() {
    assert_eq!(
        architecture(
            parse_room_separator_argument("1 2 3 4", "ROOMSEPARATOR 1 2 3 4")
                .expect("room separator")
        ),
        ArchCommand::RoomSeparator(LineInput {
            x1: 1.0,
            y1: 2.0,
            x2: 3.0,
            y2: 4.0,
        })
    );
    assert_eq!(
        architecture(
            parse_room_separator_argument("-1.5 +2 3.25 4", "ROOMSEPARATOR -1.5 +2 3.25 4")
                .expect("signed room separator")
        ),
        ArchCommand::RoomSeparator(LineInput {
            x1: -1.5,
            y1: 2.0,
            x2: 3.25,
            y2: 4.0,
        })
    );
    assert_eq!(
        architecture(
            parse_area_boundary_argument("10 20 30 40", "AREABOUNDARY 10 20 30 40")
                .expect("area boundary")
        ),
        ArchCommand::AreaBoundary(LineInput {
            x1: 10.0,
            y1: 20.0,
            x2: 30.0,
            y2: 40.0,
        })
    );
    assert_eq!(
        architecture(
            parse_area_boundary_argument("-0.5 2.5 3 -4", "AREABOUNDARY -0.5 2.5 3 -4")
                .expect("signed area boundary")
        ),
        ArchCommand::AreaBoundary(LineInput {
            x1: -0.5,
            y1: 2.5,
            x2: 3.0,
            y2: -4.0,
        })
    );
    assert_eq!(
        architecture(
            parse_property_line_argument("1 2 3 4", "PROPERTYLINE 1 2 3 4").expect("property line")
        ),
        ArchCommand::PropertyLine(RectInput {
            x: 1.0,
            y: 2.0,
            width: 3.0,
            height: 4.0,
        })
    );
    assert_eq!(
        architecture(
            parse_property_line_argument("-1.5 +2 3.25 4", "PROPERTYLINE -1.5 +2 3.25 4")
                .expect("signed property line")
        ),
        ArchCommand::PropertyLine(RectInput {
            x: -1.5,
            y: 2.0,
            width: 3.25,
            height: 4.0,
        })
    );
    for argument in [
        "",
        "1",
        "1 2",
        "1 2 3",
        "1 2 3 4 5",
        "1 2 x 4",
        "1 2 3 4x",
        "NaN 2 3 4",
        "1 2 3 inf",
    ] {
        let text = format!("ROOMSEPARATOR {argument}");
        let reason = refusal(parse_room_separator_argument(argument, &text), argument);
        assert!(
            reason.starts_with("roomseparator.payload"),
            "ROOMSEPARATOR {argument:?}: {reason}"
        );
        let text = format!("AREABOUNDARY {argument}");
        let reason = refusal(parse_area_boundary_argument(argument, &text), argument);
        assert!(
            reason.starts_with("areaboundary.payload"),
            "AREABOUNDARY {argument:?}: {reason}"
        );
        let text = format!("PROPERTYLINE {argument}");
        let reason = refusal(parse_property_line_argument(argument, &text), argument);
        assert!(
            reason.starts_with("propertyline.payload"),
            "PROPERTYLINE {argument:?}: {reason}"
        );
    }
}

#[test]
fn keynote_parser_takes_three_tokens_and_validates_the_key() {
    assert_eq!(
        architecture(parse_keynote_argument("1 2 A1", "KEYNOTE 1 2 A1").expect("keynote")),
        ArchCommand::Keynote(KeynoteInput {
            x: 1.0,
            y: 2.0,
            key: "A1".to_string(),
        })
    );
    assert_eq!(
        architecture(
            parse_keynote_argument("-1.5 +2 EW-1", "KEYNOTE -1.5 +2 EW-1").expect("signed keynote")
        ),
        ArchCommand::Keynote(KeynoteInput {
            x: -1.5,
            y: 2.0,
            key: "EW-1".to_string(),
        })
    );
    // A numeric-looking key stays text, never parsed as a number.
    assert_eq!(
        architecture(parse_keynote_argument("0 0 1.2", "KEYNOTE 0 0 1.2").expect("numeric key")),
        ArchCommand::Keynote(KeynoteInput {
            x: 0.0,
            y: 0.0,
            key: "1.2".to_string(),
        })
    );
    let key_64 = "K".repeat(64);
    let argument = format!("0 0 {key_64}");
    let text = format!("KEYNOTE {argument}");
    assert_eq!(
        architecture(parse_keynote_argument(&argument, &text).expect("64-character key")),
        ArchCommand::Keynote(KeynoteInput {
            x: 0.0,
            y: 0.0,
            key: key_64,
        })
    );
    // Token count and coordinate failures are payload refusals.
    for argument in [
        "",
        "1",
        "1 2",
        "1 2 A1 extra",
        "x 2 A1",
        "1 y A1",
        "NaN 2 A1",
        "1 2x A1",
    ] {
        let text = format!("KEYNOTE {argument}");
        let reason = refusal(parse_keynote_argument(argument, &text), argument);
        assert!(
            reason.starts_with("keynote.payload"),
            "KEYNOTE {argument:?}: {reason}"
        );
    }
    // Key bounds and control characters are `keynote.key`.
    let key_65 = "K".repeat(65);
    for argument in [format!("1 2 {key_65}"), "1 2 K\u{0007}".to_string()] {
        let text = format!("KEYNOTE {argument}");
        let reason = refusal(parse_keynote_argument(&argument, &text), &argument);
        assert!(
            reason.starts_with("keynote.key"),
            "KEYNOTE {argument:?}: {reason}"
        );
    }
}

#[test]
fn the_session_round15_argument_methods_route_their_typed_lines() {
    let session = session(Rc::new(FakeFiles {
        events: RefCell::new(Vec::new()),
    }));
    // Valid lines reach the host: they never fail with the local parser marker.
    if let Err(error) = session.view_filter_argument("LIST", "VIEWFILTER LIST") {
        assert!(!error.starts_with("viewfilter."), "{error}");
    }
    if let Err(error) = session.view_filter_argument("", "VIEWFILTER") {
        assert!(!error.starts_with("viewfilter."), "{error}");
    }
    if let Err(error) = session.room_separator_argument("1 2 3 4", "ROOMSEPARATOR 1 2 3 4") {
        assert!(!error.starts_with("roomseparator.payload"), "{error}");
    }
    if let Err(error) = session.area_boundary_argument("1 2 3 4", "AREABOUNDARY 1 2 3 4") {
        assert!(!error.starts_with("areaboundary.payload"), "{error}");
    }
    if let Err(error) = session.property_line_argument("1 2 3 4", "PROPERTYLINE 1 2 3 4") {
        assert!(!error.starts_with("propertyline.payload"), "{error}");
    }
    if let Err(error) = session.keynote_argument("1 2 A1", "KEYNOTE 1 2 A1") {
        assert!(!error.starts_with("keynote.payload"), "{error}");
    }
    let error = session
        .view_filter_argument("BOGUS", "VIEWFILTER BOGUS")
        .expect_err("an unknown action is refused");
    assert!(error.starts_with("viewfilter.action"), "{error}");
    let error = session
        .room_separator_argument("1 2 3", "ROOMSEPARATOR 1 2 3")
        .expect_err("three coordinates are refused");
    assert!(error.starts_with("roomseparator.payload"), "{error}");
    let error = session
        .area_boundary_argument("1 2 3 x", "AREABOUNDARY 1 2 3 x")
        .expect_err("a non-number is refused");
    assert!(error.starts_with("areaboundary.payload"), "{error}");
    let error = session
        .property_line_argument("1 2 3", "PROPERTYLINE 1 2 3")
        .expect_err("three numbers are refused");
    assert!(error.starts_with("propertyline.payload"), "{error}");
    let error = session
        .keynote_argument("1 2", "KEYNOTE 1 2")
        .expect_err("a missing key is refused");
    assert!(error.starts_with("keynote.payload"), "{error}");
    let error = session
        .keynote_argument("1 2 \u{0007}", "KEYNOTE 1 2 \u{0007}")
        .expect_err("a control character is refused");
    assert!(error.starts_with("keynote.key"), "{error}");
}
