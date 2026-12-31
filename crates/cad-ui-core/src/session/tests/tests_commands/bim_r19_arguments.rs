//! Round-21 BIM typed line: `SCHEDULEREFRESH <name...>`.

#![allow(unused_imports, unused_macros)]
use super::super::super::*;
use super::super::test_support::*;
use cad_app::{ArchCommand, CommandId, CommandPayload, ScheduleRefreshInput};

use crate::session::commands::{ARGUMENT_SELECTORS, COMMAND_TABLE, SCHEDULEREFRESH_SELECTOR};
use crate::session::drawing_arguments::parse_schedule_refresh_argument;

fn architecture(payload: CommandPayload) -> ArchCommand {
    match payload {
        CommandPayload::Architecture(arch) => arch,
        _ => panic!("expected an architecture payload"),
    }
}

#[test]
fn round21_selector_is_canonical_work_only_and_admitted_for_arguments() {
    let selector = SCHEDULEREFRESH_SELECTOR;
    let id = CommandId::ScheduleRefresh;
    assert_eq!(selector, "SCHEDULEREFRESH");
    assert_eq!(normalize_command(selector), Some(id));
    assert_eq!(normalize_command("schedulerefresh"), Some(id));
    assert_eq!(canonical_command_name(selector), Some(selector));
    assert!(id.requires_work_mode(), "SCHEDULEREFRESH is Work-only");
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
        &ARGUMENT_SELECTORS[ARGUMENT_SELECTORS.len() - 12..ARGUMENT_SELECTORS.len() - 11],
        &[SCHEDULEREFRESH_SELECTOR][..],
        "the round-21 selector stays directly before the round-22 selector"
    );
}

#[test]
fn round21_typed_lines_split_their_selector_and_preserve_the_argument() {
    assert_eq!(
        typed_command_argument("SCHEDULEREFRESH Schedule 1"),
        Some(("SCHEDULEREFRESH", "Schedule 1"))
    );
    assert_eq!(
        typed_command_argument("schedulerefresh Level 1"),
        Some(("SCHEDULEREFRESH", "Level 1"))
    );
    assert_eq!(
        typed_command_argument("SCHEDULEREFRESH Wall   Schedule"),
        Some(("SCHEDULEREFRESH", "Wall   Schedule"))
    );
    assert!(
        typed_command_argument("SCHEDULEREFRESH").is_none(),
        "the bare selector has no argument"
    );
}

#[test]
fn schedule_refresh_parser_builds_the_exact_payload_and_trims_the_name() {
    assert_eq!(
        architecture(parse_schedule_refresh_argument("Level 1")),
        ArchCommand::ScheduleRefresh(ScheduleRefreshInput {
            name: "Level 1".to_string(),
        })
    );
    assert_eq!(
        architecture(parse_schedule_refresh_argument("  Wall   Schedule  ")),
        ArchCommand::ScheduleRefresh(ScheduleRefreshInput {
            name: "Wall   Schedule".to_string(),
        })
    );
    assert_eq!(
        architecture(parse_schedule_refresh_argument("mySchedule")),
        ArchCommand::ScheduleRefresh(ScheduleRefreshInput {
            name: "mySchedule".to_string(),
        })
    );
    assert_eq!(
        architecture(parse_schedule_refresh_argument("")),
        ArchCommand::ScheduleRefresh(ScheduleRefreshInput {
            name: String::new(),
        }),
        "the host owns the empty-name refusal"
    );
}

#[test]
fn the_session_schedule_refresh_method_routes_the_typed_line_to_the_host() {
    let session = session(Rc::new(FakeFiles {
        events: RefCell::new(Vec::new()),
    }));
    // A well-formed name is not refused by the local parser; it reaches the
    // host, which reports the missing table (or the missing document).
    if let Err(error) =
        session.schedule_refresh_argument("Schedule 1", "SCHEDULEREFRESH Schedule 1")
    {
        assert!(!error.contains("schedulerefresh.name"), "{error}");
        assert!(!error.contains("schedulerefresh.payload"), "{error}");
    }
    // The empty name is passed through to the command layer, which owns the
    // `schedulerefresh.name` refusal.
    let error = session
        .schedule_refresh_argument("", "SCHEDULEREFRESH")
        .expect_err("an empty name is refused by the host");
    assert!(error.contains("schedulerefresh.name"), "{error}");
}
