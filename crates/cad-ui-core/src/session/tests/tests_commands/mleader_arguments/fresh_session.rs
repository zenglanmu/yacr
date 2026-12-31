#![allow(unused_imports, unused_macros)]
use super::*;

pub(crate) fn fresh_session() -> CadSession {
    session(Rc::new(FakeFiles {
        events: RefCell::new(Vec::new()),
    }))
}
pub(crate) fn point(x: f64, y: f64) -> Point3 {
    Point3 { x, y, z: 0.0 }
}
#[test]
pub(crate) fn mledit_argument_is_an_option_plus_the_pick_or_the_band() {
    assert_eq!(
        parse_mledit_argument("MERGE 2 3"),
        Some(MlEditCommand {
            mode: MlEditMode::Merge,
            first: point(2.0, 3.0),
            second: None,
        })
    );
    for (word, mode) in [
        ("CLOSED", MlEditMode::Closed),
        ("CROSS", MlEditMode::Cross),
        ("TEE", MlEditMode::Tee),
        ("OPEN", MlEditMode::Open),
    ] {
        let parsed = parse_mledit_argument(&format!("{word} -1.5 4")).expect("cleanup/open form");
        assert_eq!(parsed.mode, mode);
        assert_eq!(parsed.first, point(-1.5, 4.0));
        assert_eq!(parsed.second, None);
    }
    assert_eq!(
        parse_mledit_argument("BREAK 0 0 10 2"),
        Some(MlEditCommand {
            mode: MlEditMode::Break,
            first: point(0.0, 0.0),
            second: Some(point(10.0, 2.0)),
        })
    );
    // The grammar is strict: the wrong coordinate count for the option, an
    // unknown option, an exponent or a missing token is refused.
    for refused in [
        "",
        "MERGE",
        "MERGE 2",
        "MERGE 2 3 4",
        "BREAK 0 0 1",
        "BREAK 0 0 1 1 2",
        "OPEN 1e3 0",
        "ZOOM 1 2",
    ] {
        assert_eq!(parse_mledit_argument(refused), None, "{refused}");
    }
}
#[test]
pub(crate) fn mleaderalign_argument_is_a_mode_and_an_optional_positive_spacing() {
    assert_eq!(
        parse_mleaderalign_argument("LEFT"),
        Some(MLeaderAlignCommand {
            mode: MLeaderAlignMode::Left,
            spacing: None,
        })
    );
    assert_eq!(
        parse_mleaderalign_argument("right 2.5"),
        Some(MLeaderAlignCommand {
            mode: MLeaderAlignMode::Right,
            spacing: Some(2.5),
        })
    );
    assert_eq!(
        parse_mleaderalign_argument("C"),
        Some(MLeaderAlignCommand {
            mode: MLeaderAlignMode::Center,
            spacing: None,
        })
    );
    for refused in [
        "", "MIDDLE", "LEFT 0", "LEFT -1", "LEFT 2 3", "LEFT NaN", "LEFT 1e2",
    ] {
        assert_eq!(parse_mleaderalign_argument(refused), None, "{refused}");
    }
}
#[test]
pub(crate) fn mleaderedit_argument_adds_at_a_point_or_removes_a_zero_based_index() {
    assert_eq!(
        parse_mleaderedit_argument("ADD 5 -2"),
        Some(MLeaderEditCommand {
            action: MLeaderEditAction::Add {
                arrow: point(5.0, -2.0)
            },
        })
    );
    assert_eq!(
        parse_mleaderedit_argument("REMOVE 1"),
        Some(MLeaderEditCommand {
            action: MLeaderEditAction::Remove { line_index: 1 },
        })
    );
    for refused in [
        "",
        "ADD",
        "ADD 1",
        "ADD 1 2 3",
        "REMOVE",
        "REMOVE -1",
        "REMOVE 1.0",
        "REMOVE 1 2",
        "DELETE 1",
        // Markers/landing toggles are not modelled options.
        "LANDING 0",
        // The per-line override forms are strict too: one index, one value.
        "PATHTYPE",
        "PATHTYPE 0",
        "PATHTYPE 0 CURVE",
        "PATHTYPE 0 SPLINE 1",
        "PATHTYPE -1 SPLINE",
        "ARROWSIZE 0",
        "ARROWSIZE 0 0",
        "ARROWSIZE 0 -1",
        "ARROWSIZE 0 x",
        "BYSTYLE 0",
        "BYSTYLE 0 COLOR",
        "BYSTYLE 0 PATH 1",
    ] {
        assert_eq!(parse_mleaderedit_argument(refused), None, "{refused}");
    }
}
#[test]
pub(crate) fn mleaderedit_argument_sets_and_clears_one_lines_own_overrides() {
    // The three path types map onto the DXF `170` codes; the two clearable fields
    // onto the two `93` override bits this build models.
    for (token, path_type) in [
        ("LINE", MLeaderPathType::StraightLineSegments),
        ("spline", MLeaderPathType::Spline),
        ("Invisible", MLeaderPathType::Invisible),
    ] {
        assert_eq!(
            parse_mleaderedit_argument(&format!("PATHTYPE 2 {token}")),
            Some(MLeaderEditCommand {
                action: MLeaderEditAction::SetPathType {
                    line_index: 2,
                    path_type,
                },
            })
        );
    }
    assert_eq!(
        parse_mleaderedit_argument("ARROWSIZE 0 2.5"),
        Some(MLeaderEditCommand {
            action: MLeaderEditAction::SetArrowheadSize {
                line_index: 0,
                size: 2.5,
            },
        })
    );
    for (token, field) in [
        ("PATH", MLeaderLineOverrideField::PathType),
        ("arrow", MLeaderLineOverrideField::ArrowheadSize),
    ] {
        assert_eq!(
            parse_mleaderedit_argument(&format!("BYSTYLE 1 {token}")),
            Some(MLeaderEditCommand {
                action: MLeaderEditAction::ClearOverride {
                    line_index: 1,
                    field,
                },
            })
        );
    }
}
#[test]
pub(crate) fn mleaderedit_argument_text_takes_the_annotation_remainder() {
    // `TEXT` is the annotation-content action: everything after the keyword is
    // the stored string, so internal and trailing spaces survive and only the
    // leading separator is dropped (the `MLEADER` / `TOLERANCE` remainder rule).
    assert_eq!(
        parse_mleaderedit_argument("TEXT Ground floor"),
        Some(MLeaderEditCommand {
            action: MLeaderEditAction::SetText {
                text: "Ground floor".into(),
            },
        })
    );
    assert_eq!(
        parse_mleaderedit_argument("text  two  words "),
        Some(MLeaderEditCommand {
            action: MLeaderEditAction::SetText {
                text: "two  words ".into(),
            },
        })
    );
    // No text is *not* a grammar error: the parser hands over an empty string so
    // the command layer answers with its own `mleaderedit.text` refusal.
    for empty in ["TEXT", "TEXT   "] {
        assert_eq!(
            parse_mleaderedit_argument(empty),
            Some(MLeaderEditCommand {
                action: MLeaderEditAction::SetText {
                    text: String::new(),
                },
            }),
            "{empty:?}"
        );
    }
    // A word that merely starts with TEXT is not the option.
    for refused in ["TEXTUAL A", "TEXTURE 0"] {
        assert_eq!(parse_mleaderedit_argument(refused), None, "{refused}");
    }
}
#[test]
pub(crate) fn mleader_argument_is_the_creation_line_with_an_optional_option_prefix() {
    // The plain form: four coordinates and the text remainder.
    assert_eq!(
        parse_mleader_argument("0 0 10 2 Note"),
        Ok(MLeaderCreateInput {
            arrow: point(0.0, 0.0),
            landing: point(10.0, 2.0),
            text: "Note".into(),
            style: None,
            dogleg_length: None,
            dogleg_angle: None,
            attachment: None,
            text_angle: None,
            path_type: None,
            content: None,
        })
    );
    // The text is the remainder: internal and trailing spaces survive, the leading
    // separator does not (the same policy `TOLERANCE` documents).
    assert_eq!(
        parse_mleader_argument("0 0 10 2  two  words "),
        Ok(MLeaderCreateInput {
            arrow: point(0.0, 0.0),
            landing: point(10.0, 2.0),
            text: "two  words ".into(),
            style: None,
            dogleg_length: None,
            dogleg_angle: None,
            attachment: None,
            text_angle: None,
            path_type: None,
            content: None,
        })
    );
    // The option prefix, in any order; `DOGLEGANGLE` is degrees on the line and
    // radians in the payload.
    let parsed = parse_mleader_argument("attach 1 4 DOGLEGANGLE 90 dogleg 2.5 -3 1 7 2 label")
        .expect("the option prefix is admitted");
    assert_eq!(parsed.arrow, point(-3.0, 1.0));
    assert_eq!(parsed.landing, point(7.0, 2.0));
    assert_eq!(parsed.text, "label");
    assert_eq!(parsed.dogleg_length, Some(2.5));
    let angle = parsed.dogleg_angle.expect("DOGLEGANGLE is stored");
    assert!(
        (angle - std::f64::consts::FRAC_PI_2).abs() < 1e-12,
        "{angle}"
    );
    assert_eq!(
        parsed.attachment,
        Some(MLeaderAttachment { point: 1, left: 4 })
    );

    // The angle constraint takes a **mode** (DXF 174/175 stores an angle type)
    // and both spellings are admitted; a numeric rotation is refused by name.
    assert_eq!(
        parse_mleader_argument("TEXTANGLE PARALLEL 0 0 10 2 Note"),
        Ok(MLeaderCreateInput {
            arrow: point(0.0, 0.0),
            landing: point(10.0, 2.0),
            text: "Note".into(),
            style: None,
            dogleg_length: None,
            dogleg_angle: None,
            attachment: None,
            text_angle: Some(MLeaderTextAngle::ParallelToLastLeaderLine),
            path_type: None,
            content: None,
        })
    );
    assert_eq!(
        parse_mleader_argument("angle optimized 0 0 10 2 Note")
            .expect("the ANGLE alias")
            .text_angle,
        Some(MLeaderTextAngle::Optimized)
    );
    assert_eq!(
        parse_mleader_argument("TEXTANGLE 90 0 0 10 2 Note"),
        Err(MLeaderParseError::TextAngle(
            MLeaderTextAngleError::RotationAngle("90".to_string())
        ))
    );
    for non_finite in ["nan", "inf", "-inf"] {
        assert_eq!(
            parse_mleader_argument(&format!("TEXTANGLE {non_finite} 0 0 10 2 Note")),
            Err(MLeaderParseError::TextAngle(
                MLeaderTextAngleError::RotationAngle(non_finite.to_string())
            )),
            "{non_finite}"
        );
    }
    assert_eq!(
        parse_mleader_argument("TEXTANGLE diagonal 0 0 10 2 Note"),
        Err(MLeaderParseError::TextAngle(
            MLeaderTextAngleError::UnknownMode("diagonal".to_string())
        ))
    );
    // `STYLE` takes one name token (a single token, like the rest of the line).
    assert_eq!(
        parse_mleader_argument("STYLE Callout 0 0 10 2 Note")
            .expect("the style selector")
            .style
            .as_deref(),
        Some("Callout")
    );
    // A duplicated option is outside the grammar either way.
    assert_eq!(
        parse_mleader_argument("STYLE A STYLE B 0 0 10 2 Note"),
        Err(MLeaderParseError::Invalid)
    );
    assert_eq!(
        parse_mleader_argument("TEXTANGLE PARALLEL ANGLE HORIZONTAL 0 0 10 2 Note"),
        Err(MLeaderParseError::Invalid)
    );

    // `CONTENT` selects the annotation kind: `MTEXT` (the default), `TOLERANCE`
    // (the trailing text is the frame string) and `BLOCK <name>` (one name token).
    assert_eq!(
        parse_mleader_argument("CONTENT MTEXT 0 0 10 2 Note")
            .expect("CONTENT MTEXT")
            .content,
        Some(MLeaderContentSpec::MText)
    );
    assert_eq!(
        parse_mleader_argument("content block Door 0 0 10 2")
            .expect("CONTENT BLOCK")
            .content,
        Some(MLeaderContentSpec::Block("Door".into()))
    );
    let frame =
        parse_mleader_argument("CONTENT TOLERANCE 0 0 10 2 |0.05|A|B").expect("CONTENT TOLERANCE");
    assert_eq!(frame.content, Some(MLeaderContentSpec::Tolerance));
    assert_eq!(frame.text, "|0.05|A|B");
    assert_eq!(
        parse_mleader_argument("0 0 10 2 Note")
            .expect("no CONTENT option")
            .content,
        None
    );

    // `PATHTYPE` names the created leader line's own path type. Both supported
    // paths are admitted case-insensitively; `INVISIBLE` is outside the creation
    // grammar (creation always derives a visible leader path).
    for (text, expected) in [
        ("PATHTYPE SPLINE 0 0 10 2 Note", MLeaderPathType::Spline),
        (
            "pathtype line 0 0 10 2 Note",
            MLeaderPathType::StraightLineSegments,
        ),
        (
            "STYLE Callout PATHTYPE SPLINE 0 0 10 2 Note",
            MLeaderPathType::Spline,
        ),
    ] {
        assert_eq!(
            parse_mleader_argument(text)
                .unwrap_or_else(|error| panic!("{text}: {error:?}"))
                .path_type,
            Some(expected),
            "{text}"
        );
    }
    for refused in [
        "PATHTYPE INVISIBLE 0 0 10 2 Note",
        "PATHTYPE 0 0 10 2 Note",
        "PATHTYPE SPLINE PATHTYPE LINE 0 0 10 2 Note",
    ] {
        assert_eq!(
            parse_mleader_argument(refused),
            Err(MLeaderParseError::Invalid),
            "{refused}"
        );
    }
    for refused in [
        // a duplicated option
        "CONTENT MTEXT CONTENT BLOCK A 0 0 10 2",
        // an unknown kind (the three stored kinds are the whole set)
        "CONTENT TEXT 0 0 10 2 Note",
        // `BLOCK` needs its name token, so the coordinates cannot follow directly
        "CONTENT BLOCK 0 0 10 2",
        "CONTENT",
    ] {
        assert_eq!(
            parse_mleader_argument(refused),
            Err(MLeaderParseError::Invalid),
            "{refused}"
        );
    }

    // A missing text is *not* a grammar error either: it creates a content-less
    // leader, so the parser hands over an empty string.
    assert_eq!(
        parse_mleader_argument("0 0 10 2"),
        Ok(MLeaderCreateInput {
            arrow: point(0.0, 0.0),
            landing: point(10.0, 2.0),
            text: String::new(),
            style: None,
            dogleg_length: None,
            dogleg_angle: None,
            attachment: None,
            text_angle: None,
            path_type: None,
            content: None,
        })
    );
    for refused in [
        "",
        "0",
        "0 0",
        "0 0 10",
        "DOGLEG",
        "DOGLEG 0 0 0 10 2 Note", // a dogleg length must be positive
        "DOGLEGANGLE x 0 0 10 2 Note",
        "DOGLEG 1 DOGLEG 2 0 0 10 2 Note",
        "ATTACH 1 0 0 10 2 Note", // the pair needs two codes
        "ATTACH x 1 0 0 10 2 Note",
        "Note 0 0 10 2", // the options are a prefix, not a suffix
    ] {
        assert_eq!(
            parse_mleader_argument(refused),
            Err(MLeaderParseError::Invalid),
            "{refused}"
        );
    }
}
#[test]
pub(crate) fn tolerance_argument_is_a_corner_and_the_text_remainder() {
    assert_eq!(
        parse_tolerance_argument("1.5 -2 |0.05|A"),
        Some(ToleranceCommand {
            origin: point(1.5, -2.0),
            text: "|0.05|A".into(),
        })
    );
    // The remainder is kept verbatim (internal spaces preserved); a missing text
    // is handed to the command layer so its own `tolerance.text` refusal answers.
    assert_eq!(
        parse_tolerance_argument("0 0  flatness  0.1 "),
        Some(ToleranceCommand {
            origin: point(0.0, 0.0),
            text: "flatness  0.1 ".into(),
        })
    );
    assert_eq!(
        parse_tolerance_argument("0 0"),
        Some(ToleranceCommand {
            origin: point(0.0, 0.0),
            text: String::new(),
        })
    );
    for refused in ["", "0", "x 0 A", "0 y A"] {
        assert_eq!(parse_tolerance_argument(refused), None, "{refused}");
    }
}
#[test]
pub(crate) fn every_typed_selector_is_an_argument_selector_and_the_bare_forms_are_not() {
    for selector in [
        MLEDIT_SELECTOR,
        DASH_MLEDIT_SELECTOR,
        MLEADER_SELECTOR,
        MLEADERALIGN_SELECTOR,
        MLEADEREDIT_SELECTOR,
        TOLERANCE_SELECTOR,
    ] {
        assert!(
            ARGUMENT_SELECTORS.contains(&selector),
            "{selector} must be admitted with an argument"
        );
    }
    // MLEADERCOLLECT takes no argument: it must stay out of the argument table so
    // its bare selector keeps the ordinary command path.
    assert!(!ARGUMENT_SELECTORS.contains(&"MLEADERCOLLECT"));
}
