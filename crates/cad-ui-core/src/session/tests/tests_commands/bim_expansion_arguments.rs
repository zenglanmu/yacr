//! Typed-argument contracts for the BIM expansion selectors (`CEILING`,
//! `STAIR`, `RAMP`, `FOOTING`, `DUCT`, `CABLETRAY`, `PIPE`, `CONDUIT`,
//! `BIMAREA`, `BIMSPACE`).

#![allow(unused_imports, unused_macros)]
use super::super::super::*;
use super::super::test_support::*;
use cad_app::{
    ArchCommand, CommandId, CommandPayload, DuctInput, FootingInput, PipeInput, RampInput,
    RoomInput, SlabInput, StairInput,
};
use cad_domain::Point3;

use crate::session::drawing_arguments::{
    parse_bim_region_argument, parse_ceiling_argument, parse_duct_argument, parse_footing_argument,
    parse_pipe_argument, parse_ramp_argument, parse_stair_argument,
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
fn the_bim_expansion_selectors_are_canonical_and_argument_forms_are_split() {
    for (selector, id) in [
        ("CEILING", CommandId::Ceiling),
        ("STAIR", CommandId::Stair),
        ("RAMP", CommandId::Ramp),
        ("FOOTING", CommandId::Footing),
        ("DUCT", CommandId::Duct),
        ("CABLETRAY", CommandId::CableTray),
        ("PIPE", CommandId::Pipe),
        ("CONDUIT", CommandId::Conduit),
        ("BIMAREA", CommandId::BimArea),
        ("BIMSPACE", CommandId::BimSpace),
    ] {
        assert_eq!(normalize_command(selector), Some(id), "{selector}");
        assert_eq!(
            canonical_command_name(selector),
            Some(selector),
            "{selector}"
        );
        assert!(
            typed_command_argument(selector).is_none(),
            "{selector}: a bare selector has no argument"
        );
    }
    assert_eq!(
        typed_command_argument("CEILING 0.2"),
        Some(("CEILING", "0.2"))
    );
    assert_eq!(typed_command_argument("CEILING"), None);
    assert_eq!(
        typed_command_argument("BIMAREA Lobby A"),
        Some(("BIMAREA", "Lobby A"))
    );
    assert_eq!(typed_command_argument("BIMAREA"), None);
    assert_eq!(
        typed_command_argument("bimspace Conference 1"),
        Some(("BIMSPACE", "Conference 1"))
    );
    assert_eq!(typed_command_argument("BIMSPACE"), None);
}

#[test]
fn all_ten_parsers_build_the_exact_architecture_payload() {
    assert_eq!(
        architecture(parse_ceiling_argument("0.2", "CEILING 0.2").expect("ceiling")),
        ArchCommand::Ceiling(SlabInput { thickness: 0.2 })
    );
    assert_eq!(
        architecture(
            parse_stair_argument("0 0 6 0 1.2 6 0.18 楼梯 A 梯段", "STAIR ...").expect("stair")
        ),
        ArchCommand::Stair(StairInput {
            start: Point3 {
                x: 0.0,
                y: 0.0,
                z: 0.0,
            },
            end: Point3 {
                x: 6.0,
                y: 0.0,
                z: 0.0,
            },
            width: 1.2,
            risers: 6,
            riser_height: 0.18,
            name: Some("楼梯 A 梯段".into()),
        })
    );
    assert_eq!(
        architecture(
            parse_ramp_argument("-1.5 -2.5 4 2.5 1.5 0.75 坡道 北", "RAMP ...").expect("ramp")
        ),
        ArchCommand::Ramp(RampInput {
            start: Point3 {
                x: -1.5,
                y: -2.5,
                z: 0.0,
            },
            end: Point3 {
                x: 4.0,
                y: 2.5,
                z: 0.0,
            },
            width: 1.5,
            rise: 0.75,
            name: Some("坡道 北".into()),
        })
    );
    assert_eq!(
        architecture(
            parse_footing_argument("1 2 1.5 2.5 0.6 基础 B", "FOOTING ...").expect("footing")
        ),
        ArchCommand::Footing(FootingInput {
            center: Point3 {
                x: 1.0,
                y: 2.0,
                z: 0.0,
            },
            width: 1.5,
            depth: 2.5,
            height: 0.6,
            name: Some("基础 B".into()),
        })
    );
    assert_eq!(
        architecture(
            parse_duct_argument("0 0 0.5 6 2 1.5 0.4 0.3 送风 A", "DUCT ...", false).expect("duct")
        ),
        ArchCommand::Duct(DuctInput {
            start: Point3 {
                x: 0.0,
                y: 0.0,
                z: 0.5,
            },
            end: Point3 {
                x: 6.0,
                y: 2.0,
                z: 1.5,
            },
            width: 0.4,
            height: 0.3,
            name: Some("送风 A".into()),
        })
    );
    assert_eq!(
        architecture(
            parse_duct_argument("0 0 0.5 6 2 1.5 0.4 0.3", "CABLETRAY ...", true)
                .expect("cable tray")
        ),
        ArchCommand::CableTray(DuctInput {
            start: Point3 {
                x: 0.0,
                y: 0.0,
                z: 0.5,
            },
            end: Point3 {
                x: 6.0,
                y: 2.0,
                z: 1.5,
            },
            width: 0.4,
            height: 0.3,
            name: None,
        })
    );
    assert_eq!(
        architecture(
            parse_pipe_argument("0 0 0 3 4 5 0.15 给水", "PIPE ...", false).expect("pipe")
        ),
        ArchCommand::Pipe(PipeInput {
            start: Point3 {
                x: 0.0,
                y: 0.0,
                z: 0.0,
            },
            end: Point3 {
                x: 3.0,
                y: 4.0,
                z: 5.0,
            },
            diameter: 0.15,
            name: Some("给水".into()),
        })
    );
    assert_eq!(
        architecture(
            parse_pipe_argument("0 0 0 3 4 5 0.15", "CONDUIT ...", true).expect("conduit")
        ),
        ArchCommand::Conduit(PipeInput {
            start: Point3 {
                x: 0.0,
                y: 0.0,
                z: 0.0,
            },
            end: Point3 {
                x: 3.0,
                y: 4.0,
                z: 5.0,
            },
            diameter: 0.15,
            name: None,
        })
    );
    assert_eq!(
        architecture(parse_bim_region_argument("  大厅 A  ", "BIMAREA ...", false).expect("area")),
        ArchCommand::BimArea(RoomInput {
            name: "大厅 A".into(),
        })
    );
    assert_eq!(
        architecture(parse_bim_region_argument("会议室 1", "BIMSPACE ...", true).expect("space")),
        ArchCommand::BimSpace(RoomInput {
            name: "会议室 1".into(),
        })
    );
}

#[test]
fn malformed_lines_are_refused_by_their_payload_markers() {
    for (text, error) in [
        ("", parse_ceiling_argument("", "CEILING")),
        (
            "0.2 0.3",
            parse_ceiling_argument("0.2 0.3", "CEILING 0.2 0.3"),
        ),
        ("x", parse_ceiling_argument("x", "CEILING x")),
    ] {
        let reason = refusal(error, text);
        assert!(reason.contains("ceiling.payload"), "{text}: {reason}");
    }
    for (text, error) in [
        (
            "0 0 6 0 1.2 6",
            parse_stair_argument("0 0 6 0 1.2 6", "STAIR ..."),
        ),
        (
            "0 0 6 0 1.2 6 nope",
            parse_stair_argument("0 0 6 0 1.2 6 nope", "STAIR ..."),
        ),
        (
            "0 0 6 0 1.2 0 0.18",
            parse_stair_argument("0 0 6 0 1.2 0 0.18", "STAIR ..."),
        ),
        (
            "0 0 6 0 1.2 6.0 0.18",
            parse_stair_argument("0 0 6 0 1.2 6.0 0.18", "STAIR ..."),
        ),
        (
            "0 0 6 0 1.2 -6 0.18",
            parse_stair_argument("0 0 6 0 1.2 -6 0.18", "STAIR ..."),
        ),
        (
            "0 0 6 0 1.2 x 0.18",
            parse_stair_argument("0 0 6 0 1.2 x 0.18", "STAIR ..."),
        ),
    ] {
        let reason = refusal(error, text);
        assert!(reason.contains("stair.payload"), "{text}: {reason}");
    }
    for (text, error) in [
        (
            "0 0 4 0 1.5",
            parse_ramp_argument("0 0 4 0 1.5", "RAMP ..."),
        ),
        (
            "0 0 4 0 1.5 nope",
            parse_ramp_argument("0 0 4 0 1.5 nope", "RAMP ..."),
        ),
    ] {
        let reason = refusal(error, text);
        assert!(reason.contains("ramp.payload"), "{text}: {reason}");
    }
    for (text, error) in [
        (
            "1 2 1.5 2.5",
            parse_footing_argument("1 2 1.5 2.5", "FOOTING ..."),
        ),
        (
            "1 2 1.5 2.5 nope",
            parse_footing_argument("1 2 1.5 2.5 nope", "FOOTING ..."),
        ),
    ] {
        let reason = refusal(error, text);
        assert!(reason.contains("footing.payload"), "{text}: {reason}");
    }
    for (text, error) in [
        (
            "0 0 0 1 1 1 0.4",
            parse_duct_argument("0 0 0 1 1 1 0.4", "DUCT ...", false),
        ),
        (
            "0 0 0 1 1 1 0.4 0.3",
            parse_duct_argument("0 0 0 1 1 1 0.4 nope", "DUCT ...", false),
        ),
    ] {
        let reason = refusal(error, text);
        assert!(reason.contains("duct.payload"), "{text}: {reason}");
    }
    for (text, error) in [
        (
            "0 0 0 1 1 1 0.4",
            parse_duct_argument("0 0 0 1 1 1 0.4", "CABLETRAY ...", true),
        ),
        (
            "0 0 0 1 1 1 nope 0.3",
            parse_duct_argument("0 0 0 1 1 1 nope 0.3", "CABLETRAY ...", true),
        ),
    ] {
        let reason = refusal(error, text);
        assert!(reason.contains("cabletray.payload"), "{text}: {reason}");
    }
    for (text, error) in [
        (
            "0 0 0 1 1 1",
            parse_pipe_argument("0 0 0 1 1 1", "PIPE ...", false),
        ),
        (
            "0 0 0 1 1 1 nope",
            parse_pipe_argument("0 0 0 1 1 1 nope", "PIPE ...", false),
        ),
    ] {
        let reason = refusal(error, text);
        assert!(reason.contains("pipe.payload"), "{text}: {reason}");
    }
    for (text, error) in [
        (
            "0 0 0 1 1 1",
            parse_pipe_argument("0 0 0 1 1 1", "CONDUIT ...", true),
        ),
        (
            "0 0 0 1 1 1 nope",
            parse_pipe_argument("0 0 0 1 1 1 nope", "CONDUIT ...", true),
        ),
    ] {
        let reason = refusal(error, text);
        assert!(reason.contains("conduit.payload"), "{text}: {reason}");
    }
    let reason = refusal(
        parse_bim_region_argument("   ", "BIMAREA", false),
        "BIMAREA",
    );
    assert!(reason.contains("bimarea.payload"), "{reason}");
    let reason = refusal(
        parse_bim_region_argument("  ", "BIMSPACE", true),
        "BIMSPACE",
    );
    assert!(reason.contains("bimspace.payload"), "{reason}");
}

#[test]
fn typed_lines_reach_the_application_and_bare_regions_stay_payload_free() {
    let session = session(Rc::new(FakeFiles {
        events: RefCell::new(Vec::new()),
    }));
    let error = session.command("CEILING 0.2").unwrap_err();
    assert!(error.contains("ceiling.selection"), "{error}");
    let error = session.command("BIMAREA Lobby A").unwrap_err();
    assert!(error.contains("bimarea.selection_empty"), "{error}");
    let error = session.command("BIMSPACE").unwrap_err();
    assert!(error.contains("bimspace.selection_empty"), "{error}");
}
