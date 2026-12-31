//! Round-23 BIM typed lines: `FAMILYTYPE DELETE <family> <type>` and
//! `FAMILYTYPE RENAME <family> <type> <new-type>`.

#![allow(unused_imports, unused_macros)]
use super::super::super::*;
use super::super::test_support::*;
use cad_app::{ArchCommand, CommandId, CommandPayload, FamilyTypeInput};

use crate::session::commands::{ARGUMENT_SELECTORS, COMMAND_TABLE, FAMILYTYPE_SELECTOR};
use crate::session::drawing_arguments::parse_family_type_argument;

fn architecture(payload: CommandPayload) -> ArchCommand {
    match payload {
        CommandPayload::Architecture(arch) => arch,
        _ => panic!("expected an architecture payload"),
    }
}

fn input(action: &str, family: &str, type_name: &str, new_name: Option<&str>) -> ArchCommand {
    ArchCommand::FamilyType(FamilyTypeInput {
        action: action.to_string(),
        family: family.to_string(),
        type_name: type_name.to_string(),
        new_name: new_name.map(str::to_string),
    })
}

#[test]
fn round23_selector_is_canonical_work_only_and_admitted_for_arguments() {
    let selector = FAMILYTYPE_SELECTOR;
    let id = CommandId::FamilyType;
    assert_eq!(selector, "FAMILYTYPE");
    assert_eq!(normalize_command(selector), Some(id));
    assert_eq!(normalize_command("familytype"), Some(id));
    assert_eq!(canonical_command_name(selector), Some(selector));
    assert!(id.requires_work_mode(), "FAMILYTYPE is Work-only");
    assert!(
        ARGUMENT_SELECTORS.contains(&selector),
        "the selector is admitted for typed arguments"
    );
    assert_eq!(
        COMMAND_TABLE
            .iter()
            .filter(|(name, mapped)| *name == selector && *mapped == id)
            .count(),
        1,
        "one command-table row"
    );
    assert_eq!(
        COMMAND_TABLE
            .iter()
            .filter(|(_, mapped)| *mapped == id)
            .count(),
        1,
        "the command id owns exactly one table row"
    );
    assert_eq!(
        &ARGUMENT_SELECTORS[ARGUMENT_SELECTORS.len() - 12..ARGUMENT_SELECTORS.len() - 11],
        &[FAMILYTYPE_SELECTOR][..],
        "the round-23 selector is appended last"
    );
    assert_eq!(
        &ARGUMENT_SELECTORS[ARGUMENT_SELECTORS.len() - 13..ARGUMENT_SELECTORS.len() - 12],
        &["LEGENDREFRESH"][..],
        "the round-22 selector stays directly before it"
    );
}

#[test]
fn round23_typed_lines_split_their_selector_and_preserve_the_argument() {
    assert_eq!(
        typed_command_argument("FAMILYTYPE DELETE FamilyA TypeA"),
        Some(("FAMILYTYPE", "DELETE FamilyA TypeA"))
    );
    assert_eq!(
        typed_command_argument("familytype rename FamilyA TypeA NewType"),
        Some(("FAMILYTYPE", "rename FamilyA TypeA NewType"))
    );
    assert_eq!(
        typed_command_argument(r#"FAMILYTYPE DELETE "Family A" "Type A""#),
        Some(("FAMILYTYPE", r#"DELETE "Family A" "Type A""#))
    );
    assert_eq!(
        typed_command_argument("FAMILYTYPE   RENAME   FamilyA   TypeA   NewType  "),
        Some(("FAMILYTYPE", "RENAME   FamilyA   TypeA   NewType"))
    );
    assert!(
        typed_command_argument("FAMILYTYPE").is_none(),
        "the bare selector has no argument"
    );
    assert!(typed_command_argument("FAMILYTYPEX DELETE A B").is_none());
}

#[test]
fn family_type_parser_builds_the_exact_payload_for_delete_and_rename() {
    assert_eq!(
        architecture(
            parse_family_type_argument("DELETE FamilyA TypeA").expect("DELETE three fields")
        ),
        input("DELETE", "FamilyA", "TypeA", None)
    );
    assert_eq!(
        architecture(
            parse_family_type_argument("delete \"Family A\" \"Type A\"")
                .expect("lower-case delete with quoted fields")
        ),
        input("delete", "Family A", "Type A", None)
    );
    assert_eq!(
        architecture(
            parse_family_type_argument("RENAME FamilyA TypeA NewType").expect("RENAME four fields")
        ),
        input("RENAME", "FamilyA", "TypeA", Some("NewType"))
    );
    assert_eq!(
        architecture(
            parse_family_type_argument("rename \"Family A\" \"Type A\" \"New Type\"")
                .expect("lower-case rename with quoted fields")
        ),
        input("rename", "Family A", "Type A", Some("New Type"))
    );
    // `\"` yields `"`, `\\` yields `\`, every other backslash stays literal.
    assert_eq!(
        architecture(
            parse_family_type_argument(r#"RENAME "Fam\"ily\\" "Type A" "New \"Type\"\\""#)
                .expect("quoted escapes")
        ),
        input("RENAME", "Fam\"ily\\", "Type A", Some("New \"Type\"\\"))
    );
}

#[test]
fn family_type_parser_preserves_unquoted_quotes_and_passes_action_shape_to_the_app() {
    // A quote that is not the first character of an unquoted token is literal.
    assert_eq!(
        architecture(
            parse_family_type_argument(r#"DELETE Fam"ily TypeA"#).expect("unquoted quote")
        ),
        input("DELETE", "Fam\"ily", "TypeA", None)
    );
    // An unknown action is parsed (the host refuses it as `familytype.action`).
    assert_eq!(
        architecture(parse_family_type_argument("BOGUS FamilyA TypeA").expect("unknown action")),
        input("BOGUS", "FamilyA", "TypeA", None)
    );
    // An empty quoted action is parsed too; the host owns the refusal.
    assert_eq!(
        architecture(parse_family_type_argument(r#""" FamilyA TypeA"#).expect("empty action")),
        input("", "FamilyA", "TypeA", None)
    );
    // Four fields always carry the fourth `new_name` slot, even for DELETE:
    // the host refuses the shape as `familytype.payload`.
    assert_eq!(
        architecture(
            parse_family_type_argument("DELETE FamilyA TypeA Extra").expect("four fields")
        ),
        input("DELETE", "FamilyA", "TypeA", Some("Extra"))
    );
    // Empty quoted name fields are preserved; the host validates them.
    assert_eq!(
        architecture(
            parse_family_type_argument(r#"RENAME FamilyA TypeA """#).expect("empty new name")
        ),
        input("RENAME", "FamilyA", "TypeA", Some(""))
    );
}

#[test]
fn family_type_parser_refuses_bad_field_counts_quotes_and_control_characters() {
    for argument in [
        "",
        "   ",
        "DELETE",
        "DELETE FamilyA",
        "DELETE FamilyA TypeA Extra Extra",
        r#"DELETE "Family A TypeA"#,
        r#"DELETE "Family A"x "Type A""#,
        "DELETE FamilyA TypeA\u{0}",
        "DELETE Family\u{7f}A TypeA",
        "DELETE FamilyA TypeA \"B\nC\"",
        "DELETE\tFamilyA TypeA",
    ] {
        let error = parse_family_type_argument(argument)
            .err()
            .expect("expected a grammar refusal for an invalid argument");
        assert!(
            error.starts_with("familytype.argument: "),
            "{argument:?}: {error}"
        );
    }
}

#[test]
fn the_session_family_type_method_routes_the_typed_line_to_the_host() {
    let session = session(Rc::new(FakeFiles {
        events: RefCell::new(Vec::new()),
    }));
    // A well-formed line reaches the host: the local parser never reports
    // `familytype.argument` for it.
    for argument in [
        "DELETE FamilyA TypeA",
        r#"DELETE "Family A" "Type A""#,
        "RENAME FamilyA TypeA NewType",
        "BOGUS FamilyA TypeA",
        r#""" FamilyA TypeA"#,
    ] {
        let text = format!("FAMILYTYPE {argument}");
        if let Err(error) = session.family_type_argument(argument, &text) {
            assert!(
                !error.starts_with("familytype.argument"),
                "{argument}: refused by the local parser: {error}"
            );
        }
    }
    let error = session
        .family_type_argument("DELETE FamilyA", "FAMILYTYPE DELETE FamilyA")
        .expect_err("two fields are refused");
    assert!(error.starts_with("familytype.argument"), "{error}");
}
