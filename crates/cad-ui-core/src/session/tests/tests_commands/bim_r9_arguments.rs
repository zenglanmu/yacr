//! Round-9 BIM worksharing typed lines: `WORKSETS <name> [ASSIGN]`, `SYNC` and
//! `RELOADLATEST`.

#![allow(unused_imports, unused_macros)]
use super::super::super::*;
use super::super::test_support::*;
use cad_app::{ArchCommand, CommandId, CommandPayload, WorksetsInput};

use crate::session::drawing_arguments::{
    parse_reload_latest_argument, parse_sync_argument, parse_worksets_argument,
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
fn the_worksharing_selectors_are_canonical_and_argument_forms_are_split() {
    for (selector, id) in [
        ("WORKSETS", CommandId::Worksets),
        ("SYNC", CommandId::Sync),
        ("RELOADLATEST", CommandId::ReloadLatest),
    ] {
        assert_eq!(normalize_command(selector), Some(id), "{selector}");
        assert_eq!(
            canonical_command_name(selector),
            Some(selector),
            "{selector}"
        );
        assert!(id.requires_work_mode(), "{selector}: Work-only");
        assert!(
            crate::session::commands::ARGUMENT_SELECTORS.contains(&selector),
            "{selector}: selector is admitted for typed arguments"
        );
    }
    assert_eq!(
        typed_command_argument("WORKSETS Team A"),
        Some(("WORKSETS", "Team A"))
    );
    assert_eq!(
        typed_command_argument("WORKSETS Team A ASSIGN"),
        Some(("WORKSETS", "Team A ASSIGN"))
    );
    assert_eq!(typed_command_argument("SYNC extra"), Some(("SYNC", "extra")));
    assert_eq!(
        typed_command_argument("RELOADLATEST extra"),
        Some(("RELOADLATEST", "extra"))
    );
    assert!(typed_command_argument("SYNC").is_none());
    assert!(typed_command_argument("RELOADLATEST").is_none());
    assert!(typed_command_argument("worksetsx").is_none());
}

#[test]
fn the_worksets_parser_keeps_names_with_spaces_and_parses_the_trailing_assign() {
    assert_eq!(
        architecture(
            parse_worksets_argument("Team A", "WORKSETS Team A").expect("spaced name")
        ),
        ArchCommand::Worksets(WorksetsInput {
            name: "Team A".into(),
            assign: false,
        })
    );
    assert_eq!(
        architecture(
            parse_worksets_argument("  Team A  ", "WORKSETS   Team A  ").expect("trimmed name")
        ),
        ArchCommand::Worksets(WorksetsInput {
            name: "Team A".into(),
            assign: false,
        })
    );
    assert_eq!(
        architecture(
            parse_worksets_argument("Structural Team ASSIGN", "WORKSETS Structural Team ASSIGN")
                .expect("assign")
        ),
        ArchCommand::Worksets(WorksetsInput {
            name: "Structural Team".into(),
            assign: true,
        })
    );
    assert_eq!(
        architecture(
            parse_worksets_argument("Team A assign", "WORKSETS Team A assign")
                .expect("case-insensitive assign")
        ),
        ArchCommand::Worksets(WorksetsInput {
            name: "Team A".into(),
            assign: true,
        })
    );
}

#[test]
fn empty_worksets_names_and_non_empty_sync_or_reload_tails_are_refused() {
    for (argument, text) in [
        ("", "WORKSETS"),
        ("   ", "WORKSETS   "),
        ("ASSIGN", "WORKSETS ASSIGN"),
        ("assign", "WORKSETS assign"),
    ] {
        let reason = refusal(parse_worksets_argument(argument, text), argument);
        assert!(reason.starts_with("worksets.name"), "{reason}");
    }
    for (argument, text) in [
        ("", "SYNC"),
        ("   ", "SYNC   "),
    ] {
        assert_eq!(
            architecture(parse_sync_argument(argument, text).expect("bare sync")),
            ArchCommand::Sync
        );
    }
    for (argument, text) in [
        ("extra", "SYNC extra"),
        ("1", "SYNC 1"),
    ] {
        let reason = refusal(parse_sync_argument(argument, text), argument);
        assert!(reason.starts_with("sync.payload"), "{reason}");
    }
    for (argument, text) in [
        ("", "RELOADLATEST"),
        ("   ", "RELOADLATEST   "),
    ] {
        assert_eq!(
            architecture(parse_reload_latest_argument(argument, text).expect("bare reload")),
            ArchCommand::ReloadLatest
        );
    }
    for (argument, text) in [
        ("extra", "RELOADLATEST extra"),
        ("NOW", "RELOADLATEST NOW"),
    ] {
        let reason = refusal(parse_reload_latest_argument(argument, text), argument);
        assert!(reason.starts_with("reloadlatest.payload"), "{reason}");
    }
}

#[test]
fn bare_sync_and_reload_latest_dispatch_the_typed_unit_payload() {
    let session = session(Rc::new(FakeFiles {
        events: RefCell::new(Vec::new()),
    }));
    // Bare `SYNC`/`RELOADLATEST` must reach the application as
    // `ArchCommand::Sync` / `ArchCommand::ReloadLatest` (the demo document has
    // no worksets record, so the host answers `worksets.not_configured`; what
    // matters is that the payload-free `sync.payload`/`reloadlatest.payload`
    // refusal does not fire).
    for (command, marker) in [
        ("SYNC", "sync.payload"),
        ("RELOADLATEST", "reloadlatest.payload"),
    ] {
        if let Err(error) = session.command(command) {
            assert!(
                !error.contains(marker),
                "bare {command} reaches the application with a typed payload: {error}"
            );
        }
        let error = session
            .command(&format!("{command} extra"))
            .expect_err("a non-empty argument is refused");
        assert!(error.contains(marker), "{command}: {error}");
    }
}

#[test]
fn the_session_worksharing_argument_methods_route_their_typed_lines() {
    let session = session(Rc::new(FakeFiles {
        events: RefCell::new(Vec::new()),
    }));
    let error = session
        .worksets_argument("", "WORKSETS")
        .expect_err("an empty name is refused");
    assert!(error.starts_with("worksets.name"), "{error}");
    // A valid line reaches the host: the local parser must not refuse it.
    if let Err(error) = session.worksets_argument("Team A", "WORKSETS Team A") {
        assert!(
            !error.starts_with("worksets.name") && !error.starts_with("worksets.payload"),
            "valid WORKSETS reached the host: {error}"
        );
    }
    for (result, marker) in [
        (session.sync_argument("", "SYNC"), "sync.payload"),
        (
            session.reload_latest_argument("", "RELOADLATEST"),
            "reloadlatest.payload",
        ),
    ] {
        if let Err(error) = result {
            assert!(
                !error.contains(marker),
                "bare line reached the host with its typed payload: {error}"
            );
        }
    }
    let error = session
        .sync_argument("extra", "SYNC extra")
        .expect_err("sync takes no argument");
    assert!(error.starts_with("sync.payload"), "{error}");
    let error = session
        .reload_latest_argument("extra", "RELOADLATEST extra")
        .expect_err("reload latest takes no argument");
    assert!(error.starts_with("reloadlatest.payload"), "{error}");
}
