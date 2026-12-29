//! Typed-argument contracts for the round-6 BIM selectors (`COVER`,
//! `WALLBYFACE`, `ROOFBYFACE`, `WORKPLANESET`, `WORKPLANESHOW`).

#![allow(unused_imports, unused_macros)]
use super::super::super::*;
use super::super::test_support::*;
use cad_app::{
    ArchCommand, CommandId, CommandPayload, RebarCoverInput, RoofByFaceInput, WallByFaceInput,
    WorkPlaneSetInput, WorkPlaneShowInput,
};

use crate::session::drawing_arguments::{
    parse_rebar_cover_argument, parse_roof_by_face_argument, parse_wall_by_face_argument,
    parse_work_plane_set_argument, parse_work_plane_show_argument,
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
fn the_round_six_selectors_are_canonical_and_argument_forms_are_split() {
    for (selector, id) in [
        ("COVER", CommandId::RebarCover),
        ("WALLBYFACE", CommandId::WallByFace),
        ("ROOFBYFACE", CommandId::RoofByFace),
        ("WORKPLANESET", CommandId::WorkPlaneSet),
        ("WORKPLANESHOW", CommandId::WorkPlaneShow),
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
        typed_command_argument("COVER 30 Concrete A"),
        Some(("COVER", "30 Concrete A"))
    );
    assert_eq!(
        typed_command_argument("WALLBYFACE 0.25 Wall A"),
        Some(("WALLBYFACE", "0.25 Wall A"))
    );
    assert_eq!(
        typed_command_argument("ROOFBYFACE 0.3 Roof A"),
        Some(("ROOFBYFACE", "0.3 Roof A"))
    );
    assert_eq!(
        typed_command_argument("WORKPLANESET Z 10"),
        Some(("WORKPLANESET", "Z 10"))
    );
    assert_eq!(
        typed_command_argument("WORKPLANESHOW ON"),
        Some(("WORKPLANESHOW", "ON"))
    );
    assert_eq!(typed_command_argument("coverx"), None);
    // The work-plane commands are Viewer-legal; the cover and by-face commands write.
    assert!(!CommandId::WorkPlaneSet.requires_work_mode());
    assert!(!CommandId::WorkPlaneShow.requires_work_mode());
    assert!(CommandId::RebarCover.requires_work_mode());
    assert!(CommandId::WallByFace.requires_work_mode());
    assert!(CommandId::RoofByFace.requires_work_mode());
}

#[test]
fn the_line_parsers_build_the_exact_architecture_payload() {
    assert_eq!(
        architecture(
            parse_rebar_cover_argument("30 Concrete A", "COVER 30 Concrete A")
                .expect("named cover")
        ),
        ArchCommand::RebarCover(RebarCoverInput {
            distance: 30.0,
            name: Some("Concrete A".into()),
        })
    );
    assert_eq!(
        architecture(
            parse_rebar_cover_argument("25.5", "COVER 25.5").expect("unnamed cover")
        ),
        ArchCommand::RebarCover(RebarCoverInput {
            distance: 25.5,
            name: None,
        })
    );
    assert_eq!(
        architecture(
            parse_wall_by_face_argument("0.25 Wall A", "WALLBYFACE 0.25 Wall A")
                .expect("named wall")
        ),
        ArchCommand::WallByFace(WallByFaceInput {
            thickness: 0.25,
            name: Some("Wall A".into()),
        })
    );
    assert_eq!(
        architecture(
            parse_wall_by_face_argument("3", "WALLBYFACE 3").expect("unnamed wall")
        ),
        ArchCommand::WallByFace(WallByFaceInput {
            thickness: 3.0,
            name: None,
        })
    );
    assert_eq!(
        architecture(
            parse_roof_by_face_argument("-0.5 Roof A", "ROOFBYFACE -0.5 Roof A")
                .expect("named roof")
        ),
        ArchCommand::RoofByFace(RoofByFaceInput {
            thickness: -0.5,
            name: Some("Roof A".into()),
        })
    );
    assert_eq!(
        architecture(
            parse_roof_by_face_argument("0.3", "ROOFBYFACE 0.3").expect("unnamed roof")
        ),
        ArchCommand::RoofByFace(RoofByFaceInput {
            thickness: 0.3,
            name: None,
        })
    );
    for (line, axis, offset) in [
        ("z 10.5", "Z", 10.5),
        ("X -2.5", "X", -2.5),
        ("y +0.25", "Y", 0.25),
    ] {
        assert_eq!(
            architecture(
                parse_work_plane_set_argument(line, &format!("WORKPLANESET {line}"))
                    .expect("work plane set")
            ),
            ArchCommand::WorkPlaneSet(WorkPlaneSetInput {
                axis: axis.into(),
                offset,
            })
        );
    }
    for (argument, mode) in [
        ("", WorkPlaneShowInput::Toggle),
        ("   ", WorkPlaneShowInput::Toggle),
        ("ON", WorkPlaneShowInput::On),
        ("on", WorkPlaneShowInput::On),
        ("OFF", WorkPlaneShowInput::Off),
        ("off", WorkPlaneShowInput::Off),
        ("TOGGLE", WorkPlaneShowInput::Toggle),
        ("toggle", WorkPlaneShowInput::Toggle),
    ] {
        assert_eq!(
            architecture(
                parse_work_plane_show_argument(argument, &format!("WORKPLANESHOW {argument}"))
                    .expect("work plane show")
            ),
            ArchCommand::WorkPlaneShow(mode),
            "{argument:?}"
        );
    }
}

#[test]
fn the_line_parsers_refuse_malformed_lines_by_name() {
    for argument in ["", "   ", "abc", "NaN", "Infinity"] {
        assert!(refusal(
            parse_rebar_cover_argument(argument, &format!("COVER {argument}")),
            "cover"
        )
        .starts_with("cover.payload:"));
    }
    for argument in ["", "   ", "abc", "NaN"] {
        assert!(refusal(
            parse_wall_by_face_argument(argument, &format!("WALLBYFACE {argument}")),
            "wall"
        )
        .starts_with("wallbyface.payload:"));
        assert!(refusal(
            parse_roof_by_face_argument(argument, &format!("ROOFBYFACE {argument}")),
            "roof"
        )
        .starts_with("roofbyface.payload:"));
    }
    for argument in ["", "   ", "Q 1", "X 1 2", "X"] {
        let reason = refusal(
            parse_work_plane_set_argument(argument, &format!("WORKPLANESET {argument}")),
            "work plane set",
        );
        if argument.trim() == "X" {
            assert!(reason.starts_with("workplaneset.offset:"), "{reason}");
        } else {
            assert!(reason.starts_with("workplaneset.argument:"), "{reason}");
        }
    }
    for argument in ["NaN", "Infinity", "abc", "1.2.3"] {
        let reason = refusal(
            parse_work_plane_set_argument(&format!("X {argument}"), "WORKPLANESET X ..."),
            "work plane offset",
        );
        assert!(reason.starts_with("workplaneset.offset:"), "{reason}");
    }
    for argument in ["MAYBE", "ON OFF", "TRUE"] {
        let reason = refusal(
            parse_work_plane_show_argument(argument, &format!("WORKPLANESHOW {argument}")),
            "work plane show",
        );
        assert!(reason.starts_with("workplaneshow.argument:"), "{reason}");
    }
}

#[test]
fn the_bare_work_plane_show_reaches_the_host_as_a_toggle() {
    // Bare `WORKPLANESHOW` must dispatch the typed `Toggle` payload instead of
    // falling through to a payload-free refusal.
    let session = session(Rc::new(FakeFiles {
        events: RefCell::new(Vec::new()),
    }));
    let result = session.command("WORKPLANESHOW");
    if let Err(error) = result {
        assert!(
            !error.contains("workplaneshow.argument") && !error.contains("workplaneshow.payload"),
            "bare WORKPLANESHOW reaches the application with a typed payload: {error}"
        );
    }
    for line in ["WORKPLANESHOW ON", "WORKPLANESHOW off", "WORKPLANESHOW TOGGLE"] {
        let result = session.command(line);
        if let Err(error) = result {
            assert!(
                !error.contains("workplaneshow.argument"),
                "{line}: {error}"
            );
        }
    }
}
