//! Round-27 BIM typed lines: `ASSEMBLYDELETE <name...>` and `ASSEMBLYLIST`.

#![allow(unused_imports, unused_macros)]
use super::super::super::*;
use super::super::test_support::*;
use cad_app::{ArchCommand, AssemblyDeleteInput, CommandId, CommandPayload};

use crate::session::commands::{
    ARGUMENT_SELECTORS, ASSEMBLYDELETE_SELECTOR, ASSEMBLYLIST_SELECTOR, COMMAND_TABLE,
};
use crate::session::drawing_arguments::{
    parse_assembly_delete_argument, parse_assembly_list_argument,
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

fn delete(name: &str) -> ArchCommand {
    ArchCommand::AssemblyDelete(AssemblyDeleteInput {
        name: name.to_string(),
    })
}

#[test]
fn round27_delete_is_canonical_work_only_and_admitted_for_arguments() {
    let selector = ASSEMBLYDELETE_SELECTOR;
    let id = CommandId::AssemblyDelete;
    assert_eq!(selector, "ASSEMBLYDELETE");
    assert_eq!(normalize_command(selector), Some(id));
    assert_eq!(normalize_command("assemblydelete"), Some(id));
    assert_eq!(canonical_command_name(selector), Some(selector));
    assert!(id.requires_work_mode(), "ASSEMBLYDELETE is Work-only");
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
fn round27_list_is_canonical_viewer_legal_and_admitted_for_arguments() {
    let selector = ASSEMBLYLIST_SELECTOR;
    let id = CommandId::AssemblyList;
    assert_eq!(selector, "ASSEMBLYLIST");
    assert_eq!(normalize_command(selector), Some(id));
    assert_eq!(normalize_command("assemblylist"), Some(id));
    assert_eq!(canonical_command_name(selector), Some(selector));
    assert!(
        !id.requires_work_mode(),
        "ASSEMBLYLIST is a read-only report, so Viewer mode admits it"
    );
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
fn round27_selectors_are_appended_after_assembly() {
    let len = ARGUMENT_SELECTORS.len();
    assert_eq!(
        &ARGUMENT_SELECTORS[len - 7..len - 6],
        &["ASSEMBLYRENAME"][..]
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
fn round27_typed_lines_split_their_selector_and_preserve_the_argument() {
    assert_eq!(
        typed_command_argument("ASSEMBLYDELETE Tower A"),
        Some(("ASSEMBLYDELETE", "Tower A"))
    );
    assert_eq!(
        typed_command_argument("assemblydelete Level 1"),
        Some(("ASSEMBLYDELETE", "Level 1"))
    );
    assert_eq!(
        typed_command_argument("ASSEMBLYDELETE Wall   Assembly"),
        Some(("ASSEMBLYDELETE", "Wall   Assembly"))
    );
    assert!(
        typed_command_argument("ASSEMBLYDELETE").is_none(),
        "the bare selector has no argument"
    );
    assert!(typed_command_argument("ASSEMBLYDELETEX Wall").is_none());
    assert_eq!(
        typed_command_argument("ASSEMBLYLIST foo"),
        Some(("ASSEMBLYLIST", "foo"))
    );
    assert!(
        typed_command_argument("ASSEMBLYLIST").is_none(),
        "the bare selector has no argument"
    );
    assert!(typed_command_argument("ASSEMBLYLISTX").is_none());
}

#[test]
fn assembly_delete_parser_joins_name_tokens_and_preserves_case() {
    assert_eq!(
        architecture(parse_assembly_delete_argument("Tower A")),
        delete("Tower A")
    );
    assert_eq!(
        architecture(parse_assembly_delete_argument("  Wall   Assembly  ")),
        delete("Wall Assembly"),
        "tokens join with one space and the ends are trimmed"
    );
    assert_eq!(
        architecture(parse_assembly_delete_argument("myAssembly")),
        delete("myAssembly"),
        "case is preserved"
    );
    assert_eq!(
        architecture(parse_assembly_delete_argument("A-1 / B.2")),
        delete("A-1 / B.2"),
        "punctuation is kept verbatim"
    );
    assert_eq!(
        architecture(parse_assembly_delete_argument(r#""Acme" "Tower""#)),
        delete(r#""Acme" "Tower""#),
        "quotes are ordinary characters"
    );
    let max = "A".repeat(64);
    assert_eq!(
        architecture(parse_assembly_delete_argument(&max)),
        delete(&max),
        "the 64-character boundary is passed through"
    );
}

#[test]
fn assembly_delete_parser_passes_invalid_names_to_the_host() {
    assert_eq!(
        architecture(parse_assembly_delete_argument("")),
        delete(""),
        "the host owns the empty-name refusal"
    );
    assert_eq!(
        architecture(parse_assembly_delete_argument("   ")),
        delete(""),
        "a whitespace-only name trims to empty and is refused by the host"
    );
    let too_long = "A".repeat(65);
    assert_eq!(
        architecture(parse_assembly_delete_argument(&too_long)),
        delete(&too_long),
        "the host owns the 65-character refusal"
    );
    assert_eq!(
        architecture(parse_assembly_delete_argument("A\u{0}B")),
        delete("A\u{0}B"),
        "the host owns the control-character refusal"
    );
}

#[test]
fn assembly_list_parser_builds_the_unit_payload_and_refuses_any_argument() {
    assert_eq!(
        architecture(parse_assembly_list_argument("").expect("empty ASSEMBLYLIST")),
        ArchCommand::AssemblyList
    );
    assert_eq!(
        architecture(parse_assembly_list_argument("   ").expect("whitespace-only ASSEMBLYLIST")),
        ArchCommand::AssemblyList,
        "a whitespace-only tail is still the no-argument form"
    );
    for argument in ["foo", "LIST", "1", "foo bar", "x\u{0}y"] {
        let reason = refusal(
            parse_assembly_list_argument(argument),
            &format!("ASSEMBLYLIST {argument}"),
        );
        assert!(
            reason.starts_with("assemblylist.payload"),
            "{argument:?}: {reason}"
        );
    }
}

#[test]
fn the_session_assembly_manage_methods_route_the_typed_lines() {
    let session = session(Rc::new(FakeFiles {
        events: RefCell::new(Vec::new()),
    }));
    // A well-formed name is not refused by the local parser; it reaches the
    // host, which reports the missing assembly (or the missing document).
    if let Err(error) = session.assembly_delete_argument("Tower A", "ASSEMBLYDELETE Tower A") {
        assert!(!error.contains("assemblydelete.name"), "{error}");
        assert!(!error.contains("assemblydelete.payload"), "{error}");
    }
    // The empty name is passed through to the command layer, which owns the
    // `assemblydelete.name` refusal.
    let error = session
        .assembly_delete_argument("", "ASSEMBLYDELETE")
        .expect_err("an empty name is refused by the host");
    assert!(error.contains("assemblydelete.name"), "{error}");
    // `ASSEMBLYLIST` takes no argument and succeeds read-only.
    session
        .assembly_list_argument("", "ASSEMBLYLIST")
        .expect("bare ASSEMBLYLIST lists read-only");
    session
        .assembly_list_argument("   ", "ASSEMBLYLIST   ")
        .expect("whitespace-only ASSEMBLYLIST lists read-only");
    // A non-empty tail is refused locally with the stable marker.
    let error = session
        .assembly_list_argument("foo", "ASSEMBLYLIST foo")
        .expect_err("an argument is refused locally");
    assert!(error.starts_with("assemblylist.payload"), "{error}");
    // The full line path routes a bare `ASSEMBLYLIST` through the typed unit
    // payload and a bare `ASSEMBLYDELETE` to the host payload refusal.
    session
        .command("ASSEMBLYLIST")
        .expect("bare ASSEMBLYLIST is admitted");
    let error = session
        .command("ASSEMBLYLIST foo")
        .expect_err("a trailing argument is refused locally");
    assert!(error.starts_with("assemblylist.payload"), "{error}");
    let error = session
        .command("ASSEMBLYDELETE")
        .expect_err("bare ASSEMBLYDELETE is refused by the host payload check");
    assert!(error.contains("assemblydelete.payload"), "{error}");
}
