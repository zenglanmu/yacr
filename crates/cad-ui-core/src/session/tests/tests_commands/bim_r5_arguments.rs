//! Typed-argument contracts for the round-5 BIM selectors (`PRECASTELEMENT`,
//! `PRECASTREBAR`, `PRECASTCONNECTION`, `PRECASTSEGMENT`, `SITESPLIT`).

#![allow(unused_imports, unused_macros)]
use super::super::super::*;
use super::super::test_support::*;
use cad_app::{
    ArchCommand, CommandId, CommandPayload, PrecastConnectionInput, PrecastElementInput,
    PrecastSegmentInput, RebarInput, SiteSplitInput,
};
use cad_domain::Point3;

use crate::session::drawing_arguments::{
    parse_precast_connection_argument, parse_precast_element_argument,
    parse_precast_rebar_argument, parse_precast_segment_argument, parse_site_split_argument,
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
fn the_round_five_selectors_are_canonical_and_argument_forms_are_split() {
    for (selector, id) in [
        ("PRECASTELEMENT", CommandId::PrecastElement),
        ("PRECASTREBAR", CommandId::PrecastRebar),
        ("PRECASTCONNECTION", CommandId::PrecastConnection),
        ("PRECASTSEGMENT", CommandId::PrecastSegment),
        ("SITESPLIT", CommandId::SiteSplit),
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
    assert_eq!(
        typed_command_argument("PRECASTELEMENT 0 0 4 0 0.25 3 Precast A"),
        Some(("PRECASTELEMENT", "0 0 4 0 0.25 3 Precast A"))
    );
    assert_eq!(
        typed_command_argument("PRECASTREBAR 0 0 0 4 0 0 0.02 Bar A"),
        Some(("PRECASTREBAR", "0 0 0 4 0 0 0.02 Bar A"))
    );
    assert_eq!(
        typed_command_argument("PRECASTCONNECTION 1 2 3 0.5 Joint A"),
        Some(("PRECASTCONNECTION", "1 2 3 0.5 Joint A"))
    );
    assert_eq!(
        typed_command_argument("PRECASTSEGMENT 0 0 4 0 3 0.25 1.5 Seg A"),
        Some(("PRECASTSEGMENT", "0 0 4 0 3 0.25 1.5 Seg A"))
    );
    assert_eq!(
        typed_command_argument("SITESPLIT 0 0 4 0 Site A"),
        Some(("SITESPLIT", "0 0 4 0 Site A"))
    );
    assert_eq!(typed_command_argument("precastelementx"), None);
}

#[test]
fn the_line_parsers_build_the_exact_architecture_payload() {
    assert_eq!(
        architecture(
            parse_precast_element_argument("0 0 4 2 0.25 3 Precast A", "PRECASTELEMENT ...")
                .expect("precast element")
        ),
        ArchCommand::PrecastElement(PrecastElementInput {
            first: point(0.0, 0.0, 0.0),
            second: point(4.0, 2.0, 0.0),
            thickness: 0.25,
            height: 3.0,
            name: Some("Precast A".into()),
        })
    );
    assert_eq!(
        architecture(
            parse_precast_element_argument("-1 -2 3 4 0.5 2.5", "PRECASTELEMENT ...")
                .expect("unnamed element")
        ),
        ArchCommand::PrecastElement(PrecastElementInput {
            first: point(-1.0, -2.0, 0.0),
            second: point(3.0, 4.0, 0.0),
            thickness: 0.5,
            height: 2.5,
            name: None,
        })
    );
    assert_eq!(
        architecture(
            parse_precast_rebar_argument("0 0 1 4 0 1 0.02 Rebar A", "PRECASTREBAR ...")
                .expect("precast rebar")
        ),
        ArchCommand::PrecastRebar(RebarInput {
            start: point(0.0, 0.0, 1.0),
            end: point(4.0, 0.0, 1.0),
            diameter: 0.02,
            name: Some("Rebar A".into()),
        })
    );
    assert_eq!(
        architecture(
            parse_precast_rebar_argument("0 0 0 0 0 4 0.5", "PRECASTREBAR ...")
                .expect("unnamed vertical bar")
        ),
        ArchCommand::PrecastRebar(RebarInput {
            start: point(0.0, 0.0, 0.0),
            end: point(0.0, 0.0, 4.0),
            diameter: 0.5,
            name: None,
        })
    );
    assert_eq!(
        architecture(
            parse_precast_connection_argument("1 2 3 0.5 Joint A", "PRECASTCONNECTION ...")
                .expect("precast connection")
        ),
        ArchCommand::PrecastConnection(PrecastConnectionInput {
            center: point(1.0, 2.0, 3.0),
            size: 0.5,
            name: Some("Joint A".into()),
        })
    );
    assert_eq!(
        architecture(
            parse_precast_connection_argument("-1 -2 -3 0.25", "PRECASTCONNECTION ...")
                .expect("unnamed connection")
        ),
        ArchCommand::PrecastConnection(PrecastConnectionInput {
            center: point(-1.0, -2.0, -3.0),
            size: 0.25,
            name: None,
        })
    );
    assert_eq!(
        architecture(
            parse_precast_segment_argument("0 0 4 0 3 0.25 1.5 Seg A", "PRECASTSEGMENT ...")
                .expect("precast segment")
        ),
        ArchCommand::PrecastSegment(PrecastSegmentInput {
            start: point(0.0, 0.0, 0.0),
            end: point(4.0, 0.0, 0.0),
            count: 3,
            thickness: 0.25,
            height: 1.5,
            name: Some("Seg A".into()),
        })
    );
    assert_eq!(
        architecture(
            parse_precast_segment_argument("-1 -2 3 4 1 0.5 2.5", "PRECASTSEGMENT ...")
                .expect("single unnamed segment")
        ),
        ArchCommand::PrecastSegment(PrecastSegmentInput {
            start: point(-1.0, -2.0, 0.0),
            end: point(3.0, 4.0, 0.0),
            count: 1,
            thickness: 0.5,
            height: 2.5,
            name: None,
        })
    );
    assert_eq!(
        architecture(
            parse_site_split_argument("0 0 4 0 Site A", "SITESPLIT ...").expect("site split")
        ),
        ArchCommand::SiteSplit(SiteSplitInput {
            first: point(0.0, 0.0, 0.0),
            second: point(4.0, 0.0, 0.0),
            name: Some("Site A".into()),
        })
    );
    assert_eq!(
        architecture(
            parse_site_split_argument("-1 -2 3 4", "SITESPLIT ...").expect("unnamed split")
        ),
        ArchCommand::SiteSplit(SiteSplitInput {
            first: point(-1.0, -2.0, 0.0),
            second: point(3.0, 4.0, 0.0),
            name: None,
        })
    );
}

#[test]
fn the_line_parsers_refuse_malformed_lines_by_name() {
    assert!(refusal(
        parse_precast_element_argument("0 0 4 2 0.25", "PRECASTELEMENT ..."),
        "element"
    )
    .starts_with("precastelement.payload:"));
    assert!(refusal(
        parse_precast_element_argument("0 0 4 x 0.25 3", "PRECASTELEMENT ..."),
        "element"
    )
    .starts_with("precastelement.payload:"));
    assert!(refusal(
        parse_precast_rebar_argument("0 0 0 4 0 0", "PRECASTREBAR ..."),
        "rebar"
    )
    .starts_with("precastrebar.payload:"));
    assert!(refusal(
        parse_precast_rebar_argument("0 0 0 4 0 0 nope", "PRECASTREBAR ..."),
        "rebar"
    )
    .starts_with("precastrebar.payload:"));
    assert!(refusal(
        parse_precast_connection_argument("1 2 3", "PRECASTCONNECTION ..."),
        "connection"
    )
    .starts_with("precastconnection.payload:"));
    assert!(refusal(
        parse_precast_connection_argument("1 2 3 wide", "PRECASTCONNECTION ..."),
        "connection"
    )
    .starts_with("precastconnection.payload:"));
    assert!(refusal(
        parse_precast_segment_argument("0 0 4 0 3 0.25", "PRECASTSEGMENT ..."),
        "segment"
    )
    .starts_with("precastsegment.payload:"));
    assert!(refusal(
        parse_precast_segment_argument("0 0 4 0 3 0.25 wide", "PRECASTSEGMENT ..."),
        "segment"
    )
    .starts_with("precastsegment.payload:"));
    assert!(refusal(
        parse_precast_segment_argument("0 0 4 0 0 0.25 1.5", "PRECASTSEGMENT ..."),
        "zero count"
    )
    .starts_with("precastsegment.payload: the segment count must be positive"));
    assert!(refusal(
        parse_precast_segment_argument("0 0 4 0 -3 0.25 1.5", "PRECASTSEGMENT ..."),
        "negative count"
    )
    .starts_with("precastsegment.payload: the segment count is not a positive integer"));
    assert!(refusal(
        parse_precast_segment_argument("0 0 4 0 x 0.25 1.5", "PRECASTSEGMENT ..."),
        "non-numeric count"
    )
    .starts_with("precastsegment.payload: the segment count is not a positive integer"));
    assert!(refusal(
        parse_precast_segment_argument(
            "0 0 4 0 99999999999999999999999999 0.25 1.5",
            "PRECASTSEGMENT ..."
        ),
        "overflowing count"
    )
    .starts_with("precastsegment.payload: the segment count is out of range"));
    assert!(refusal(
        parse_site_split_argument("0 0 4", "SITESPLIT ..."),
        "site split"
    )
    .starts_with("sitesplit.payload:"));
    assert!(refusal(
        parse_site_split_argument("0 0 4 wide", "SITESPLIT ..."),
        "site split"
    )
    .starts_with("sitesplit.payload:"));
}
