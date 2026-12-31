//! Round-28 BIM typed line: `ASSEMBLYRENAME <old> <new>`.

#![allow(unused_imports, unused_macros)]
use super::super::super::*;
use super::super::test_support::*;
use cad_app::{ArchCommand, AssemblyRenameInput, CommandId, CommandPayload};

use crate::session::commands::{
    ARGUMENT_SELECTORS, ASSEMBLYDELETE_SELECTOR, ASSEMBLYLIST_SELECTOR, ASSEMBLYRENAME_SELECTOR,
    COMMAND_TABLE,
};
use crate::session::drawing_arguments::parse_assembly_rename_argument;

fn architecture(payload: CommandPayload) -> ArchCommand {
    match payload {
        CommandPayload::Architecture(arch) => arch,
        _ => panic!("expected an architecture payload"),
    }
}

fn rename(old_name: &str, new_name: &str) -> ArchCommand {
    ArchCommand::AssemblyRename(AssemblyRenameInput {
        old_name: old_name.to_string(),
        new_name: new_name.to_string(),
    })
}

#[test]
fn round28_rename_is_canonical_work_only_and_admitted_for_arguments() {
    let selector = ASSEMBLYRENAME_SELECTOR;
    let id = CommandId::AssemblyRename;
    assert_eq!(selector, "ASSEMBLYRENAME");
    assert_eq!(normalize_command(selector), Some(id));
    assert_eq!(normalize_command("assemblyrename"), Some(id));
    assert_eq!(canonical_command_name(selector), Some(selector));
    assert!(id.requires_work_mode(), "ASSEMBLYRENAME is Work-only");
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
}

#[test]
fn round28_selector_is_appended_after_assembly_list() {
    let len = ARGUMENT_SELECTORS.len();
    assert_eq!(
        &ARGUMENT_SELECTORS[len - 7..len - 6],
        &[ASSEMBLYRENAME_SELECTOR][..]
    );
    assert_eq!(
        &ARGUMENT_SELECTORS[len - 8..len - 7],
        &[ASSEMBLYLIST_SELECTOR][..]
    );
    assert_eq!(
        &ARGUMENT_SELECTORS[len - 9..len - 8],
        &[ASSEMBLYDELETE_SELECTOR][..]
    );
    assert_eq!(&ARGUMENT_SELECTORS[len - 10..len - 9], &["ASSEMBLY"][..]);
    assert_eq!(
        &ARGUMENT_SELECTORS[len - 11..len - 10],
        &["PROJECTINFO"][..]
    );
}

#[test]
fn round28_typed_line_splits_its_selector_and_preserves_the_argument() {
    assert_eq!(
        typed_command_argument("ASSEMBLYRENAME Old New"),
        Some(("ASSEMBLYRENAME", "Old New"))
    );
    assert_eq!(
        typed_command_argument("assemblyrename Tower A Level 1"),
        Some(("ASSEMBLYRENAME", "Tower A Level 1"))
    );
    assert_eq!(
        typed_command_argument(r#"ASSEMBLYRENAME "Old Name" "New Name""#),
        Some(("ASSEMBLYRENAME", r#""Old Name" "New Name""#))
    );
    assert_eq!(
        typed_command_argument("ASSEMBLYRENAME   Old   New  "),
        Some(("ASSEMBLYRENAME", "Old   New")),
        "inner whitespace runs are kept; the separator and trailing whitespace are trimmed"
    );
    assert!(
        typed_command_argument("ASSEMBLYRENAME").is_none(),
        "the bare selector has no argument"
    );
    assert!(typed_command_argument("ASSEMBLYRENAMEX Old New").is_none());
}

#[test]
fn assembly_rename_parser_builds_the_exact_payload() {
    assert_eq!(
        architecture(parse_assembly_rename_argument("Old New").expect("unquoted fields")),
        rename("Old", "New")
    );
    assert_eq!(
        architecture(
            parse_assembly_rename_argument("  Wall   Assembly  ")
                .expect("whitespace-separated fields")
        ),
        rename("Wall", "Assembly")
    );
    assert_eq!(
        architecture(
            parse_assembly_rename_argument(r#""Old Name" "New Name""#).expect("quoted fields")
        ),
        rename("Old Name", "New Name")
    );
    assert_eq!(
        architecture(
            parse_assembly_rename_argument(r#""  padded  " "x y""#).expect("padded quoted fields")
        ),
        rename("  padded  ", "x y"),
        "the parser keeps the field contents verbatim; the host trims them"
    );
    assert_eq!(
        architecture(
            parse_assembly_rename_argument(r#""Old \"A\"" "New \\B""#).expect("quoted escapes")
        ),
        rename("Old \"A\"", "New \\B"),
        "`\\\"` yields `\"` and `\\\\` yields `\\`"
    );
    assert_eq!(
        architecture(parse_assembly_rename_argument(r#"Old"Name New"#).expect("unquoted quote")),
        rename("Old\"Name", "New"),
        "a quote that is not the first character stays literal"
    );
    assert_eq!(
        architecture(parse_assembly_rename_argument("myOld myNew").expect("case preserved")),
        rename("myOld", "myNew")
    );
    let old = "a".repeat(64);
    let new = "b".repeat(64);
    assert_eq!(
        architecture(
            parse_assembly_rename_argument(&format!("{old} {new}")).expect("64-character fields")
        ),
        rename(&old, &new)
    );
}

#[test]
fn assembly_rename_parser_refuses_bad_field_counts_quotes_and_controls() {
    for argument in [
        "",
        "   ",
        "OnlyOne",
        "A B C",
        "\"Old Name",
        "\"Old\"x New",
        "Old\tNew",
        "Old New\u{0}",
        "Old\u{7f} New",
        "Old \"New\nName\"",
    ] {
        let error = parse_assembly_rename_argument(argument)
            .err()
            .expect("expected a grammar refusal for an invalid argument");
        assert!(
            error.starts_with("assemblyrename.payload: "),
            "{argument:?}: {error}"
        );
    }
}

#[test]
fn the_session_assembly_rename_method_routes_the_typed_line() {
    let session = session(Rc::new(FakeFiles {
        events: RefCell::new(Vec::new()),
    }));
    // A well-formed line reaches the host: the local parser never reports
    // `assemblyrename.payload` for it.
    for argument in [
        "Old New",
        r#""Old Name" "New Name""#,
        r#""Old \"A\"" "New \\B""#,
        "Old\"Name New",
    ] {
        let text = format!("ASSEMBLYRENAME {argument}");
        if let Err(error) = session.assembly_rename_argument(argument, &text) {
            assert!(
                !error.starts_with("assemblyrename.payload"),
                "{argument}: refused by the local parser: {error}"
            );
        }
    }
    // The malformed tail is refused locally with the stable payload marker.
    let error = session
        .assembly_rename_argument("OnlyOne", "ASSEMBLYRENAME OnlyOne")
        .expect_err("one field is refused");
    assert!(error.starts_with("assemblyrename.payload"), "{error}");
    let error = session
        .command("ASSEMBLYRENAME OnlyOne")
        .expect_err("the command path refuses a malformed tail locally");
    assert!(error.starts_with("assemblyrename.payload"), "{error}");
    // A bare `ASSEMBLYRENAME` reaches the host payload refusal.
    let error = session
        .command("ASSEMBLYRENAME")
        .expect_err("bare ASSEMBLYRENAME is refused by the host payload check");
    assert!(error.contains("assemblyrename.payload"), "{error}");
}
