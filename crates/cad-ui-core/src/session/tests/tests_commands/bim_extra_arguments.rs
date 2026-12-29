//! Typed-argument contracts for the round-1 BIM element selectors (`RAILING`,
//! `TRUSS`, `WALLFOUNDATION`, `PILEFOUNDATION`, `REBAR`, `REBARSET`,
//! `MECHANICALEQUIPMENT`, `PLUMBINGFIXTURE`, `ELECTRICALEQUIPMENT`,
//! `LIGHTINGFIXTURE`, `DUCTFITTING`, `PIPEFITTING`, `TAG`, `SYMBOL`).

#![allow(unused_imports, unused_macros)]
use super::super::super::*;
use super::super::test_support::*;
use cad_app::{
    ArchCommand, CommandId, CommandPayload, DuctFittingInput, EquipmentInput, PileFoundationInput,
    PipeFittingInput, RailingInput, RebarInput, RebarSetInput, SymbolInput, TagInput, TrussInput,
    WallFoundationInput,
};
use cad_domain::Point3;

use crate::session::drawing_arguments::{
    parse_duct_fitting_argument, parse_equipment_argument, parse_pile_foundation_argument,
    parse_pipe_fitting_argument, parse_railing_argument, parse_rebar_argument,
    parse_rebar_set_argument, parse_symbol_argument, parse_tag_argument, parse_truss_argument,
    parse_wall_foundation_argument,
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
fn the_round_one_bim_selectors_are_canonical_and_argument_forms_are_split() {
    for (selector, id) in [
        ("RAILING", CommandId::Railing),
        ("TRUSS", CommandId::Truss),
        ("WALLFOUNDATION", CommandId::WallFoundation),
        ("PILEFOUNDATION", CommandId::PileFoundation),
        ("REBAR", CommandId::Rebar),
        ("REBARSET", CommandId::RebarSet),
        ("MECHANICALEQUIPMENT", CommandId::MechanicalEquipment),
        ("PLUMBINGFIXTURE", CommandId::PlumbingFixture),
        ("ELECTRICALEQUIPMENT", CommandId::ElectricalEquipment),
        ("LIGHTINGFIXTURE", CommandId::LightingFixture),
        ("DUCTFITTING", CommandId::DuctFitting),
        ("PIPEFITTING", CommandId::PipeFitting),
        ("TAG", CommandId::Tag),
        ("SYMBOL", CommandId::Symbol),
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
        typed_command_argument("RAILING 0 0 4 0 1 0.1"),
        Some(("RAILING", "0 0 4 0 1 0.1"))
    );
    assert_eq!(
        typed_command_argument("railingset"),
        None,
        "no mis-spelled selector is admitted"
    );
    assert_eq!(
        typed_command_argument("TAG 1.5 -2"),
        Some(("TAG", "1.5 -2"))
    );
    assert_eq!(typed_command_argument("TAG"), None);
    assert_eq!(
        typed_command_argument("SYMBOL 1 2 Exit A"),
        Some(("SYMBOL", "1 2 Exit A"))
    );
}

#[test]
fn the_line_parsers_build_the_exact_architecture_payload() {
    assert_eq!(
        architecture(
            parse_railing_argument("0 0 4 0 1.1 0.12 栏杆 A", "RAILING ...").expect("railing")
        ),
        ArchCommand::Railing(RailingInput {
            start: point(0.0, 0.0, 0.0),
            end: point(4.0, 0.0, 0.0),
            height: 1.1,
            spacing: 0.12,
            name: Some("栏杆 A".into()),
        })
    );
    assert_eq!(
        architecture(parse_truss_argument("-1 -2 5 2 1.5 4 桁架 1", "TRUSS ...").expect("truss")),
        ArchCommand::Truss(TrussInput {
            start: point(-1.0, -2.0, 0.0),
            end: point(5.0, 2.0, 0.0),
            height: 1.5,
            panels: 4,
            name: Some("桁架 1".into()),
        })
    );
    assert_eq!(
        architecture(
            parse_wall_foundation_argument("0 0 8 0 0.6 0.8 条基 A", "WALLFOUNDATION ...")
                .expect("wall foundation")
        ),
        ArchCommand::WallFoundation(WallFoundationInput {
            start: point(0.0, 0.0, 0.0),
            end: point(8.0, 0.0, 0.0),
            width: 0.6,
            height: 0.8,
            name: Some("条基 A".into()),
        })
    );
    assert_eq!(
        architecture(
            parse_pile_foundation_argument("1.5 -2 0.8 6 桩 A", "PILEFOUNDATION ...")
                .expect("pile foundation")
        ),
        ArchCommand::PileFoundation(PileFoundationInput {
            center: point(1.5, -2.0, 0.0),
            diameter: 0.8,
            depth: 6.0,
            name: Some("桩 A".into()),
        })
    );
    assert_eq!(
        architecture(
            parse_rebar_argument("0 0 0.1 4 0 0.1 0.02 钢筋 A", "REBAR ...").expect("rebar")
        ),
        ArchCommand::Rebar(RebarInput {
            start: point(0.0, 0.0, 0.1),
            end: point(4.0, 0.0, 0.1),
            diameter: 0.02,
            name: Some("钢筋 A".into()),
        })
    );
    assert_eq!(
        architecture(
            parse_rebar_set_argument("0 0 4 0 2 0.02 0.15 钢筋网 A", "REBARSET ...")
                .expect("rebar set")
        ),
        ArchCommand::RebarSet(RebarSetInput {
            start: point(0.0, 0.0, 0.0),
            end: point(4.0, 0.0, 0.0),
            bar_length: 2.0,
            diameter: 0.02,
            spacing: 0.15,
            name: Some("钢筋网 A".into()),
        })
    );
    let equipment = |selector: &str, marker: &str, argument: &str| {
        architecture(
            parse_equipment_argument(argument, selector, selector, marker).expect(selector),
        )
    };
    assert_eq!(
        equipment(
            "MECHANICALEQUIPMENT",
            "mechanicalequipment",
            "1 2 0.8 0.6 2.1 机组 A"
        ),
        ArchCommand::MechanicalEquipment(EquipmentInput {
            center: point(1.0, 2.0, 0.0),
            width: 0.8,
            depth: 0.6,
            height: 2.1,
            name: Some("机组 A".into()),
        })
    );
    assert_eq!(
        equipment("PLUMBINGFIXTURE", "plumbingfixture", "1 2 0.5 0.4 0.8"),
        ArchCommand::PlumbingFixture(EquipmentInput {
            center: point(1.0, 2.0, 0.0),
            width: 0.5,
            depth: 0.4,
            height: 0.8,
            name: None,
        })
    );
    assert_eq!(
        equipment(
            "ELECTRICALEQUIPMENT",
            "electricalequipment",
            "1 2 0.6 0.2 0.9 配电箱"
        ),
        ArchCommand::ElectricalEquipment(EquipmentInput {
            center: point(1.0, 2.0, 0.0),
            width: 0.6,
            depth: 0.2,
            height: 0.9,
            name: Some("配电箱".into()),
        })
    );
    assert_eq!(
        equipment("LIGHTINGFIXTURE", "lightingfixture", "1 2 0.3 0.3 0.1"),
        ArchCommand::LightingFixture(EquipmentInput {
            center: point(1.0, 2.0, 0.0),
            width: 0.3,
            depth: 0.3,
            height: 0.1,
            name: None,
        })
    );
    assert_eq!(
        architecture(
            parse_duct_fitting_argument("0 0 0.5 0.6 0.4 0.3 弯头 A", "DUCTFITTING ...")
                .expect("duct fitting")
        ),
        ArchCommand::DuctFitting(DuctFittingInput {
            corner: point(0.0, 0.0, 0.5),
            width: 0.6,
            arm: 0.4,
            height: 0.3,
            name: Some("弯头 A".into()),
        })
    );
    assert_eq!(
        architecture(
            parse_pipe_fitting_argument("0 0 0.5 0.2 0.3 三通 A", "PIPEFITTING ...")
                .expect("pipe fitting")
        ),
        ArchCommand::PipeFitting(PipeFittingInput {
            corner: point(0.0, 0.0, 0.5),
            diameter: 0.2,
            arm: 0.3,
            name: Some("三通 A".into()),
        })
    );
    assert_eq!(
        architecture(parse_tag_argument("", "TAG").expect("bare tag")),
        ArchCommand::Tag(TagInput { position: None })
    );
    assert_eq!(
        architecture(parse_tag_argument(" 1.5 -2 ", "TAG 1.5 -2").expect("placed tag")),
        ArchCommand::Tag(TagInput {
            position: Some([1.5, -2.0]),
        })
    );
    assert_eq!(
        architecture(parse_symbol_argument("1 2 出口 A", "SYMBOL ...").expect("symbol")),
        ArchCommand::Symbol(SymbolInput {
            origin: point(1.0, 2.0, 0.0),
            label: Some("出口 A".into()),
        })
    );
    assert_eq!(
        architecture(parse_symbol_argument("1 2", "SYMBOL 1 2").expect("bare symbol")),
        ArchCommand::Symbol(SymbolInput {
            origin: point(1.0, 2.0, 0.0),
            label: None,
        })
    );
}

#[test]
fn malformed_lines_are_refused_by_their_payload_markers() {
    for (text, error) in [
        (
            "0 0 4 0 1",
            parse_railing_argument("0 0 4 0 1", "RAILING ..."),
        ),
        (
            "0 0 4 0 1 nope",
            parse_railing_argument("0 0 4 0 1 nope", "RAILING ..."),
        ),
    ] {
        let reason = refusal(error, text);
        assert!(reason.contains("railing.payload"), "{text}: {reason}");
    }
    for (text, error) in [
        ("0 0 4 0 1", parse_truss_argument("0 0 4 0 1", "TRUSS ...")),
        (
            "0 0 4 0 1 nope",
            parse_truss_argument("0 0 4 0 1 nope", "TRUSS ..."),
        ),
        (
            "0 0 4 0 1 2.5",
            parse_truss_argument("0 0 4 0 1 2.5", "TRUSS ..."),
        ),
        (
            "0 0 4 0 1 -3",
            parse_truss_argument("0 0 4 0 1 -3", "TRUSS ..."),
        ),
        (
            "0 0 4 0 1 0",
            parse_truss_argument("0 0 4 0 1 0", "TRUSS ..."),
        ),
        (
            "0 0 4 0 1 99999999999",
            parse_truss_argument("0 0 4 0 1 99999999999", "TRUSS ..."),
        ),
    ] {
        let reason = refusal(error, text);
        assert!(reason.contains("truss.payload"), "{text}: {reason}");
    }
    for (text, error) in [
        (
            "0 0 8 0 0.6",
            parse_wall_foundation_argument("0 0 8 0 0.6", "WALLFOUNDATION ..."),
        ),
        (
            "0 0 8 0 0.6 wide",
            parse_wall_foundation_argument("0 0 8 0 0.6 wide", "WALLFOUNDATION ..."),
        ),
    ] {
        let reason = refusal(error, text);
        assert!(
            reason.contains("wallfoundation.payload"),
            "{text}: {reason}"
        );
    }
    for (text, error) in [
        (
            "1.5 -2 0.8",
            parse_pile_foundation_argument("1.5 -2 0.8", "PILEFOUNDATION ..."),
        ),
        (
            "1.5 -2 0.8 deep",
            parse_pile_foundation_argument("1.5 -2 0.8 deep", "PILEFOUNDATION ..."),
        ),
    ] {
        let reason = refusal(error, text);
        assert!(
            reason.contains("pilefoundation.payload"),
            "{text}: {reason}"
        );
    }
    for (text, error) in [
        (
            "0 0 0.1 4 0 0.1",
            parse_rebar_argument("0 0 0.1 4 0 0.1", "REBAR ..."),
        ),
        (
            "0 0 0.1 4 0 0.1 thick",
            parse_rebar_argument("0 0 0.1 4 0 0.1 thick", "REBAR ..."),
        ),
    ] {
        let reason = refusal(error, text);
        assert!(reason.contains("rebar.payload"), "{text}: {reason}");
    }
    for (text, error) in [
        (
            "0 0 4 0 2 0.02",
            parse_rebar_set_argument("0 0 4 0 2 0.02", "REBARSET ..."),
        ),
        (
            "0 0 4 0 2 0.02 wide",
            parse_rebar_set_argument("0 0 4 0 2 0.02 wide", "REBARSET ..."),
        ),
    ] {
        let reason = refusal(error, text);
        assert!(reason.contains("rebarset.payload"), "{text}: {reason}");
    }
    for (selector, marker) in [
        ("MECHANICALEQUIPMENT", "mechanicalequipment"),
        ("PLUMBINGFIXTURE", "plumbingfixture"),
        ("ELECTRICALEQUIPMENT", "electricalequipment"),
        ("LIGHTINGFIXTURE", "lightingfixture"),
    ] {
        for argument in ["1 2 0.8 0.6", "1 2 0.8 0.6 wide"] {
            let reason = refusal(
                parse_equipment_argument(argument, selector, selector, marker),
                selector,
            );
            assert!(
                reason.contains(&format!("{marker}.payload")),
                "{selector} {argument}: {reason}"
            );
        }
    }
    for (text, error) in [
        (
            "0 0 0.5 0.6 0.4",
            parse_duct_fitting_argument("0 0 0.5 0.6 0.4", "DUCTFITTING ..."),
        ),
        (
            "0 0 0.5 0.6 0.4 wide",
            parse_duct_fitting_argument("0 0 0.5 0.6 0.4 wide", "DUCTFITTING ..."),
        ),
    ] {
        let reason = refusal(error, text);
        assert!(reason.contains("ductfitting.payload"), "{text}: {reason}");
    }
    for (text, error) in [
        (
            "0 0 0.5 0.2",
            parse_pipe_fitting_argument("0 0 0.5 0.2", "PIPEFITTING ..."),
        ),
        (
            "0 0 0.5 0.2 wide",
            parse_pipe_fitting_argument("0 0 0.5 0.2 wide", "PIPEFITTING ..."),
        ),
    ] {
        let reason = refusal(error, text);
        assert!(reason.contains("pipefitting.payload"), "{text}: {reason}");
    }
    for argument in ["1", "1 2 3"] {
        let reason = refusal(
            parse_tag_argument(argument, &format!("TAG {argument}")),
            "TAG",
        );
        assert!(reason.contains("tag.payload"), "{argument}: {reason}");
    }
    let reason = refusal(parse_tag_argument("wide 2", "TAG wide 2"), "TAG");
    assert!(reason.contains("tag.payload"), "{reason}");
    for (text, error) in [
        ("1", parse_symbol_argument("1", "SYMBOL 1")),
        ("wide 2", parse_symbol_argument("wide 2", "SYMBOL wide 2")),
    ] {
        let reason = refusal(error, text);
        assert!(reason.contains("symbol.payload"), "{text}: {reason}");
    }
}

#[test]
fn a_bare_tag_carries_the_typed_none_position_payload() {
    // Bare `TAG` must not fall through to `CommandPayload::None`: the host
    // receives `TagInput { position: None }` and places the tag from the
    // current selection, so the refusal is not a payload-shape refusal.
    let session = session(Rc::new(FakeFiles {
        events: RefCell::new(Vec::new()),
    }));
    let error = session.command("TAG").unwrap_err();
    assert!(!error.contains("tag.payload"), "{error}");
}
