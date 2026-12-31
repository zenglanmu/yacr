//! Round-52 BIM typed line: `ASSEMBLYVIEW <name...>`.
//!
//! The remaining tokens join with one space and trim; inner spaces and case
//! are preserved and quotes are ordinary characters. The host owns the name
//! validation (`assemblyview.name`: `1..=64` characters without control
//! characters), so the parser passes an empty, 65-character or control-bearing
//! name through unchanged and the session dispatches it to the host.

#![allow(unused_imports, unused_macros)]
use super::super::super::*;
use super::super::test_support::*;
use cad_app::{ArchCommand, AssemblyViewInput, CommandId, CommandPayload};

use crate::session::commands::{
    ARGUMENT_SELECTORS, ASSEMBLYVIEW_SELECTOR, COMMAND_TABLE, CURTAINGRID_SELECTOR,
};
use crate::session::drawing_arguments::parse_assemblyview_argument;

fn architecture(payload: CommandPayload) -> ArchCommand {
    match payload {
        CommandPayload::Architecture(arch) => arch,
        _ => panic!("expected an architecture payload"),
    }
}

fn assembly_view(name: &str) -> ArchCommand {
    ArchCommand::AssemblyView(AssemblyViewInput {
        name: name.to_string(),
    })
}

#[test]
fn round52_selector_is_canonical_work_only_and_admitted_for_arguments() {
    let selector = ASSEMBLYVIEW_SELECTOR;
    let id = CommandId::AssemblyView;
    assert_eq!(selector, "ASSEMBLYVIEW");
    assert_eq!(normalize_command(selector), Some(id));
    assert_eq!(normalize_command("assemblyview"), Some(id));
    assert_eq!(normalize_command(" assembly view "), None);
    assert_eq!(canonical_command_name(selector), Some(selector));
    assert!(id.requires_work_mode(), "ASSEMBLYVIEW is Work-only");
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
fn round52_selector_is_appended_after_curtain_grid() {
    let len = ARGUMENT_SELECTORS.len();
    // VIEWBASE/VIEWPROJ (round 60) append after ASSEMBLYVIEW.
    assert_eq!(
        &ARGUMENT_SELECTORS[len - 2..],
        &["VIEWBASE", "VIEWPROJ"][..]
    );
    assert_eq!(
        &ARGUMENT_SELECTORS[len - 3..len - 2],
        &[ASSEMBLYVIEW_SELECTOR][..]
    );
    assert_eq!(
        &ARGUMENT_SELECTORS[len - 4..len - 3],
        &[CURTAINGRID_SELECTOR][..]
    );
    assert_eq!(&ARGUMENT_SELECTORS[len - 5..len - 4], &["MULLIONH"][..]);
}

#[test]
fn round52_typed_line_splits_its_selector_and_preserves_the_argument() {
    assert_eq!(
        typed_command_argument("ASSEMBLYVIEW Curtain Wall"),
        Some(("ASSEMBLYVIEW", "Curtain Wall"))
    );
    assert_eq!(
        typed_command_argument("assemblyview Assembly 1"),
        Some(("ASSEMBLYVIEW", "Assembly 1"))
    );
    assert_eq!(
        typed_command_argument("ASSEMBLYVIEW   Curtain   Wall "),
        Some(("ASSEMBLYVIEW", "Curtain   Wall")),
        "inner whitespace runs are kept; the separator and trailing whitespace are trimmed"
    );
    assert!(
        typed_command_argument("ASSEMBLYVIEW").is_none(),
        "the bare selector has no argument"
    );
    assert!(typed_command_argument("ASSEMBLYVIEWX Curtain").is_none());
}

#[test]
fn assemblyview_parser_builds_the_exact_payload() {
    // The payload is always the architecture AssemblyView variant, never a
    // generic VIEW or ASSEMBLY payload.
    assert_eq!(
        architecture(parse_assemblyview_argument("Assembly 1")),
        assembly_view("Assembly 1")
    );
    assert_eq!(
        architecture(parse_assemblyview_argument("  Curtain   Wall  Assembly  ")),
        assembly_view("Curtain Wall Assembly"),
        "tokens join with one space and the ends are trimmed"
    );
    assert_eq!(
        architecture(parse_assemblyview_argument("myAssembly")),
        assembly_view("myAssembly"),
        "case is preserved"
    );
    assert_eq!(
        architecture(parse_assemblyview_argument("A-1 / B.2")),
        assembly_view("A-1 / B.2"),
        "punctuation is kept verbatim"
    );
    assert_eq!(
        architecture(parse_assemblyview_argument(r#""Acme" "Tower""#)),
        assembly_view(r#""Acme" "Tower""#),
        "quotes are ordinary characters"
    );
    assert_eq!(
        architecture(parse_assemblyview_argument(
            "ASSEMBLY ASSEMBLYDELETE ASSEMBLYVIEW VIEW"
        )),
        assembly_view("ASSEMBLY ASSEMBLYDELETE ASSEMBLYVIEW VIEW"),
        "keyword-looking words stay name text"
    );
    let max = "A".repeat(64);
    assert_eq!(
        architecture(parse_assemblyview_argument(&max)),
        assembly_view(&max),
        "the 64-character boundary is passed through"
    );
}

#[test]
fn assemblyview_parser_passes_invalid_names_to_the_host() {
    assert_eq!(
        architecture(parse_assemblyview_argument("")),
        assembly_view(""),
        "the host owns the empty-name refusal"
    );
    assert_eq!(
        architecture(parse_assemblyview_argument("   ")),
        assembly_view(""),
        "a whitespace-only name trims to empty and is refused by the host"
    );
    let too_long = "A".repeat(65);
    assert_eq!(
        architecture(parse_assemblyview_argument(&too_long)),
        assembly_view(&too_long),
        "the host owns the 65-character refusal"
    );
    assert_eq!(
        architecture(parse_assemblyview_argument("A\u{0}B")),
        assembly_view("A\u{0}B"),
        "the host owns the control-character refusal"
    );
    assert_eq!(
        architecture(parse_assemblyview_argument("A\u{9f}B")),
        assembly_view("A\u{9f}B"),
        "C1 controls also pass through to the host"
    );
}

#[test]
fn the_session_assemblyview_method_routes_the_typed_line_to_the_host() {
    let session = session(Rc::new(FakeFiles {
        events: RefCell::new(Vec::new()),
    }));
    // A well-formed name is not refused by the local parser; it reaches the
    // host, which reports the missing document or assembly lookup.
    if let Err(error) = session.assemblyview_argument("Curtain Wall", "ASSEMBLYVIEW Curtain Wall") {
        assert!(!error.contains("assemblyview.name"), "{error}");
        assert!(!error.contains("assemblyview.payload"), "{error}");
    }
    // The empty name is passed through to the command layer, which owns the
    // `assemblyview.name` refusal.
    let error = session
        .assemblyview_argument("", "ASSEMBLYVIEW")
        .expect_err("an empty name is refused by the host");
    assert!(error.contains("assemblyview.name"), "{error}");
}
