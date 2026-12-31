//! Round-25 BIM typed lines: `PROJECTINFO LIST`, `PROJECTINFO SET <field>
//! <value...>` and `PROJECTINFO CLEAR <field>`.

#![allow(unused_imports, unused_macros)]
use super::super::super::*;
use super::super::test_support::*;
use cad_app::{ArchCommand, CommandId, CommandPayload, ProjectInfoInput};

use crate::session::commands::{ARGUMENT_SELECTORS, COMMAND_TABLE, PROJECTINFO_SELECTOR};
use crate::session::drawing_arguments::parse_project_info_argument;

fn architecture(payload: CommandPayload) -> ArchCommand {
    match payload {
        CommandPayload::Architecture(arch) => arch,
        _ => panic!("expected an architecture payload"),
    }
}

fn input(action: &str, field: Option<&str>, value: Option<&str>) -> ArchCommand {
    ArchCommand::ProjectInfo(ProjectInfoInput {
        action: action.to_string(),
        field: field.map(str::to_string),
        value: value.map(str::to_string),
    })
}

#[test]
fn round25_selector_is_canonical_work_only_and_admitted_for_arguments() {
    let selector = PROJECTINFO_SELECTOR;
    let id = CommandId::ProjectInfo;
    assert_eq!(selector, "PROJECTINFO");
    assert_eq!(normalize_command(selector), Some(id));
    assert_eq!(normalize_command("projectinfo"), Some(id));
    assert_eq!(canonical_command_name(selector), Some(selector));
    assert!(id.requires_work_mode(), "PROJECTINFO is Work-only");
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
        &ARGUMENT_SELECTORS[ARGUMENT_SELECTORS.len() - 11..ARGUMENT_SELECTORS.len() - 10],
        &[PROJECTINFO_SELECTOR][..],
        "the round-25 selector stays directly before the round-26 selector"
    );
    assert_eq!(
        &ARGUMENT_SELECTORS[ARGUMENT_SELECTORS.len() - 12..ARGUMENT_SELECTORS.len() - 11],
        &["FAMILYTYPE"][..],
        "the round-23 selector stays directly before it"
    );
}

#[test]
fn round25_typed_lines_split_their_selector_and_preserve_the_argument() {
    assert_eq!(
        typed_command_argument("PROJECTINFO LIST"),
        Some(("PROJECTINFO", "LIST"))
    );
    assert_eq!(
        typed_command_argument("projectinfo SET name My Project"),
        Some(("PROJECTINFO", "SET name My Project"))
    );
    assert_eq!(
        typed_command_argument("PROJECTINFO   CLEAR   issue_date  "),
        Some(("PROJECTINFO", "CLEAR   issue_date"))
    );
    assert!(
        typed_command_argument("PROJECTINFO").is_none(),
        "the bare selector has no argument"
    );
    assert!(typed_command_argument("PROJECTINFOX LIST").is_none());
}

#[test]
fn project_info_parser_builds_the_exact_payload_for_list_set_and_clear() {
    assert_eq!(
        architecture(parse_project_info_argument("LIST").expect("LIST")),
        input("LIST", None, None)
    );
    assert_eq!(
        architecture(parse_project_info_argument("list").expect("lower-case LIST")),
        input("LIST", None, None),
        "the action is normalized to upper case"
    );
    assert_eq!(
        architecture(parse_project_info_argument("SET name My Project").expect("SET")),
        input("SET", Some("name"), Some("My Project"))
    );
    assert_eq!(
        architecture(
            parse_project_info_argument("set  Name   Acme  Tower  ").expect("cased field and name")
        ),
        input("SET", Some("Name"), Some("Acme Tower")),
        "the field keeps its spelling and value tokens join with one space"
    );
    assert_eq!(
        architecture(parse_project_info_argument("SET issue_date 2026-12-30").expect("issue_date")),
        input("SET", Some("issue_date"), Some("2026-12-30"))
    );
    assert_eq!(
        architecture(parse_project_info_argument("clear Address").expect("CLEAR")),
        input("CLEAR", Some("Address"), None)
    );
    let max = "v".repeat(256);
    assert_eq!(
        architecture(parse_project_info_argument(&format!("SET author {max}")).expect("256")),
        input("SET", Some("author"), Some(&max))
    );
    // Quotes are ordinary characters: they are neither delimiters nor swallowed.
    assert_eq!(
        architecture(
            parse_project_info_argument(r#"SET name "Acme" "Tower""#).expect("literal quotes")
        ),
        input("SET", Some("name"), Some(r#""Acme" "Tower""#))
    );
    for action in [
        "NAME",
        "Number",
        "CLIENT",
        "address",
        "Status",
        "ISSUE_DATE",
        "Author",
    ] {
        assert_eq!(
            architecture(
                parse_project_info_argument(&format!("SET {action} X"))
                    .expect("case-insensitive field")
            ),
            input("SET", Some(action), Some("X"))
        );
    }
}

#[test]
fn project_info_parser_refuses_out_of_grammar_lines() {
    let too_long = "v".repeat(257);
    for argument in [
        "",
        "   ",
        "BOGUS name X",
        "LIST extra",
        "SET",
        "SET name",
        "SET name   ",
        "SET nickname Team",
        "CLEAR",
        "CLEAR name extra",
        "CLEAR nickname",
        "SET name A\u{0}B",
        "SET name A\nB",
    ] {
        let error = parse_project_info_argument(argument)
            .err()
            .expect("expected a grammar refusal for an invalid argument");
        assert!(
            error.starts_with("projectinfo.argument: "),
            "{argument:?}: {error}"
        );
    }
    let error = parse_project_info_argument(&format!("SET name {too_long}"))
        .err()
        .expect("a 257-character value is refused");
    assert!(error.starts_with("projectinfo.argument: "), "{error}");
}

#[test]
fn the_session_project_info_method_routes_the_typed_line_to_the_host() {
    let session = session(Rc::new(FakeFiles {
        events: RefCell::new(Vec::new()),
    }));
    for argument in [
        "LIST",
        "SET name Project Alpha",
        r#"SET client "Acme" Corp"#,
        "CLEAR address",
    ] {
        let text = format!("PROJECTINFO {argument}");
        if let Err(error) = session.project_info_argument(argument, &text) {
            assert!(
                !error.starts_with("projectinfo.argument"),
                "{argument}: refused by the local parser: {error}"
            );
        }
    }
    let error = session
        .project_info_argument("SET name", "PROJECTINFO SET name")
        .expect_err("a missing value is refused");
    assert!(error.starts_with("projectinfo.argument"), "{error}");
}
