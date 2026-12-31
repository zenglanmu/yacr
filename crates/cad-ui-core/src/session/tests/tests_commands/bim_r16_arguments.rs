//! Round-17 BIM typed lines: `KEYNOTELEADER <x> <y> <dx> <dy> <key>` and
//! `SPOTELEVATION <x> <y>`.

#![allow(unused_imports, unused_macros)]
use super::super::super::*;
use super::super::test_support::*;
use cad_app::{ArchCommand, CommandId, CommandPayload, KeynoteLeaderInput, SpotElevationInput};

use crate::session::commands::{ARGUMENT_SELECTORS, COMMAND_TABLE};
use crate::session::drawing_arguments::{
    parse_keynote_leader_argument, parse_spot_elevation_argument,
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
fn round17_selectors_are_canonical_work_only_and_admitted_for_arguments() {
    for (selector, id) in [
        ("KEYNOTELEADER", CommandId::KeynoteLeader),
        ("SPOTELEVATION", CommandId::SpotElevation),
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
    let round17 = &ARGUMENT_SELECTORS[ARGUMENT_SELECTORS.len() - 22..ARGUMENT_SELECTORS.len() - 20];
    assert_eq!(round17, &["KEYNOTELEADER", "SPOTELEVATION"][..]);
    let round18 = &ARGUMENT_SELECTORS[ARGUMENT_SELECTORS.len() - 20..ARGUMENT_SELECTORS.len() - 17];
    assert_eq!(round18, &["KEYNOTEKEY", "SETTYPE", "SPOTCOORDINATE"][..]);
    let round19 = &ARGUMENT_SELECTORS[ARGUMENT_SELECTORS.len() - 17..ARGUMENT_SELECTORS.len() - 16];
    assert_eq!(round19, &["DETAIL"][..]);
    let round20 = &ARGUMENT_SELECTORS[ARGUMENT_SELECTORS.len() - 16..ARGUMENT_SELECTORS.len() - 14];
    assert_eq!(round20, &["AREATAG", "SPACETAG"][..]);
    let round21 = &ARGUMENT_SELECTORS[ARGUMENT_SELECTORS.len() - 14..ARGUMENT_SELECTORS.len() - 13];
    assert_eq!(round21, &["SCHEDULEREFRESH"][..]);
    let round22 = &ARGUMENT_SELECTORS[ARGUMENT_SELECTORS.len() - 13..ARGUMENT_SELECTORS.len() - 12];
    assert_eq!(round22, &["LEGENDREFRESH"][..]);
}

#[test]
fn round17_typed_lines_split_their_selector_and_preserve_the_argument() {
    assert_eq!(
        typed_command_argument("KEYNOTELEADER 1 2 3 4 A1"),
        Some(("KEYNOTELEADER", "1 2 3 4 A1"))
    );
    assert_eq!(
        typed_command_argument("keynoteleader -1.5 +2 3.25 4 EW-1"),
        Some(("KEYNOTELEADER", "-1.5 +2 3.25 4 EW-1"))
    );
    assert_eq!(
        typed_command_argument("SPOTELEVATION 1 2"),
        Some(("SPOTELEVATION", "1 2"))
    );
    assert_eq!(
        typed_command_argument("spotelevation -1.5 +2"),
        Some(("SPOTELEVATION", "-1.5 +2"))
    );
    assert!(typed_command_argument("KEYNOTELEADER").is_none());
    assert!(typed_command_argument("SPOTELEVATION").is_none());
}

#[test]
fn keynote_leader_parser_takes_five_tokens_and_preserves_the_key_case() {
    for (argument, x, y, dx, dy, key) in [
        ("1 2 3 4 A1", 1.0, 2.0, 3.0, 4.0, "A1"),
        ("-1.5 +2 3.25 4 EW-1", -1.5, 2.0, 3.25, 4.0, "EW-1"),
        ("0 0 0 0 Aa-9_2", 0.0, 0.0, 0.0, 0.0, "Aa-9_2"),
        (
            "1000000 -1000000 1000000 1000000 K",
            1000000.0,
            -1000000.0,
            1000000.0,
            1000000.0,
            "K",
        ),
    ] {
        assert_eq!(
            architecture(
                parse_keynote_leader_argument(argument, &format!("KEYNOTELEADER {argument}"))
                    .expect(argument)
            ),
            ArchCommand::KeynoteLeader(KeynoteLeaderInput {
                x,
                y,
                dx,
                dy,
                key: key.to_string(),
            }),
            "{argument}"
        );
    }
    // 64 characters is accepted; the 65-character key is refused by the host
    // bound at the parser as well.
    let max_key = "K".repeat(64);
    assert_eq!(
        architecture(
            parse_keynote_leader_argument(
                &format!("1 2 3 4 {max_key}"),
                &format!("KEYNOTELEADER 1 2 3 4 {max_key}")
            )
            .expect("64-character key")
        ),
        ArchCommand::KeynoteLeader(KeynoteLeaderInput {
            x: 1.0,
            y: 2.0,
            dx: 3.0,
            dy: 4.0,
            key: max_key.clone(),
        })
    );
    let long_key = "K".repeat(65);
    let reason = refusal(
        parse_keynote_leader_argument(
            &format!("1 2 3 4 {long_key}"),
            &format!("KEYNOTELEADER 1 2 3 4 {long_key}"),
        ),
        &long_key,
    );
    assert!(
        reason.starts_with("keynoteleader.key"),
        "{long_key:?}: {reason}"
    );
    for argument in [
        "",
        "1 2 3 4",
        "1 2 3",
        "1 2 3 4 A B",
        "1 2 3 4 A1 extra",
        "x 2 3 4 A1",
        "1 y 3 4 A1",
        "1 2 x 4 A1",
        "1 2 3 y A1",
        "NaN 2 3 4 A1",
    ] {
        let reason = refusal(
            parse_keynote_leader_argument(argument, &format!("KEYNOTELEADER {argument}")),
            argument,
        );
        assert!(
            reason.starts_with("keynoteleader.payload"),
            "{argument}: {reason}"
        );
    }
    let control = "1 2 3 4 A\u{0007}";
    let reason = refusal(
        parse_keynote_leader_argument(control, &format!("KEYNOTELEADER {control}")),
        control,
    );
    assert!(
        reason.starts_with("keynoteleader.key"),
        "{control:?}: {reason}"
    );
}

#[test]
fn spot_elevation_parser_takes_exactly_two_signed_decimals() {
    for (argument, x, y) in [
        ("1 2", 1.0, 2.0),
        ("-1.5 +2", -1.5, 2.0),
        ("0 0", 0.0, 0.0),
        ("1000000 -1000000", 1000000.0, -1000000.0),
    ] {
        assert_eq!(
            architecture(
                parse_spot_elevation_argument(argument, &format!("SPOTELEVATION {argument}"))
                    .expect(argument)
            ),
            ArchCommand::SpotElevation(SpotElevationInput { x, y }),
            "{argument}"
        );
    }
    for argument in ["", "1", "1 2 3", "x 2", "1 y", "NaN 2", "1 2x", "1.5.2 3"] {
        let reason = refusal(
            parse_spot_elevation_argument(argument, &format!("SPOTELEVATION {argument}")),
            argument,
        );
        assert!(
            reason.starts_with("spotelevation.payload"),
            "{argument}: {reason}"
        );
    }
}

#[test]
fn the_session_round17_argument_methods_route_their_typed_lines() {
    let session = session(Rc::new(FakeFiles {
        events: RefCell::new(Vec::new()),
    }));
    if let Err(error) = session.keynote_leader_argument("1 2 3 4 A1", "KEYNOTELEADER 1 2 3 4 A1") {
        assert!(!error.starts_with("keynoteleader."), "{error}");
    }
    if let Err(error) = session.spot_elevation_argument("1 2", "SPOTELEVATION 1 2") {
        assert!(!error.starts_with("spotelevation."), "{error}");
    }
    let error = session
        .keynote_leader_argument("1 2 3 4", "KEYNOTELEADER 1 2 3 4")
        .expect_err("a missing key is refused");
    assert!(error.starts_with("keynoteleader.payload"), "{error}");
    let error = session
        .spot_elevation_argument("1", "SPOTELEVATION 1")
        .expect_err("a missing coordinate is refused");
    assert!(error.starts_with("spotelevation.payload"), "{error}");
}
