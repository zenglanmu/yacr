//! Typed-argument contracts for the round-3 BIM selectors (`PLATE`, `BOLTS`,
//! `WELDS`) and the read-only `CHECKSYSTEMS` / `SYSTEMBROWSER` commands.

#![allow(unused_imports, unused_macros)]
use super::super::super::*;
use super::super::test_support::*;
use cad_app::{ArchCommand, BoltsInput, CommandId, CommandPayload, PlateInput, WeldsInput};
use cad_domain::Point3;

use crate::session::drawing_arguments::{
    parse_bolts_argument, parse_plate_argument, parse_welds_argument,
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

fn point(x: f64, y: f64, z: f64) -> Point3 {
    Point3 { x, y, z }
}

#[test]
fn the_round_three_selectors_are_canonical_and_argument_forms_are_split() {
    for (selector, id) in [
        ("PLATE", CommandId::Plate),
        ("BOLTS", CommandId::Bolts),
        ("WELDS", CommandId::Welds),
    ] {
        assert_eq!(normalize_command(selector), Some(id), "{selector}");
        assert_eq!(
            canonical_command_name(selector),
            Some(selector),
            "{selector}"
        );
        assert!(
            typed_command_argument(selector).is_none(),
            "{selector}: a bare selector has no argument split"
        );
        assert!(
            crate::session::commands::ARGUMENT_SELECTORS.contains(&selector),
            "{selector}: selector is admitted for typed arguments"
        );
    }
    // The two read-only reports take no argument: bare names only.
    assert_eq!(
        normalize_command("CHECKSYSTEMS"),
        Some(CommandId::CheckSystems)
    );
    assert_eq!(
        normalize_command("SYSTEMBROWSER"),
        Some(CommandId::SystemBrowser)
    );
    assert_eq!(
        crate::session::commands::ARGUMENT_SELECTORS.contains(&"CHECKSYSTEMS"),
        false
    );
    assert_eq!(
        crate::session::commands::ARGUMENT_SELECTORS.contains(&"SYSTEMBROWSER"),
        false
    );
    assert_eq!(
        typed_command_argument("PLATE 0 0 4 2 0.25 Plate A"),
        Some(("PLATE", "0 0 4 2 0.25 Plate A"))
    );
    assert_eq!(
        typed_command_argument("BOLTS 0 0 4 0 1 0.5 1 3 Bolt row"),
        Some(("BOLTS", "0 0 4 0 1 0.5 1 3 Bolt row"))
    );
    assert_eq!(
        typed_command_argument("WELDS 0 0 0 2 0 0 0.5 Weld A"),
        Some(("WELDS", "0 0 0 2 0 0 0.5 Weld A"))
    );
    assert_eq!(typed_command_argument("platex"), None);
}

#[test]
fn the_line_parsers_build_the_exact_architecture_payload() {
    assert_eq!(
        architecture(parse_plate_argument("0 0 4 2 0.25 Plate A", "PLATE ...").expect("plate")),
        ArchCommand::Plate(PlateInput {
            first: point(0.0, 0.0, 0.0),
            second: point(4.0, 2.0, 0.0),
            thickness: 0.25,
            name: Some("Plate A".into()),
        })
    );
    assert_eq!(
        architecture(parse_plate_argument("-1 -2 3 4 0.5", "PLATE ...").expect("plate")),
        ArchCommand::Plate(PlateInput {
            first: point(-1.0, -2.0, 0.0),
            second: point(3.0, 4.0, 0.0),
            thickness: 0.5,
            name: None,
        })
    );
    assert_eq!(
        architecture(
            parse_bolts_argument("0 0 4 0 1 0.5 1 3 Bolt row", "BOLTS ...").expect("bolts")
        ),
        ArchCommand::Bolts(BoltsInput {
            start: point(0.0, 0.0, 1.0),
            end: point(4.0, 0.0, 1.0),
            diameter: 0.5,
            length: 1.0,
            count: 3,
            name: Some("Bolt row".into()),
        })
    );
    assert_eq!(
        architecture(
            parse_bolts_argument("-2 -1 2 3 -0.5 0.25 0.75 1", "BOLTS ...").expect("single bolt")
        ),
        ArchCommand::Bolts(BoltsInput {
            start: point(-2.0, -1.0, -0.5),
            end: point(2.0, 3.0, -0.5),
            diameter: 0.25,
            length: 0.75,
            count: 1,
            name: None,
        })
    );
    assert_eq!(
        architecture(parse_welds_argument("0 0 0 2 0 0 0.5 Weld A", "WELDS ...").expect("welds")),
        ArchCommand::Welds(WeldsInput {
            start: point(0.0, 0.0, 0.0),
            end: point(2.0, 0.0, 0.0),
            leg: 0.5,
            name: Some("Weld A".into()),
        })
    );
    assert_eq!(
        architecture(parse_welds_argument("1 2 -3 -1 0 2 0.25", "WELDS ...").expect("welds")),
        ArchCommand::Welds(WeldsInput {
            start: point(1.0, 2.0, -3.0),
            end: point(-1.0, 0.0, 2.0),
            leg: 0.25,
            name: None,
        })
    );
}

#[test]
fn the_line_parsers_refuse_malformed_lines_by_name() {
    assert!(
        refusal(parse_plate_argument("0 0 4 2", "PLATE ..."), "plate")
            .starts_with("plate.payload:")
    );
    assert!(
        refusal(parse_plate_argument("0 0 4 x 0.25", "PLATE ..."), "plate")
            .starts_with("plate.payload:")
    );
    assert!(refusal(
        parse_bolts_argument("0 0 4 0 1 0.5 1", "BOLTS ..."),
        "bolts"
    )
    .starts_with("bolts.payload:"));
    assert!(refusal(
        parse_bolts_argument("0 0 4 0 x 0.5 1 3", "BOLTS ..."),
        "bolts"
    )
    .starts_with("bolts.payload:"));
    assert!(refusal(
        parse_bolts_argument("0 0 4 0 1 0.5 1 0", "BOLTS ..."),
        "zero count"
    )
    .starts_with("bolts.payload: the bolt count must be positive"));
    assert!(refusal(
        parse_bolts_argument("0 0 4 0 1 0.5 1 -3", "BOLTS ..."),
        "negative count"
    )
    .starts_with("bolts.payload: the bolt count is not a positive integer"));
    assert!(refusal(
        parse_bolts_argument("0 0 4 0 1 0.5 1 99999999999999999999999999", "BOLTS ..."),
        "huge count"
    )
    .starts_with("bolts.payload: the bolt count is out of range"));
    assert!(
        refusal(parse_welds_argument("0 0 0 2 0 0", "WELDS ..."), "welds")
            .starts_with("welds.payload:")
    );
    assert!(refusal(
        parse_welds_argument("0 0 0 2 0 0 five", "WELDS ..."),
        "welds"
    )
    .starts_with("welds.payload:"));
}
