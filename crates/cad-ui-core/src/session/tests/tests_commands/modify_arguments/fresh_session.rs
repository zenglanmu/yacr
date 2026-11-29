#![allow(unused_imports, unused_macros)]
use super::*;

pub(crate) fn fresh_session() -> CadSession {
    session(Rc::new(FakeFiles {
        events: RefCell::new(Vec::new()),
    }))
}
pub(crate) fn corner_modes(session: &CadSession) -> cad_app::ChamferMethod {
    session
        .core
        .controller
        .borrow()
        .session
        .drafting_extras
        .corner_modes()
        .chamfer_method()
}
#[test]
pub(crate) fn pedit_full_option_line_routes_the_edit_payload() {
    use cad_app::{PeditEditCommand, PeditEditOption, PeditVertexAction, PeditVertexCommand};

    for (argument, option) in [
        ("JOIN", PeditEditOption::Join),
        ("J", PeditEditOption::Join),
        ("EDIT", PeditEditOption::EditVertex),
        (
            "EDIT NEXT 2",
            PeditEditOption::Vertex(PeditVertexCommand {
                action: PeditVertexAction::Next { from: 2 },
            }),
        ),
        (
            "EDIT PREVIOUS 1",
            PeditEditOption::Vertex(PeditVertexCommand {
                action: PeditVertexAction::Previous { from: 1 },
            }),
        ),
        (
            "EDIT MOVE 1 2.5 -3",
            PeditEditOption::Vertex(PeditVertexCommand {
                action: PeditVertexAction::Move {
                    vertex: 1,
                    point: cad_domain::Point3 {
                        x: 2.5,
                        y: -3.0,
                        z: 0.0,
                    },
                },
            }),
        ),
        (
            "EDIT INSERT 0 4 1 2",
            PeditEditOption::Vertex(PeditVertexCommand {
                action: PeditVertexAction::Insert {
                    after: 0,
                    point: cad_domain::Point3 {
                        x: 4.0,
                        y: 1.0,
                        z: 2.0,
                    },
                },
            }),
        ),
        (
            "EDIT STRAIGHTEN 0 3",
            PeditEditOption::Vertex(PeditVertexCommand {
                action: PeditVertexAction::Straighten { first: 0, last: 3 },
            }),
        ),
        (
            "EDIT TANGENT 2 45",
            PeditEditOption::Vertex(PeditVertexCommand {
                action: PeditVertexAction::Tangent {
                    vertex: 2,
                    angle_degrees: 45.0,
                },
            }),
        ),
        (
            "EDIT WIDTH",
            PeditEditOption::Vertex(PeditVertexCommand {
                action: PeditVertexAction::WidthNeedsArguments,
            }),
        ),
        (
            "EDIT WIDTH 0 2 2",
            PeditEditOption::Vertex(PeditVertexCommand {
                action: PeditVertexAction::Width {
                    segment: 0,
                    start_width: 2.0,
                    end_width: 2.0,
                },
            }),
        ),
        ("FIT", PeditEditOption::Fit),
        ("DECURVE", PeditEditOption::Decurve),
        ("UNDO", PeditEditOption::Undo),
        ("WIDTH 1.5", PeditEditOption::Width(1.5)),
        ("SPLINE 32", PeditEditOption::Spline { precision: 32 }),
        ("SPLINE", PeditEditOption::Spline { precision: 8 }),
        ("LTYPE GEN", PeditEditOption::LtypeGen { enabled: true }),
        ("LTYPE OFF", PeditEditOption::LtypeGen { enabled: false }),
    ] {
        assert_eq!(
            parse_pedit_edit_argument(argument),
            Some(PeditEditCommand {
                option,
                convert: false
            }),
            "{argument}"
        );
    }
    // The PEDITACCEPT answer prefixes the option in both documented spellings.
    assert_eq!(
        parse_pedit_edit_argument("CONVERT Y JOIN"),
        Some(PeditEditCommand {
            option: PeditEditOption::Join,
            convert: true
        })
    );
    assert_eq!(
        parse_pedit_edit_argument("N FIT"),
        Some(PeditEditCommand {
            option: PeditEditOption::Fit,
            convert: false
        })
    );
    // An answer alone has no option to run.
    assert_eq!(parse_pedit_edit_argument("Y"), None);
    assert_eq!(parse_pedit_edit_argument("CONVERT Y"), None);
    for refused in [
        "SPLINE 100",
        "SPLINE 3.5",
        "WIDTH",
        "LTYPE MAYBE",
        "CLOSE OPEN",
        // A malformed `Edit vertex` sub-menu is refused, never defaulted.
        "EDIT NEXT",
        "EDIT NEXT x",
        "EDIT MOVE 1 2",
        "EDIT INSERT 0 1 2 3 4",
        "EDIT STRAIGHTEN 0",
        "EDIT TANGENT 1",
        "EDIT BOGUS",
    ] {
        assert_eq!(parse_pedit_edit_argument(refused), None, "{refused:?}");
    }
    let reason = invalid_pedit_edit_argument_reason("PEDIT SPLINE 100");
    assert!(reason.contains("SPLINE [0-99]"), "{reason}");

    // The legacy three keep `PeditOption`; every other line reaches `PeditEdit`
    // (the absent selection is the application's named refusal).
    assert_eq!(
        parse_pedit_argument("CLOSE"),
        Some(cad_app::PeditOption::Close)
    );
    let session = fresh_session();
    let error = session.command("PEDIT JOIN").unwrap_err();
    assert!(error.contains("pedit"), "{error}");
    let error = session.command("PEDIT CONVERT Y JOIN").unwrap_err();
    assert!(error.contains("pedit"), "{error}");
    let error = session.command("PEDIT Y").unwrap_err();
    assert!(error.contains("SPLINE [0-99]"), "{error}");
    // Bare PEDIT keeps today's behaviour exactly.
    assert_eq!(typed_command_argument("PEDIT"), None);
    let error = session.command("PEDIT").unwrap_err();
    assert!(error.contains("pedit.needs_option"), "{error}");
}
#[test]
pub(crate) fn join_options_parse_and_bare_join_keeps_source_object_mode() {
    use cad_app::{JoinMode, JoinOptions};

    assert_eq!(
        parse_join_argument("MULTIPLE"),
        Some(JoinOptions {
            close: false,
            mode: JoinMode::Multiple
        })
    );
    assert_eq!(
        parse_join_argument("close"),
        Some(JoinOptions {
            close: true,
            mode: JoinMode::SourceObject
        })
    );
    assert_eq!(
        parse_join_argument("CLOSE MULTIPLE"),
        Some(JoinOptions {
            close: true,
            mode: JoinMode::Multiple
        })
    );
    for refused in ["MULTIPLE MULTIPLE", "CLOSE CLOSE", "ALL", "C M CLOSE"] {
        assert_eq!(parse_join_argument(refused), None, "{refused:?}");
    }
    let reason = invalid_join_argument_reason("JOIN ALL");
    assert!(reason.contains("MULTIPLE and/or CLOSE"), "{reason}");
    assert_eq!(
        typed_command_argument("JOIN MULTIPLE"),
        Some(("JOIN", "MULTIPLE"))
    );
    assert_eq!(typed_command_argument("JOIN"), None);
    let session = fresh_session();
    let error = session.command("JOIN MULTIPLE").unwrap_err();
    assert!(error.contains("join.needs_two"), "{error}");
    // A bare JOIN keeps the source-object, no-close path (same refusal here).
    let error = session.command("JOIN").unwrap_err();
    assert!(error.contains("join.needs_two"), "{error}");
}
#[test]
pub(crate) fn offset_options_parse_and_store_the_session_defaults() {
    assert_eq!(
        parse_offset_argument("2.5"),
        Some(OffsetArgument::Distance(2.5))
    );
    assert_eq!(
        parse_offset_argument("DISTANCE 2.5"),
        Some(OffsetArgument::Distance(2.5))
    );
    assert_eq!(
        parse_offset_argument("THROUGH"),
        Some(OffsetArgument::Through)
    );
    assert_eq!(parse_offset_argument("T"), Some(OffsetArgument::Through));
    assert_eq!(
        parse_offset_argument("ERASE"),
        Some(OffsetArgument::ToggleErase)
    );
    assert_eq!(
        parse_offset_argument("LAYER CURRENT"),
        Some(OffsetArgument::Layer { current: true })
    );
    assert_eq!(
        parse_offset_argument("L SOURCE"),
        Some(OffsetArgument::Layer { current: false })
    );
    assert_eq!(
        parse_offset_argument("MULTIPLE"),
        Some(OffsetArgument::Multiple)
    );
    assert_eq!(parse_offset_argument("U"), Some(OffsetArgument::Undo));
    for refused in ["0", "-2", "LAYER", "LAYER OTHER", "THROUGH 2", "1 2"] {
        assert_eq!(parse_offset_argument(refused), None, "{refused:?}");
    }
    let reason = invalid_offset_argument_reason("OFFSET LAYER OTHER");
    assert!(reason.contains("LAYER CURRENT|SOURCE"), "{reason}");
    assert_eq!(
        typed_command_argument("OFFSET 2.5"),
        Some(("OFFSET", "2.5"))
    );

    let session = fresh_session();
    let options = || session.core.controller.borrow().session.modify_options;
    assert!(options().offset_is_default());
    session.command("OFFSET 2.5").expect("distance stores");
    assert_eq!(options().offset_distance(), Some(2.5));
    session.command("OFFSET THROUGH").expect("Through stores");
    assert_eq!(options().offset_distance(), None);
    session.command("OFFSET ERASE").expect("erase toggles");
    assert!(options().offset_erase());
    session.command("OFFSET ERASE").expect("erase toggles back");
    assert!(!options().offset_erase());
    session
        .command("OFFSET LAYER CURRENT")
        .expect("layer stores");
    assert!(options().offset_current_layer());
    session
        .command("OFFSET LAYER SOURCE")
        .expect("layer stores");
    assert!(!options().offset_current_layer());

    // Multiple is refused by name: the fixed-step capture takes one side point.
    let error = session.command("OFFSET MULTIPLE").unwrap_err();
    assert!(error.contains("offset.multiple_not_interactive"), "{error}");
    // Bare OFFSET keeps the interactive capture (no typed payload).
    assert_eq!(typed_command_argument("OFFSET"), None);
}
#[test]
pub(crate) fn mirror_options_parse_and_store_the_session_defaults() {
    assert_eq!(
        parse_mirror_argument("TEXT 1"),
        Some(MirrorArgument::MirrorText(true))
    );
    assert_eq!(
        parse_mirror_argument("mirrortext 0"),
        Some(MirrorArgument::MirrorText(false))
    );
    assert_eq!(
        parse_mirror_argument("ERASE YES"),
        Some(MirrorArgument::Erase(true))
    );
    assert_eq!(
        parse_mirror_argument("ERASE NO"),
        Some(MirrorArgument::Erase(false))
    );
    for refused in ["TEXT", "TEXT 2", "ERASE MAYBE", "YES", "TEXT 1 EXTRA"] {
        assert_eq!(parse_mirror_argument(refused), None, "{refused:?}");
    }
    let reason = invalid_mirror_argument_reason("MIRROR TEXT 2");
    assert!(reason.contains("TEXT 0|1"), "{reason}");
    assert_eq!(
        typed_command_argument("MIRROR TEXT 1"),
        Some(("MIRROR", "TEXT 1"))
    );
    assert_eq!(typed_command_argument("MIRROR"), None);

    let session = fresh_session();
    let options = || session.core.controller.borrow().session.modify_options;
    assert!(options().mirror_is_default());
    session.command("MIRROR TEXT 1").expect("MIRRTEXT stores");
    assert!(options().mirrortext());
    session.command("MIRROR ERASE YES").expect("erase stores");
    assert!(options().mirror_erase());
    session.command("MIRROR TEXT 0").expect("MIRRTEXT stores");
    assert!(!options().mirrortext());
}
#[test]
pub(crate) fn explode_mode_argument_parses_and_stores_the_session_explmode_switch() {
    assert_eq!(parse_explode_argument("MODE 0"), Some(false));
    assert_eq!(parse_explode_argument("mode 1"), Some(true));
    assert_eq!(parse_explode_argument("EXPLMODE OFF"), Some(false));
    assert_eq!(parse_explode_argument("EXPMODE ON"), Some(true));
    for refused in ["MODE", "MODE 2", "0", "MODE 1 EXTRA", "MIRROR 1"] {
        assert_eq!(parse_explode_argument(refused), None, "{refused:?}");
    }
    assert_eq!(
        typed_command_argument("EXPLODE MODE 1"),
        Some(("EXPLODE", "MODE 1"))
    );
    assert_eq!(typed_command_argument("EXPLODE"), None);

    let session = fresh_session();
    assert!(session.core.controller.borrow().session.explode_mode());
    session.command("EXPLODE MODE 0").expect("EXPLMODE stores");
    assert!(!session.core.controller.borrow().session.explode_mode());
    session
        .command("EXPLODE EXPLMODE 1")
        .expect("EXPLMODE stores");
    assert!(session.core.controller.borrow().session.explode_mode());
}
