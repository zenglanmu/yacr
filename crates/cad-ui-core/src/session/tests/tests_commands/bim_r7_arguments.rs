//! Typed-argument contracts for the round-7 BIM selectors (`PHASING`,
//! `CURTAINBYFACE`, `SHORTEN`, `MITER`).

#![allow(unused_imports, unused_macros)]
use super::super::super::*;
use super::super::test_support::*;
use cad_app::{
    ArchCommand, CommandId, CommandPayload, CurtainByFaceInput, MiterInput, PhasingInput,
    ShortenInput,
};

use crate::session::drawing_arguments::{
    parse_curtain_by_face_argument, parse_miter_argument, parse_phasing_argument,
    parse_shorten_argument,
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
fn the_round_seven_selectors_are_canonical_and_argument_forms_are_split() {
    for (selector, id) in [
        ("PHASING", CommandId::Phasing),
        ("CURTAINBYFACE", CommandId::CurtainByFace),
        ("SHORTEN", CommandId::Shorten),
        ("MITER", CommandId::Miter),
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
        typed_command_argument("PHASING Existing"),
        Some(("PHASING", "Existing"))
    );
    assert_eq!(
        typed_command_argument("PHASING New Construction"),
        Some(("PHASING", "New Construction"))
    );
    assert_eq!(
        typed_command_argument("CURTAINBYFACE 1.5 0.1 0.2 Curtain A"),
        Some(("CURTAINBYFACE", "1.5 0.1 0.2 Curtain A"))
    );
    assert_eq!(
        typed_command_argument("SHORTEN END 12.5"),
        Some(("SHORTEN", "END 12.5"))
    );
    assert_eq!(
        typed_command_argument("MITER start 45"),
        Some(("MITER", "start 45"))
    );
    assert_eq!(typed_command_argument("phasingx"), None);
    // All four write the document, so all four are Work-only.
    assert!(CommandId::Phasing.requires_work_mode());
    assert!(CommandId::CurtainByFace.requires_work_mode());
    assert!(CommandId::Shorten.requires_work_mode());
    assert!(CommandId::Miter.requires_work_mode());
}

#[test]
fn the_line_parsers_build_the_exact_architecture_payload() {
    assert_eq!(
        architecture(
            parse_phasing_argument("  Existing  ", "PHASING Existing").expect("trimmed phase")
        ),
        ArchCommand::Phasing(PhasingInput {
            name: "Existing".into(),
        })
    );
    assert_eq!(
        architecture(
            parse_phasing_argument("New Construction", "PHASING New Construction")
                .expect("spaced phase")
        ),
        ArchCommand::Phasing(PhasingInput {
            name: "New Construction".into(),
        })
    );
    assert_eq!(
        architecture(
            parse_curtain_by_face_argument("1.5 0.1 0.2", "CURTAINBYFACE 1.5 0.1 0.2")
                .expect("unnamed curtain")
        ),
        ArchCommand::CurtainByFace(CurtainByFaceInput {
            spacing: 1.5,
            mullion: 0.1,
            depth: 0.2,
            panel: None,
            name: None,
        })
    );
    assert_eq!(
        architecture(
            parse_curtain_by_face_argument(
                "-1.5 +0.1 0.2 Curtain A",
                "CURTAINBYFACE -1.5 +0.1 0.2 Curtain A"
            )
            .expect("named curtain")
        ),
        ArchCommand::CurtainByFace(CurtainByFaceInput {
            spacing: -1.5,
            mullion: 0.1,
            depth: 0.2,
            panel: None,
            name: Some("Curtain A".into()),
        })
    );
    assert_eq!(
        architecture(
            parse_curtain_by_face_argument(
                "1.5 0.1 0.2 PANEL 0.05",
                "CURTAINBYFACE 1.5 0.1 0.2 PANEL 0.05"
            )
            .expect("panelled curtain")
        ),
        ArchCommand::CurtainByFace(CurtainByFaceInput {
            spacing: 1.5,
            mullion: 0.1,
            depth: 0.2,
            panel: Some(0.05),
            name: None,
        })
    );
    assert_eq!(
        architecture(
            parse_curtain_by_face_argument(
                "1.5 0.1 0.2 panel +0.05 Curtain A",
                "CURTAINBYFACE 1.5 0.1 0.2 panel +0.05 Curtain A"
            )
            .expect("panelled and named curtain")
        ),
        ArchCommand::CurtainByFace(CurtainByFaceInput {
            spacing: 1.5,
            mullion: 0.1,
            depth: 0.2,
            panel: Some(0.05),
            name: Some("Curtain A".into()),
        })
    );
    assert_eq!(
        architecture(
            parse_curtain_by_face_argument(
                "1.5 0.1 0.2 PaNeL 0.05 PANEL Glass",
                "CURTAINBYFACE 1.5 0.1 0.2 PaNeL 0.05 PANEL Glass"
            )
            .expect("a later PANEL token stays name text")
        ),
        ArchCommand::CurtainByFace(CurtainByFaceInput {
            spacing: 1.5,
            mullion: 0.1,
            depth: 0.2,
            panel: Some(0.05),
            name: Some("PANEL Glass".into()),
        })
    );
    assert_eq!(
        architecture(
            parse_curtain_by_face_argument(
                "1.5 0.1 0.2 Curtain PANEL 0.05",
                "CURTAINBYFACE 1.5 0.1 0.2 Curtain PANEL 0.05"
            )
            .expect("a non-leading PANEL token stays name text")
        ),
        ArchCommand::CurtainByFace(CurtainByFaceInput {
            spacing: 1.5,
            mullion: 0.1,
            depth: 0.2,
            panel: None,
            name: Some("Curtain PANEL 0.05".into()),
        })
    );
    // The parser passes a zero/negative thickness through; the host refuses it
    // as `curtainbyface.panel`.
    for thickness in ["0", "-0.05"] {
        let argument = format!("1.5 0.1 0.2 PANEL {thickness}");
        assert_eq!(
            architecture(
                parse_curtain_by_face_argument(&argument, &format!("CURTAINBYFACE {argument}"))
                    .expect("semantic panel bound is the host's")
            ),
            ArchCommand::CurtainByFace(CurtainByFaceInput {
                spacing: 1.5,
                mullion: 0.1,
                depth: 0.2,
                panel: Some(thickness.parse::<f64>().expect("test thickness")),
                name: None,
            })
        );
    }
    assert_eq!(
        architecture(parse_shorten_argument("end 12.5", "SHORTEN end 12.5").expect("end shorten")),
        ArchCommand::Shorten(ShortenInput {
            end: "END".into(),
            distance: 12.5,
        })
    );
    assert_eq!(
        architecture(
            parse_shorten_argument("START -1.5", "SHORTEN START -1.5").expect("start shorten")
        ),
        ArchCommand::Shorten(ShortenInput {
            end: "START".into(),
            distance: -1.5,
        })
    );
    assert_eq!(
        architecture(parse_miter_argument("Start 45", "MITER Start 45").expect("start miter")),
        ArchCommand::Miter(MiterInput {
            end: "START".into(),
            angle_deg: 45.0,
        })
    );
    assert_eq!(
        architecture(parse_miter_argument("END 22.5", "MITER END 22.5").expect("end miter")),
        ArchCommand::Miter(MiterInput {
            end: "END".into(),
            angle_deg: 22.5,
        })
    );
}

#[test]
fn the_line_parsers_refuse_malformed_lines_by_name() {
    for (argument, text) in [("", "PHASING"), ("   ", "PHASING   ")] {
        let reason = refusal(parse_phasing_argument(argument, text), "empty phase name");
        assert!(reason.starts_with("phasing.payload"), "{reason}");
    }
    for (argument, text) in [
        ("", "CURTAINBYFACE"),
        ("1.5 0.1", "CURTAINBYFACE 1.5 0.1"),
        ("1.5 wide 0.2", "CURTAINBYFACE 1.5 wide 0.2"),
        ("1.5 0.1 deep", "CURTAINBYFACE 1.5 0.1 deep"),
        ("1.5 0.1 0.2 PANEL", "CURTAINBYFACE 1.5 0.1 0.2 PANEL"),
        (
            "1.5 0.1 0.2 panel",
            "CURTAINBYFACE 1.5 0.1 0.2 panel",
        ),
        (
            "1.5 0.1 0.2 PANEL Curtain",
            "CURTAINBYFACE 1.5 0.1 0.2 PANEL Curtain",
        ),
        (
            "1.5 0.1 0.2 PANEL 0.05x",
            "CURTAINBYFACE 1.5 0.1 0.2 PANEL 0.05x",
        ),
    ] {
        let reason = refusal(parse_curtain_by_face_argument(argument, text), argument);
        assert!(reason.starts_with("curtainbyface.payload"), "{reason}");
    }
    for (argument, text) in [
        ("", "SHORTEN"),
        ("END", "SHORTEN END"),
        ("MIDDLE 5", "SHORTEN MIDDLE 5"),
        ("END wide", "SHORTEN END wide"),
        ("END 5 6", "SHORTEN END 5 6"),
    ] {
        let reason = refusal(parse_shorten_argument(argument, text), argument);
        assert!(reason.starts_with("shorten.payload"), "{reason}");
    }
    for (argument, text) in [
        ("", "MITER"),
        ("START", "MITER START"),
        ("TOP 45", "MITER TOP 45"),
        ("START wide", "MITER START wide"),
        ("START 45 90", "MITER START 45 90"),
    ] {
        let reason = refusal(parse_miter_argument(argument, text), argument);
        assert!(reason.starts_with("miter.payload"), "{reason}");
    }
}
