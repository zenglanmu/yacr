//! Typed-argument contracts for the round-2 BIM element selectors (`CALLOUT`,
//! `DUPLICATEVIEW`, `TOPOSURFACE`, `BUILDINGPAD`, `BIMZONE`, `HVACZONE`,
//! `MASSINSITU`, `MATERIALTAG`, `COLORFILLLEGEND`).

#![allow(unused_imports, unused_macros)]
use super::super::super::*;
use super::super::test_support::*;
use cad_app::{
    ArchCommand, BuildingPadInput, CalloutInput, ColorFillLegendInput, CommandId, CommandPayload,
    DuplicateViewInput, MassInput, RoomInput, TagInput, ToposurfaceInput,
};
use cad_domain::Point3;

use crate::session::drawing_arguments::{
    parse_bim_zone_argument, parse_building_pad_argument, parse_callout_argument,
    parse_color_fill_legend_argument, parse_duplicate_view_argument, parse_hvac_zone_argument,
    parse_mass_argument, parse_material_tag_argument, parse_toposurface_argument,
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
fn the_round_two_bim_selectors_are_canonical_and_argument_forms_are_split() {
    for (selector, id) in [
        ("CALLOUT", CommandId::Callout),
        ("DUPLICATEVIEW", CommandId::DuplicateView),
        ("TOPOSURFACE", CommandId::Toposurface),
        ("BUILDINGPAD", CommandId::BuildingPad),
        ("BIMZONE", CommandId::BimZone),
        ("HVACZONE", CommandId::HvacZone),
        ("MASSINSITU", CommandId::Mass),
        ("MATERIALTAG", CommandId::MaterialTag),
        ("COLORFILLLEGEND", CommandId::ColorFillLegend),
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
        typed_command_argument("CALLOUT 0 0 4 2 Callout A"),
        Some(("CALLOUT", "0 0 4 2 Callout A"))
    );
    assert_eq!(
        typed_command_argument("DUPLICATEVIEW Level1 Copy1"),
        Some(("DUPLICATEVIEW", "Level1 Copy1"))
    );
    assert_eq!(
        typed_command_argument("TOPOSURFACE Site A"),
        Some(("TOPOSURFACE", "Site A"))
    );
    assert_eq!(typed_command_argument("TOPOSURFACE"), None);
    assert_eq!(
        typed_command_argument("BUILDINGPAD 0 0 8 6 0.5"),
        Some(("BUILDINGPAD", "0 0 8 6 0.5"))
    );
    assert_eq!(
        typed_command_argument("BIMZONE Zone A"),
        Some(("BIMZONE", "Zone A"))
    );
    assert_eq!(
        typed_command_argument("HVACZONE HVAC A"),
        Some(("HVACZONE", "HVAC A"))
    );
    assert_eq!(
        typed_command_argument("MASSINSITU 12.5"),
        Some(("MASSINSITU", "12.5"))
    );
    assert_eq!(
        typed_command_argument("MATERIALTAG 1.5 -2"),
        Some(("MATERIALTAG", "1.5 -2"))
    );
    assert_eq!(typed_command_argument("MATERIALTAG"), None);
    assert_eq!(
        typed_command_argument("COLORFILLLEGEND 0 0 Legend A"),
        Some(("COLORFILLLEGEND", "0 0 Legend A"))
    );
    assert_eq!(
        typed_command_argument("calloutx"),
        None,
        "no mis-spelled selector is admitted"
    );
}

#[test]
fn the_line_parsers_build_the_exact_architecture_payload() {
    assert_eq!(
        architecture(parse_callout_argument("0 0 4 2 窗 A", "CALLOUT ...").expect("callout")),
        ArchCommand::Callout(CalloutInput {
            first: point(0.0, 0.0, 0.0),
            second: point(4.0, 2.0, 0.0),
            name: Some("窗 A".into()),
        })
    );
    assert_eq!(
        architecture(parse_callout_argument("1.5 -2 4 2", "CALLOUT ...").expect("callout")),
        ArchCommand::Callout(CalloutInput {
            first: point(1.5, -2.0, 0.0),
            second: point(4.0, 2.0, 0.0),
            name: None,
        })
    );
    assert_eq!(
        architecture(
            parse_duplicate_view_argument("Level1 Copy1", "DUPLICATEVIEW ...")
                .expect("duplicate view")
        ),
        ArchCommand::DuplicateView(DuplicateViewInput {
            source: "Level1".into(),
            name: "Copy1".into(),
        })
    );
    assert_eq!(
        architecture(parse_toposurface_argument("", "TOPOSURFACE").expect("bare surface")),
        ArchCommand::Toposurface(ToposurfaceInput { name: None })
    );
    assert_eq!(
        architecture(
            parse_toposurface_argument(" 场地 1 ", "TOPOSURFACE 场地 1").expect("named surface")
        ),
        ArchCommand::Toposurface(ToposurfaceInput {
            name: Some("场地 1".into()),
        })
    );
    assert_eq!(
        architecture(
            parse_building_pad_argument("0 0 8 6 0.5 地坪 A", "BUILDINGPAD ...")
                .expect("building pad")
        ),
        ArchCommand::BuildingPad(BuildingPadInput {
            first: point(0.0, 0.0, 0.0),
            second: point(8.0, 6.0, 0.0),
            thickness: 0.5,
            name: Some("地坪 A".into()),
        })
    );
    assert_eq!(
        architecture(parse_bim_zone_argument(" 分区 A ", "BIMZONE ...").expect("zone")),
        ArchCommand::BimZone(RoomInput {
            name: "分区 A".into(),
        })
    );
    assert_eq!(
        architecture(parse_hvac_zone_argument(" 空调 分区 ", "HVACZONE ...").expect("hvac zone")),
        ArchCommand::HvacZone(RoomInput {
            name: "空调 分区".into(),
        })
    );
    assert_eq!(
        architecture(parse_mass_argument("12.5 体量 A", "MASSINSITU ...").expect("mass")),
        ArchCommand::Mass(MassInput {
            height: 12.5,
            name: Some("体量 A".into()),
        })
    );
    assert_eq!(
        architecture(parse_mass_argument("-2", "MASSINSITU -2").expect("unnamed mass")),
        ArchCommand::Mass(MassInput {
            height: -2.0,
            name: None,
        })
    );
    assert_eq!(
        architecture(parse_material_tag_argument("", "MATERIALTAG").expect("bare tag")),
        ArchCommand::MaterialTag(TagInput { position: None })
    );
    assert_eq!(
        architecture(
            parse_material_tag_argument(" 1.5 -2 ", "MATERIALTAG 1.5 -2").expect("placed tag")
        ),
        ArchCommand::MaterialTag(TagInput {
            position: Some([1.5, -2.0]),
        })
    );
    assert_eq!(
        architecture(
            parse_color_fill_legend_argument("0 0 图例 A", "COLORFILLLEGEND ...").expect("legend")
        ),
        ArchCommand::ColorFillLegend(ColorFillLegendInput {
            origin: point(0.0, 0.0, 0.0),
            title: Some("图例 A".into()),
        })
    );
    assert_eq!(
        architecture(
            parse_color_fill_legend_argument("1 -2", "COLORFILLLEGEND 1 -2").expect("untitled")
        ),
        ArchCommand::ColorFillLegend(ColorFillLegendInput {
            origin: point(1.0, -2.0, 0.0),
            title: None,
        })
    );
}

#[test]
fn malformed_lines_are_refused_with_the_selector_marker() {
    for argument in ["0 0 4", "0 0 4 x"] {
        let reason = refusal(
            parse_callout_argument(argument, &format!("CALLOUT {argument}")),
            "CALLOUT",
        );
        assert!(reason.contains("callout.payload"), "{argument}: {reason}");
    }
    for argument in ["OnlyOne", "A B C"] {
        let reason = refusal(
            parse_duplicate_view_argument(argument, &format!("DUPLICATEVIEW {argument}")),
            "DUPLICATEVIEW",
        );
        assert!(
            reason.contains("duplicateview.payload"),
            "{argument}: {reason}"
        );
    }
    for argument in ["0 0 8 6", "0 0 8 6 thick"] {
        let reason = refusal(
            parse_building_pad_argument(argument, &format!("BUILDINGPAD {argument}")),
            "BUILDINGPAD",
        );
        assert!(
            reason.contains("buildingpad.payload"),
            "{argument}: {reason}"
        );
    }
    for argument in ["", "   "] {
        let reason = refusal(
            parse_bim_zone_argument(argument, &format!("BIMZONE{argument}")),
            "BIMZONE",
        );
        assert!(reason.contains("bimzone.payload"), "{argument:?}: {reason}");
        let reason = refusal(
            parse_hvac_zone_argument(argument, &format!("HVACZONE{argument}")),
            "HVACZONE",
        );
        assert!(
            reason.contains("hvaczone.payload"),
            "{argument:?}: {reason}"
        );
    }
    for argument in ["", "tall"] {
        let reason = refusal(
            parse_mass_argument(argument, &format!("MASSINSITU {argument}")),
            "MASSINSITU",
        );
        assert!(reason.contains("mass.payload"), "{argument:?}: {reason}");
    }
    for argument in ["1", "1 2 3", "wide 2"] {
        let reason = refusal(
            parse_material_tag_argument(argument, &format!("MATERIALTAG {argument}")),
            "MATERIALTAG",
        );
        assert!(
            reason.contains("materialtag.payload"),
            "{argument}: {reason}"
        );
    }
    for argument in ["", "0", "x 2"] {
        let reason = refusal(
            parse_color_fill_legend_argument(argument, &format!("COLORFILLLEGEND {argument}")),
            "COLORFILLLEGEND",
        );
        assert!(
            reason.contains("colorfilllegend.payload"),
            "{argument:?}: {reason}"
        );
    }
}

#[test]
fn bare_toposurface_and_material_tag_carry_their_typed_payloads() {
    // Bare `TOPOSURFACE`/`MATERIALTAG` must not fall through to
    // `CommandPayload::None`: the host receives `ToposurfaceInput { name: None }`
    // / `TagInput { position: None }`.
    let session = session(Rc::new(FakeFiles {
        events: RefCell::new(Vec::new()),
    }));
    if let Err(error) = session.command("TOPOSURFACE") {
        assert!(!error.contains("toposurface.payload"), "{error}");
    }
    if let Err(error) = session.command("MATERIALTAG") {
        assert!(!error.contains("materialtag.payload"), "{error}");
    }
    if let Err(error) = session.command("TAG") {
        assert!(!error.contains("tag.payload"), "{error}");
    }
}
