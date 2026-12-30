//! Round-18 BIM typed lines: `KEYNOTEKEY ADD|DELETE|LIST`,
//! `SETTYPE <family> <type>` and `SPOTCOORDINATE <x> <y>`.

#![allow(unused_imports, unused_macros)]
use super::super::super::*;
use super::super::test_support::*;
use cad_app::{
    ArchCommand, CommandId, CommandPayload, KeynoteKeyInput, SetTypeInput, SpotCoordinateInput,
};

use crate::session::commands::{ARGUMENT_SELECTORS, COMMAND_TABLE};
use crate::session::drawing_arguments::{
    parse_keynote_key_argument, parse_set_type_argument, parse_spot_coordinate_argument,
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

#[test]
fn round18_selectors_are_canonical_work_only_and_admitted_for_arguments() {
    for (selector, id) in [
        ("KEYNOTEKEY", CommandId::KeynoteKey),
        ("SETTYPE", CommandId::SetType),
        ("SPOTCOORDINATE", CommandId::SpotCoordinate),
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
}

#[test]
fn round18_typed_lines_split_their_selector_and_preserve_the_argument() {
    assert_eq!(
        typed_command_argument("KEYNOTEKEY ADD Wall Exterior wall"),
        Some(("KEYNOTEKEY", "ADD Wall Exterior wall"))
    );
    assert_eq!(
        typed_command_argument("keynotekey list"),
        Some(("KEYNOTEKEY", "list"))
    );
    assert_eq!(
        typed_command_argument("SETTYPE \"Family A\" \"Type A\""),
        Some(("SETTYPE", "\"Family A\" \"Type A\""))
    );
    assert_eq!(
        typed_command_argument("settype FamilyA TypeA"),
        Some(("SETTYPE", "FamilyA TypeA"))
    );
    assert_eq!(
        typed_command_argument("SPOTCOORDINATE 1 2"),
        Some(("SPOTCOORDINATE", "1 2"))
    );
    assert_eq!(
        typed_command_argument("spotcoordinate -1.5 +2"),
        Some(("SPOTCOORDINATE", "-1.5 +2"))
    );
    assert!(typed_command_argument("SETTYPE").is_none());
    assert!(typed_command_argument("SPOTCOORDINATE").is_none());
    // A bare KEYNOTEKEY is the canonical command name (it carries LIST).
    assert_eq!(canonical_command_name("KEYNOTEKEY"), Some("KEYNOTEKEY"));
}

#[test]
fn keynote_key_parser_handles_bare_list_add_and_delete() {
    // Bare and explicit LIST both produce the report action.
    for argument in ["", "LIST", "list", "LiSt"] {
        assert_eq!(
            architecture(
                parse_keynote_key_argument(argument, &format!("KEYNOTEKEY {argument}"))
                    .expect(argument)
            ),
            ArchCommand::KeynoteKey(KeynoteKeyInput {
                action: "LIST".to_string(),
                key: None,
                text: None,
            }),
            "{argument:?}"
        );
    }
    // ADD joins the remaining tokens into one text and keeps case.
    for (argument, action, key, value) in [
        ("ADD Wall Exterior wall", "ADD", "Wall", "Exterior wall"),
        ("add Wall Exterior wall", "ADD", "Wall", "Exterior wall"),
        ("Add A-1 a   b", "ADD", "A-1", "a b"),
        ("ADD K Single", "ADD", "K", "Single"),
    ] {
        assert_eq!(
            architecture(
                parse_keynote_key_argument(argument, &format!("KEYNOTEKEY {argument}"))
                    .expect(argument)
            ),
            ArchCommand::KeynoteKey(KeynoteKeyInput {
                action: action.to_string(),
                key: Some(key.to_string()),
                text: Some(value.to_string()),
            }),
            "{argument}"
        );
    }
    // DELETE takes exactly one key.
    for argument in ["DELETE Wall", "delete Wall"] {
        assert_eq!(
            architecture(
                parse_keynote_key_argument(argument, &format!("KEYNOTEKEY {argument}"))
                    .expect(argument)
            ),
            ArchCommand::KeynoteKey(KeynoteKeyInput {
                action: "DELETE".to_string(),
                key: Some("Wall".to_string()),
                text: None,
            }),
            "{argument}"
        );
    }
    // Length bounds: 64-char key and 128-char text are accepted.
    let max_key = "K".repeat(64);
    let max_text = "T".repeat(128);
    assert_eq!(
        architecture(
            parse_keynote_key_argument(&format!("ADD {max_key} {max_text}"), "KEYNOTEKEY ADD max")
                .expect("max key and text")
        ),
        ArchCommand::KeynoteKey(KeynoteKeyInput {
            action: "ADD".to_string(),
            key: Some(max_key.clone()),
            text: Some(max_text.clone()),
        })
    );
    let long_key = "K".repeat(65);
    let reason = refusal(
        parse_keynote_key_argument(
            &format!("ADD {long_key} text"),
            &format!("KEYNOTEKEY ADD {long_key} text"),
        ),
        &long_key,
    );
    assert!(reason.starts_with("keynotekey.key"), "{reason}");
    let long_text = "T".repeat(129);
    let reason = refusal(
        parse_keynote_key_argument(
            &format!("ADD K {long_text}"),
            &format!("KEYNOTEKEY ADD K {long_text}"),
        ),
        &long_text,
    );
    assert!(reason.starts_with("keynotekey.text"), "{reason}");
    // Shape errors.
    for argument in [
        "ADD",
        "ADD Wall",
        "DELETE",
        "DELETE Wall extra",
        "LIST Wall",
        "LIST ADD Wall text",
    ] {
        let reason = refusal(
            parse_keynote_key_argument(argument, &format!("KEYNOTEKEY {argument}")),
            argument,
        );
        assert!(
            reason.starts_with("keynotekey.payload"),
            "{argument}: {reason}"
        );
    }
    // Unknown actions.
    for argument in ["BOGUS", "UPDATE Wall text"] {
        let reason = refusal(
            parse_keynote_key_argument(argument, &format!("KEYNOTEKEY {argument}")),
            argument,
        );
        assert!(
            reason.starts_with("keynotekey.action"),
            "{argument}: {reason}"
        );
    }
    // Control characters.
    let bad_key = "ADD A\u{0007}B text";
    let reason = refusal(
        parse_keynote_key_argument(bad_key, &format!("KEYNOTEKEY {bad_key}")),
        bad_key,
    );
    assert!(reason.starts_with("keynotekey.key"), "{reason}");
    let bad_text = "ADD Wall a\u{0007}b";
    let reason = refusal(
        parse_keynote_key_argument(bad_text, &format!("KEYNOTEKEY {bad_text}")),
        bad_text,
    );
    assert!(reason.starts_with("keynotekey.text"), "{reason}");
}

#[test]
fn set_type_parser_uses_the_two_field_quoted_grammar() {
    for (argument, family, type_name) in [
        ("FamilyA TypeA", "FamilyA", "TypeA"),
        ("  \"Family A\"   \"Type A\"  ", "Family A", "Type A"),
        (r#""Fam\"ily\\" "Type A""#, r#"Fam"ily\"#, "Type A"),
        (r#""A\nB" TypeA"#, r"A\nB", "TypeA"),
        (r#"Fam"ily TypeA"#, r#"Fam"ily"#, "TypeA"),
        (r#"" Back\\slash " " a\"b ""#, r"Back\slash", r#"a"b"#),
    ] {
        assert_eq!(
            architecture(
                parse_set_type_argument(argument, &format!("SETTYPE {argument}")).expect(argument)
            ),
            ArchCommand::SetType(SetTypeInput {
                family: family.to_string(),
                type_name: type_name.to_string(),
            }),
            "{argument}"
        );
    }
    // Grammar errors are reported under settype.argument.
    for argument in [
        "",
        "   ",
        "FamilyA",
        "FamilyA TypeA extra",
        "\"Family A TypeA",
        "\"Family A\"TypeA",
    ] {
        let reason = refusal(
            parse_set_type_argument(argument, &format!("SETTYPE {argument}")),
            argument,
        );
        assert!(
            reason.starts_with("settype.argument"),
            "{argument:?}: {reason}"
        );
    }
    // Raw control characters are outside the grammar.
    let control = "Fam\u{0007}ily TypeA";
    let reason = refusal(
        parse_set_type_argument(control, &format!("SETTYPE {control}")),
        control,
    );
    assert!(reason.starts_with("settype.argument"), "{reason}");
    // Blank fields and too-long fields are field refusals.
    for argument in ["\"\" \"\"", "\"   \" TypeA", "\"\" TypeA"] {
        let reason = refusal(
            parse_set_type_argument(argument, &format!("SETTYPE {argument}")),
            argument,
        );
        assert!(
            reason.starts_with("settype.family"),
            "{argument:?}: {reason}"
        );
    }
    let blank_type = "FamilyA \"\"";
    let reason = refusal(
        parse_set_type_argument(blank_type, &format!("SETTYPE {blank_type}")),
        blank_type,
    );
    assert!(reason.starts_with("settype.type"), "{reason}");
    let long_family = "F".repeat(65);
    let reason = refusal(
        parse_set_type_argument(&format!("{long_family} TypeA"), "SETTYPE long family"),
        &long_family,
    );
    assert!(reason.starts_with("settype.family"), "{reason}");
    let long_type = "T".repeat(65);
    let reason = refusal(
        parse_set_type_argument(&format!("FamilyA {long_type}"), "SETTYPE long type"),
        &long_type,
    );
    assert!(reason.starts_with("settype.type"), "{reason}");
    // 64 characters is accepted on both fields.
    let max_family = "F".repeat(64);
    let max_type = "T".repeat(64);
    assert_eq!(
        architecture(
            parse_set_type_argument(&format!("{max_family} {max_type}"), "SETTYPE max")
                .expect("max lengths")
        ),
        ArchCommand::SetType(SetTypeInput {
            family: max_family.clone(),
            type_name: max_type.clone(),
        })
    );
}

#[test]
fn spot_coordinate_parser_takes_exactly_two_signed_decimals() {
    for (argument, x, y) in [
        ("1 2", 1.0, 2.0),
        ("-1.5 +2", -1.5, 2.0),
        ("0 0", 0.0, 0.0),
        ("1000000 -1000000", 1000000.0, -1000000.0),
    ] {
        assert_eq!(
            architecture(
                parse_spot_coordinate_argument(argument, &format!("SPOTCOORDINATE {argument}"))
                    .expect(argument)
            ),
            ArchCommand::SpotCoordinate(SpotCoordinateInput { x, y }),
            "{argument}"
        );
    }
    for argument in ["", "1", "1 2 3", "x 2", "1 y", "NaN 2", "1 2x", "1.5.2 3"] {
        let reason = refusal(
            parse_spot_coordinate_argument(argument, &format!("SPOTCOORDINATE {argument}")),
            argument,
        );
        assert!(
            reason.starts_with("spotcoordinate.payload"),
            "{argument}: {reason}"
        );
    }
}

#[test]
fn the_session_round18_argument_methods_route_their_typed_lines() {
    let session = session(Rc::new(FakeFiles {
        events: RefCell::new(Vec::new()),
    }));
    if let Err(error) = session.keynote_key_argument("LIST", "KEYNOTEKEY LIST") {
        assert!(!error.starts_with("keynotekey."), "{error}");
    }
    if let Err(error) = session.set_type_argument("FamilyA TypeA", "SETTYPE FamilyA TypeA") {
        // The parse layer admitted the line; any remaining refusal is the
        // host's (for example the selection check), never a field/grammar one.
        assert!(!error.starts_with("settype.argument"), "{error}");
        assert!(!error.starts_with("settype.family"), "{error}");
        assert!(!error.starts_with("settype.type"), "{error}");
    }
    if let Err(error) = session.spot_coordinate_argument("1 2", "SPOTCOORDINATE 1 2") {
        assert!(!error.starts_with("spotcoordinate."), "{error}");
    }
    let error = session
        .keynote_key_argument("ADD Wall", "KEYNOTEKEY ADD Wall")
        .expect_err("a missing text is refused");
    assert!(error.starts_with("keynotekey.payload"), "{error}");
    let error = session
        .set_type_argument("FamilyA", "SETTYPE FamilyA")
        .expect_err("a missing type is refused");
    assert!(error.starts_with("settype.argument"), "{error}");
    let error = session
        .spot_coordinate_argument("1", "SPOTCOORDINATE 1")
        .expect_err("a missing coordinate is refused");
    assert!(error.starts_with("spotcoordinate.payload"), "{error}");
}
