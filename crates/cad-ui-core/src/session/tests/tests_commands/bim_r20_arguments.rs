//! Round-22 BIM typed line: `LEGENDREFRESH <name...>`.

#![allow(unused_imports, unused_macros)]
use super::super::super::*;
use super::super::test_support::*;
use cad_app::{ArchCommand, CommandId, CommandPayload, LegendRefreshInput};

use crate::session::commands::{ARGUMENT_SELECTORS, COMMAND_TABLE, LEGENDREFRESH_SELECTOR};
use crate::session::drawing_arguments::parse_legend_refresh_argument;

fn architecture(payload: CommandPayload) -> ArchCommand {
    match payload {
        CommandPayload::Architecture(arch) => arch,
        _ => panic!("expected an architecture payload"),
    }
}

#[test]
fn round22_selector_is_canonical_work_only_and_admitted_for_arguments() {
    let selector = LEGENDREFRESH_SELECTOR;
    let id = CommandId::LegendRefresh;
    assert_eq!(selector, "LEGENDREFRESH");
    assert_eq!(normalize_command(selector), Some(id));
    assert_eq!(normalize_command("legendrefresh"), Some(id));
    assert_eq!(canonical_command_name(selector), Some(selector));
    assert!(id.requires_work_mode(), "LEGENDREFRESH is Work-only");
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
        &ARGUMENT_SELECTORS[ARGUMENT_SELECTORS.len() - 13..ARGUMENT_SELECTORS.len() - 12],
        &[LEGENDREFRESH_SELECTOR][..],
        "the round-22 selector stays directly before the round-23 selector"
    );
}

#[test]
fn round22_typed_lines_split_their_selector_and_preserve_the_argument() {
    assert_eq!(
        typed_command_argument("LEGENDREFRESH Legend 1"),
        Some(("LEGENDREFRESH", "Legend 1"))
    );
    assert_eq!(
        typed_command_argument("legendrefresh Room Types"),
        Some(("LEGENDREFRESH", "Room Types"))
    );
    assert_eq!(
        typed_command_argument("LEGENDREFRESH Wall   Legend"),
        Some(("LEGENDREFRESH", "Wall   Legend"))
    );
    assert!(
        typed_command_argument("LEGENDREFRESH").is_none(),
        "the bare selector has no argument"
    );
}

#[test]
fn legend_refresh_parser_builds_the_exact_payload_and_trims_the_name() {
    assert_eq!(
        architecture(parse_legend_refresh_argument("Legend 1")),
        ArchCommand::LegendRefresh(LegendRefreshInput {
            name: "Legend 1".to_string(),
        })
    );
    assert_eq!(
        architecture(parse_legend_refresh_argument("  Room   Types  ")),
        ArchCommand::LegendRefresh(LegendRefreshInput {
            name: "Room   Types".to_string(),
        })
    );
    assert_eq!(
        architecture(parse_legend_refresh_argument("myLegend")),
        ArchCommand::LegendRefresh(LegendRefreshInput {
            name: "myLegend".to_string(),
        })
    );
    assert_eq!(
        architecture(parse_legend_refresh_argument("")),
        ArchCommand::LegendRefresh(LegendRefreshInput {
            name: String::new(),
        }),
        "the host owns the empty-name refusal"
    );
}

#[test]
fn the_session_legend_refresh_method_routes_the_typed_line_to_the_host() {
    let session = session(Rc::new(FakeFiles {
        events: RefCell::new(Vec::new()),
    }));
    // A well-formed name is not refused by the local parser; it reaches the
    // host, which reports the missing table (or the missing document).
    if let Err(error) = session.legend_refresh_argument("Legend 1", "LEGENDREFRESH Legend 1") {
        assert!(!error.contains("legendrefresh.name"), "{error}");
        assert!(!error.contains("legendrefresh.payload"), "{error}");
    }
    // The empty name is passed through to the command layer, which owns the
    // `legendrefresh.name` refusal.
    let error = session
        .legend_refresh_argument("", "LEGENDREFRESH")
        .expect_err("an empty name is refused by the host");
    assert!(error.contains("legendrefresh.name"), "{error}");
}
