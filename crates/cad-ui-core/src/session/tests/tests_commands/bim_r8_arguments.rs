//! Typed-argument contracts for the round-8 BIM selectors (`CORNERCUT`,
//! `COPE`, `CONNECTION`, `MODIFYCONNECTION`, `STRUCTURALCONNECTION`,
//! `STEELAUTOMATION`, `COPYMONITOR`, `COORDINATIONREVIEW` and `COLORSCHEME`).

#![allow(unused_imports, unused_macros)]
use super::super::super::*;
use super::super::test_support::*;
use cad_app::{
    ArchCommand, ColorSchemeInput, CommandId, CommandPayload, ConnectionInput, CopeInput,
    CopyMonitorInput, CornerCutInput, ModifyConnectionInput, SteelAutomationInput,
    StructuralConnectionInput,
};

use crate::session::drawing_arguments::{
    parse_color_scheme_argument, parse_connection_argument, parse_coordination_review_argument,
    parse_cope_argument, parse_copy_monitor_argument, parse_corner_cut_argument,
    parse_modify_connection_argument, parse_steel_automation_argument,
    parse_structural_connection_argument,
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
fn the_round_eight_selectors_are_canonical_and_argument_forms_are_split() {
    for (selector, id) in [
        ("CORNERCUT", CommandId::CornerCut),
        ("COPE", CommandId::Cope),
        ("CONNECTION", CommandId::Connection),
        ("MODIFYCONNECTION", CommandId::ModifyConnection),
        ("STRUCTURALCONNECTION", CommandId::StructuralConnection),
        ("STEELAUTOMATION", CommandId::SteelAutomation),
        ("COPYMONITOR", CommandId::CopyMonitor),
        ("COORDINATIONREVIEW", CommandId::CoordinationReview),
        ("COLORSCHEME", CommandId::ColorScheme),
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
        typed_command_argument("CORNERCUT END 0.1"),
        Some(("CORNERCUT", "END 0.1"))
    );
    assert_eq!(
        typed_command_argument("COPE start 0.1 0.5"),
        Some(("COPE", "start 0.1 0.5"))
    );
    assert_eq!(
        typed_command_argument("CONNECTION End Plate 0.2 0.4 0.05 Base Plate"),
        Some(("CONNECTION", "End Plate 0.2 0.4 0.05 Base Plate"))
    );
    assert_eq!(
        typed_command_argument("MODIFYCONNECTION 0.3 0.6 0.04"),
        Some(("MODIFYCONNECTION", "0.3 0.6 0.04"))
    );
    assert_eq!(
        typed_command_argument("STRUCTURALCONNECTION Moment Frame 1"),
        Some(("STRUCTURALCONNECTION", "Moment Frame 1"))
    );
    assert_eq!(
        typed_command_argument("STEELAUTOMATION 0.6 0.3 0.05 0.001"),
        Some(("STEELAUTOMATION", "0.6 0.3 0.05 0.001"))
    );
    assert_eq!(
        typed_command_argument("COPYMONITOR 1 -2 0.5"),
        Some(("COPYMONITOR", "1 -2 0.5"))
    );
    assert_eq!(
        typed_command_argument("COORDINATIONREVIEW extra"),
        Some(("COORDINATIONREVIEW", "extra"))
    );
    assert_eq!(
        typed_command_argument("COLORSCHEME Small Room 0 10 #3C6E9A"),
        Some(("COLORSCHEME", "Small Room 0 10 #3C6E9A"))
    );
    assert_eq!(typed_command_argument("cornercutx"), None);
    // Every write is Work-only; the read-only coordination review is
    // Viewer-legal.
    assert!(CommandId::CornerCut.requires_work_mode());
    assert!(CommandId::Cope.requires_work_mode());
    assert!(CommandId::Connection.requires_work_mode());
    assert!(CommandId::ModifyConnection.requires_work_mode());
    assert!(CommandId::StructuralConnection.requires_work_mode());
    assert!(CommandId::SteelAutomation.requires_work_mode());
    assert!(CommandId::CopyMonitor.requires_work_mode());
    assert!(!CommandId::CoordinationReview.requires_work_mode());
    assert!(CommandId::ColorScheme.requires_work_mode());
}

#[test]
fn the_line_parsers_build_the_exact_architecture_payload() {
    assert_eq!(
        architecture(parse_corner_cut_argument("end 0.25", "CORNERCUT end 0.25").expect("end cut")),
        ArchCommand::CornerCut(CornerCutInput {
            end: "END".into(),
            leg: 0.25,
        })
    );
    assert_eq!(
        architecture(
            parse_corner_cut_argument("Start -1.5", "CORNERCUT Start -1.5").expect("start cut")
        ),
        ArchCommand::CornerCut(CornerCutInput {
            end: "START".into(),
            leg: -1.5,
        })
    );
    assert_eq!(
        architecture(
            parse_cope_argument("Start 0.1 0.5", "COPE Start 0.1 0.5").expect("start cope")
        ),
        ArchCommand::Cope(CopeInput {
            end: "START".into(),
            depth: 0.1,
            length: 0.5,
        })
    );
    assert_eq!(
        architecture(
            parse_cope_argument("END -0.5 +1.25", "COPE END -0.5 +1.25").expect("end cope")
        ),
        ArchCommand::Cope(CopeInput {
            end: "END".into(),
            depth: -0.5,
            length: 1.25,
        })
    );
    assert_eq!(
        architecture(
            parse_connection_argument(
                "end_plate 0.2 0.4 0.05",
                "CONNECTION end_plate 0.2 0.4 0.05"
            )
            .expect("unnamed connection")
        ),
        ArchCommand::Connection(ConnectionInput {
            connection_type: "end_plate".into(),
            width: 0.2,
            height: 0.4,
            thickness: 0.05,
            name: None,
        })
    );
    assert_eq!(
        architecture(
            parse_connection_argument(
                "moment -0.2 +0.4 0.05 Base Plate",
                "CONNECTION moment -0.2 +0.4 0.05 Base Plate"
            )
            .expect("named connection")
        ),
        ArchCommand::Connection(ConnectionInput {
            connection_type: "moment".into(),
            width: -0.2,
            height: 0.4,
            thickness: 0.05,
            name: Some("Base Plate".into()),
        })
    );
    assert_eq!(
        architecture(
            parse_modify_connection_argument("0.3 0.6 0.04", "MODIFYCONNECTION 0.3 0.6 0.04")
                .expect("modify connection")
        ),
        ArchCommand::ModifyConnection(ModifyConnectionInput {
            width: 0.3,
            height: 0.6,
            thickness: 0.04,
        })
    );
    assert_eq!(
        architecture(
            parse_structural_connection_argument(
                "moment_frame",
                "STRUCTURALCONNECTION moment_frame"
            )
            .expect("unnamed structural connection")
        ),
        ArchCommand::StructuralConnection(StructuralConnectionInput {
            connection_type: "moment_frame".into(),
            name: None,
        })
    );
    assert_eq!(
        architecture(
            parse_structural_connection_argument(
                "moment_frame Frame 1",
                "STRUCTURALCONNECTION moment_frame Frame 1"
            )
            .expect("named structural connection")
        ),
        ArchCommand::StructuralConnection(StructuralConnectionInput {
            connection_type: "moment_frame".into(),
            name: Some("Frame 1".into()),
        })
    );
    assert_eq!(
        architecture(
            parse_steel_automation_argument(
                "0.6 0.3 0.05 0.001",
                "STEELAUTOMATION 0.6 0.3 0.05 0.001"
            )
            .expect("steel automation")
        ),
        ArchCommand::SteelAutomation(SteelAutomationInput {
            width: 0.6,
            height: 0.3,
            thickness: 0.05,
            tolerance: 0.001,
        })
    );
    assert_eq!(
        architecture(
            parse_copy_monitor_argument("1 -2 0.5", "COPYMONITOR 1 -2 0.5").expect("copy monitor")
        ),
        ArchCommand::CopyMonitor(CopyMonitorInput {
            dx: 1.0,
            dy: -2.0,
            dz: 0.5,
        })
    );
    assert_eq!(
        architecture(
            parse_coordination_review_argument("", "COORDINATIONREVIEW").expect("bare review")
        ),
        ArchCommand::CoordinationReview
    );
    assert_eq!(
        architecture(
            parse_coordination_review_argument("   ", "COORDINATIONREVIEW   ")
                .expect("blank review")
        ),
        ArchCommand::CoordinationReview
    );
    assert_eq!(
        architecture(
            parse_color_scheme_argument("Small 0 10 #3c6e9a", "COLORSCHEME Small 0 10 #3c6e9a")
                .expect("color scheme")
        ),
        ArchCommand::ColorScheme(ColorSchemeInput {
            label: "Small".into(),
            min: 0.0,
            max: 10.0,
            color: "#3C6E9A".into(),
        })
    );
    assert_eq!(
        architecture(
            parse_color_scheme_argument(
                "  Small Room  0.5  12.5  00ff00 ",
                "COLORSCHEME Small Room 0.5 12.5 00ff00"
            )
            .expect("spaced label")
        ),
        ArchCommand::ColorScheme(ColorSchemeInput {
            label: "Small Room".into(),
            min: 0.5,
            max: 12.5,
            color: "#00FF00".into(),
        })
    );
    assert_eq!(
        architecture(
            parse_color_scheme_argument(
                "Office Area -1 +2 #AbCdEf",
                "COLORSCHEME Office Area -1 +2 #AbCdEf"
            )
            .expect("signed bounds")
        ),
        ArchCommand::ColorScheme(ColorSchemeInput {
            label: "Office Area".into(),
            min: -1.0,
            max: 2.0,
            color: "#ABCDEF".into(),
        })
    );
}

#[test]
fn the_line_parsers_refuse_malformed_lines_by_name() {
    for (argument, text) in [
        ("", "CORNERCUT"),
        ("END", "CORNERCUT END"),
        ("MIDDLE 5", "CORNERCUT MIDDLE 5"),
        ("END wide", "CORNERCUT END wide"),
        ("END 5 6", "CORNERCUT END 5 6"),
    ] {
        let reason = refusal(parse_corner_cut_argument(argument, text), argument);
        assert!(reason.starts_with("cornercut.payload"), "{reason}");
    }
    for (argument, text) in [
        ("", "COPE"),
        ("END", "COPE END"),
        ("END 0.1", "COPE END 0.1"),
        ("END 0.1 0.5 1", "COPE END 0.1 0.5 1"),
        ("TOP 0.1 0.5", "COPE TOP 0.1 0.5"),
        ("END wide 0.5", "COPE END wide 0.5"),
        ("END 0.1 wide", "COPE END 0.1 wide"),
    ] {
        let reason = refusal(parse_cope_argument(argument, text), argument);
        assert!(reason.starts_with("cope.payload"), "{reason}");
    }
    for (argument, text) in [
        ("", "CONNECTION"),
        ("end_plate", "CONNECTION end_plate"),
        ("end_plate 0.2", "CONNECTION end_plate 0.2"),
        ("end_plate 0.2 0.4", "CONNECTION end_plate 0.2 0.4"),
        (
            "end_plate wide 0.4 0.05",
            "CONNECTION end_plate wide 0.4 0.05",
        ),
        (
            "end_plate 0.2 wide 0.05",
            "CONNECTION end_plate 0.2 wide 0.05",
        ),
        (
            "end_plate 0.2 0.4 wide",
            "CONNECTION end_plate 0.2 0.4 wide",
        ),
    ] {
        let reason = refusal(parse_connection_argument(argument, text), argument);
        assert!(reason.starts_with("connection.payload"), "{reason}");
    }
    for (argument, text) in [
        ("", "MODIFYCONNECTION"),
        ("0.3 0.6", "MODIFYCONNECTION 0.3 0.6"),
        ("0.3 0.6 0.04 1", "MODIFYCONNECTION 0.3 0.6 0.04 1"),
        ("0.3 wide 0.04", "MODIFYCONNECTION 0.3 wide 0.04"),
    ] {
        let reason = refusal(parse_modify_connection_argument(argument, text), argument);
        assert!(reason.starts_with("modifyconnection.payload"), "{reason}");
    }
    for (argument, text) in [
        ("", "STRUCTURALCONNECTION"),
        ("   ", "STRUCTURALCONNECTION   "),
    ] {
        let reason = refusal(
            parse_structural_connection_argument(argument, text),
            argument,
        );
        assert!(
            reason.starts_with("structuralconnection.payload"),
            "{reason}"
        );
    }
    for (argument, text) in [
        ("", "STEELAUTOMATION"),
        ("0.6 0.3 0.05", "STEELAUTOMATION 0.6 0.3 0.05"),
        (
            "0.6 0.3 0.05 0.001 1",
            "STEELAUTOMATION 0.6 0.3 0.05 0.001 1",
        ),
        ("0.6 0.3 0.05 wide", "STEELAUTOMATION 0.6 0.3 0.05 wide"),
    ] {
        let reason = refusal(parse_steel_automation_argument(argument, text), argument);
        assert!(reason.starts_with("steelautomation.payload"), "{reason}");
    }
    for (argument, text) in [
        ("", "COPYMONITOR"),
        ("1 2", "COPYMONITOR 1 2"),
        ("1 2 3 4", "COPYMONITOR 1 2 3 4"),
        ("1 wide 3", "COPYMONITOR 1 wide 3"),
    ] {
        let reason = refusal(parse_copy_monitor_argument(argument, text), argument);
        assert!(reason.starts_with("copymonitor.payload"), "{reason}");
    }
    for (argument, text) in [
        ("extra", "COORDINATIONREVIEW extra"),
        ("  1  ", "COORDINATIONREVIEW   1  "),
        ("START", "COORDINATIONREVIEW START"),
    ] {
        let reason = refusal(parse_coordination_review_argument(argument, text), argument);
        assert!(reason.starts_with("coordinationreview.payload"), "{reason}");
    }
    for (argument, text) in [
        ("", "COLORSCHEME"),
        ("Small", "COLORSCHEME Small"),
        ("Small 0", "COLORSCHEME Small 0"),
        ("Small 0 10", "COLORSCHEME Small 0 10"),
        ("0 10 #123456", "COLORSCHEME 0 10 #123456"),
        ("Small 0 10 blue", "COLORSCHEME Small 0 10 blue"),
        ("Small 0 10 #12345", "COLORSCHEME Small 0 10 #12345"),
        ("Small 0 10 #1234567", "COLORSCHEME Small 0 10 #1234567"),
        ("Small 0 10 12345g", "COLORSCHEME Small 0 10 12345g"),
        ("Small 0 10 ##123456", "COLORSCHEME Small 0 10 ##123456"),
        ("Small wide 10 #123456", "COLORSCHEME Small wide 10 #123456"),
        ("Small 0 wide #123456", "COLORSCHEME Small 0 wide #123456"),
    ] {
        let reason = refusal(parse_color_scheme_argument(argument, text), argument);
        assert!(reason.starts_with("colorscheme.payload"), "{reason}");
    }
}

#[test]
fn bare_coordination_review_dispatches_the_typed_payload() {
    // Bare `COORDINATIONREVIEW` must dispatch `ArchCommand::CoordinationReview`
    // instead of falling through to `CommandPayload::None` (which the host
    // refuses with `coordinationreview.payload`).
    let session = session(Rc::new(FakeFiles {
        events: RefCell::new(Vec::new()),
    }));
    let result = session.command("COORDINATIONREVIEW");
    if let Err(error) = result {
        assert!(
            !error.contains("coordinationreview.payload"),
            "bare COORDINATIONREVIEW reaches the application with a typed payload: {error}"
        );
    }
    // Any argument is refused by the local parser with the payload prefix.
    let error = session
        .command("COORDINATIONREVIEW extra")
        .expect_err("a non-empty argument is refused");
    assert!(
        error.contains("coordinationreview.payload"),
        "an argument is refused by name: {error}"
    );
}

#[test]
fn the_session_argument_methods_route_their_typed_lines() {
    let session = session(Rc::new(FakeFiles {
        events: RefCell::new(Vec::new()),
    }));
    for (result, marker) in [
        (
            session.corner_cut_argument("END 0.1", "CORNERCUT END 0.1"),
            "cornercut",
        ),
        (
            session.cope_argument("START 0.1 0.5", "COPE START 0.1 0.5"),
            "cope",
        ),
        (
            session.connection_argument(
                "end_plate 0.2 0.4 0.05",
                "CONNECTION end_plate 0.2 0.4 0.05",
            ),
            "connection",
        ),
        (
            session.modify_connection_argument("0.3 0.6 0.04", "MODIFYCONNECTION 0.3 0.6 0.04"),
            "modifyconnection",
        ),
        (
            session.structural_connection_argument(
                "moment_frame",
                "STRUCTURALCONNECTION moment_frame",
            ),
            "structuralconnection",
        ),
        (
            session.steel_automation_argument(
                "0.6 0.3 0.05 0.001",
                "STEELAUTOMATION 0.6 0.3 0.05 0.001",
            ),
            "steelautomation",
        ),
        (
            session.copy_monitor_argument("1 -2 0.5", "COPYMONITOR 1 -2 0.5"),
            "copymonitor",
        ),
        (
            session.coordination_review_argument("", "COORDINATIONREVIEW"),
            "coordinationreview",
        ),
        (
            session.color_scheme_argument(
                "Small Room 0 10 #3C6E9A",
                "COLORSCHEME Small Room 0 10 #3C6E9A",
            ),
            "colorscheme",
        ),
    ] {
        if let Err(error) = result {
            assert!(
                !error.contains(&format!("{marker}.payload")),
                "valid {marker} line is not a payload refusal: {error}"
            );
        }
    }
    let error = session
        .corner_cut_argument("END wide", "CORNERCUT END wide")
        .expect_err("a malformed line is refused locally");
    assert!(error.contains("cornercut.payload"), "{error}");
}
