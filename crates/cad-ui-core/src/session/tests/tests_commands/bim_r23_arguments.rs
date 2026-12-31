//! Round-26 BIM typed line: `ASSEMBLY <name...>`.

#![allow(unused_imports, unused_macros)]
use super::super::super::*;
use super::super::test_support::*;
use cad_app::{ArchCommand, AssemblyInput, CommandId, CommandPayload};

use crate::session::commands::{ARGUMENT_SELECTORS, ASSEMBLY_SELECTOR, COMMAND_TABLE};
use crate::session::drawing_arguments::parse_assembly_argument;

fn architecture(payload: CommandPayload) -> ArchCommand {
    match payload {
        CommandPayload::Architecture(arch) => arch,
        _ => panic!("expected an architecture payload"),
    }
}

fn assembly(name: &str) -> ArchCommand {
    ArchCommand::Assembly(AssemblyInput {
        name: name.to_string(),
    })
}

#[test]
fn round26_selector_is_canonical_work_only_and_admitted_for_arguments() {
    let selector = ASSEMBLY_SELECTOR;
    let id = CommandId::Assembly;
    assert_eq!(selector, "ASSEMBLY");
    assert_eq!(normalize_command(selector), Some(id));
    assert_eq!(normalize_command("assembly"), Some(id));
    assert_eq!(canonical_command_name(selector), Some(selector));
    assert!(id.requires_work_mode(), "ASSEMBLY is Work-only");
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
        &ARGUMENT_SELECTORS[ARGUMENT_SELECTORS.len() - 10..ARGUMENT_SELECTORS.len() - 9],
        &[ASSEMBLY_SELECTOR][..],
        "the round-26 selector is appended last"
    );
    assert_eq!(
        &ARGUMENT_SELECTORS[ARGUMENT_SELECTORS.len() - 11..ARGUMENT_SELECTORS.len() - 10],
        &["PROJECTINFO"][..],
        "the round-25 selector stays directly before it"
    );
}

#[test]
fn round26_typed_lines_split_their_selector_and_preserve_the_argument() {
    assert_eq!(
        typed_command_argument("ASSEMBLY Curtain Wall"),
        Some(("ASSEMBLY", "Curtain Wall"))
    );
    assert_eq!(
        typed_command_argument("assembly Level 1"),
        Some(("ASSEMBLY", "Level 1"))
    );
    assert_eq!(
        typed_command_argument("ASSEMBLY Wall   Assembly"),
        Some(("ASSEMBLY", "Wall   Assembly"))
    );
    assert!(
        typed_command_argument("ASSEMBLY").is_none(),
        "the bare selector has no argument"
    );
    assert!(typed_command_argument("ASSEMBLYX Wall").is_none());
}

#[test]
fn assembly_parser_joins_name_tokens_with_one_space_and_preserves_case() {
    assert_eq!(
        architecture(parse_assembly_argument("Curtain Wall")),
        assembly("Curtain Wall")
    );
    assert_eq!(
        architecture(parse_assembly_argument("  Wall   Assembly  ")),
        assembly("Wall Assembly"),
        "tokens join with one space and the ends are trimmed"
    );
    assert_eq!(
        architecture(parse_assembly_argument("myAssembly")),
        assembly("myAssembly"),
        "case is preserved"
    );
    assert_eq!(
        architecture(parse_assembly_argument("A-1 / B.2")),
        assembly("A-1 / B.2"),
        "punctuation is kept verbatim"
    );
    assert_eq!(
        architecture(parse_assembly_argument(r#""Acme" "Tower""#)),
        assembly(r#""Acme" "Tower""#),
        "quotes are ordinary characters"
    );
    let max = "A".repeat(64);
    assert_eq!(
        architecture(parse_assembly_argument(&max)),
        assembly(&max),
        "the 64-character boundary is passed through"
    );
}

#[test]
fn assembly_parser_passes_invalid_names_to_the_host() {
    assert_eq!(
        architecture(parse_assembly_argument("")),
        assembly(""),
        "the host owns the empty-name refusal"
    );
    assert_eq!(
        architecture(parse_assembly_argument("   ")),
        assembly(""),
        "a whitespace-only name trims to empty and is refused by the host"
    );
    let too_long = "A".repeat(65);
    assert_eq!(
        architecture(parse_assembly_argument(&too_long)),
        assembly(&too_long),
        "the host owns the 65-character refusal"
    );
    assert_eq!(
        architecture(parse_assembly_argument("A\u{0}B")),
        assembly("A\u{0}B"),
        "the host owns the control-character refusal"
    );
}

#[test]
fn the_session_assembly_method_routes_the_typed_line_to_the_host() {
    let session = session(Rc::new(FakeFiles {
        events: RefCell::new(Vec::new()),
    }));
    // A well-formed name is not refused by the local parser; it reaches the
    // host, which reports the missing selection (or the missing document).
    if let Err(error) = session.assembly_argument("Curtain Wall", "ASSEMBLY Curtain Wall") {
        assert!(!error.contains("assembly.name"), "{error}");
        assert!(!error.contains("assembly.payload"), "{error}");
    }
    // The empty name is passed through to the command layer, which owns the
    // `assembly.name` refusal.
    let error = session
        .assembly_argument("", "ASSEMBLY")
        .expect_err("an empty name is refused by the host");
    assert!(error.contains("assembly.name"), "{error}");
}
