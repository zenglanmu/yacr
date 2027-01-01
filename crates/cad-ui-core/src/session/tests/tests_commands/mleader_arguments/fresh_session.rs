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
            columns: None,
        })
    );
    assert_eq!(
        parse_mleaderalign_argument("right 2.5"),
        Some(MLeaderAlignCommand {
            mode: MLeaderAlignMode::Right,
            spacing: Some(2.5),
            columns: None,
        })
    );
    assert_eq!(
        parse_mleaderalign_argument("C"),
        Some(MLeaderAlignCommand {
            mode: MLeaderAlignMode::Center,
            spacing: None,
            columns: None,
        })
    );
    for refused in [
        "", "MIDDLE", "LEFT 0", "LEFT -1", "LEFT 2 3", "LEFT NaN", "LEFT 1e2",
    ] {
        assert_eq!(parse_mleaderalign_argument(refused), None, "{refused}");
    }
}
#[test]
pub(crate) fn mleaderalign_argument_distributes_or_builds_a_column_grid() {
    // `DISTRIBUTE [positive spacing]`: the optional pitch is a positive plain
    // decimal, like the LEFT/RIGHT/CENTER spacing.
    assert_eq!(
        parse_mleaderalign_argument("DISTRIBUTE"),
        Some(MLeaderAlignCommand {
            mode: MLeaderAlignMode::Distribute,
            spacing: None,
            columns: None,
        })
    );
    assert_eq!(
        parse_mleaderalign_argument("d 2.5"),
        Some(MLeaderAlignCommand {
            mode: MLeaderAlignMode::Distribute,
            spacing: Some(2.5),
            columns: None,
        })
    );
    // `COLUMN <count> <positive spacing>`: the count is a positive whole number
    // and the pitch is mandatory.
    assert_eq!(
        parse_mleaderalign_argument("COLUMN 2 10"),
        Some(MLeaderAlignCommand {
            mode: MLeaderAlignMode::Column,
            spacing: Some(10.0),
            columns: Some(2),
        })
    );
    assert_eq!(
        parse_mleaderalign_argument("col 3 0.5"),
        Some(MLeaderAlignCommand {
            mode: MLeaderAlignMode::Column,
            spacing: Some(0.5),
            columns: Some(3),
        })
    );
    // The four modes are alternatives of one invocation, not combinable flags;
    // a repeated option, a missing/extra token, a zero/signed pitch, a zero or
    // signed/fractional count and an exponent are all outside the grammar.
    for refused in [
        "DISTRIBUTE 0",
        "DISTRIBUTE -1",
        "DISTRIBUTE +2",
        "DISTRIBUTE 1e2",
        "DISTRIBUTE LEFT",
        "DISTRIBUTE 2 3",
        "DISTRIBUTE DISTRIBUTE",
        "COLUMN",
        "COLUMN 2",
        "COLUMN 0 10",
        "COLUMN -2 10",
        "COLUMN +2 10",
        "COLUMN 2.5 10",
        "COLUMN two 10",
        "COLUMN 2 0",
        "COLUMN 2 -10",
        "COLUMN 2 +10",
        "COLUMN 2 1e2",
        "COLUMN 2 10 20",
        "COLUMN 2 10 LEFT",
        "COLUMN 2 10 COLUMN 2 10",
        "LEFT DISTRIBUTE",
        "LEFT COLUMN 2 10",
        "D 2 COLUMN 2 10",
        // A usize overflow is not a count this grammar can express.
        "COLUMN 184467440737095516160 10",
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
pub(crate) fn mleaderedit_argument_adds_and_removes_single_vertices() {
    // ADDVERTEX <line> <index> <x> <y>: the line index, the 0-based insertion
    // index the new vertex takes, and a signed flat-work-plane coordinate pair.
    assert_eq!(
        parse_mleaderedit_argument("ADDVERTEX 0 1 5 -2"),
        Some(MLeaderEditCommand {
            action: MLeaderEditAction::AddVertex {
                line_index: 0,
                vertex_index: 1,
                vertex: point(5.0, -2.0),
            },
        })
    );
    assert_eq!(
        parse_mleaderedit_argument("addvertex 2 3 +1.5 2.25"),
        Some(MLeaderEditCommand {
            action: MLeaderEditAction::AddVertex {
                line_index: 2,
                vertex_index: 3,
                vertex: point(1.5, 2.25),
            },
        })
    );
    // REMOVEVERTEX <line> <index>: the line and the vertex to remove.
    assert_eq!(
        parse_mleaderedit_argument("REMOVEVERTEX 0 1"),
        Some(MLeaderEditCommand {
            action: MLeaderEditAction::RemoveVertex {
                line_index: 0,
                vertex_index: 1,
            },
        })
    );
    assert_eq!(
        parse_mleaderedit_argument("removevertex 12 34"),
        Some(MLeaderEditCommand {
            action: MLeaderEditAction::RemoveVertex {
                line_index: 12,
                vertex_index: 34,
            },
        })
    );
    // The whole-line ADD/REMOVE meaning is unchanged by the vertex options.
    assert_eq!(
        parse_mleaderedit_argument("ADD 1 2"),
        Some(MLeaderEditCommand {
            action: MLeaderEditAction::Add {
                arrow: point(1.0, 2.0)
            },
        })
    );
    assert_eq!(
        parse_mleaderedit_argument("REMOVE 0"),
        Some(MLeaderEditCommand {
            action: MLeaderEditAction::Remove { line_index: 0 },
        })
    );
    for refused in [
        "ADDVERTEX",
        "ADDVERTEX 0 1 5",
        "ADDVERTEX 0 1 a b",
        "ADDVERTEX -1 0 1 2",
        "ADDVERTEX 0 1.5 1 2",
        "ADDVERTEX 0 1 1 2 3",
        "ADDVERTEX 0 1 1e2 2",
        "REMOVEVERTEX",
        "REMOVEVERTEX 0",
        "REMOVEVERTEX 0 1 2",
        "REMOVEVERTEX -1 2",
        "REMOVEVERTEX 0 1.5",
        "ADDPOINT 0 1 2",
        "REMOVEPOINT 0 1",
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
            bends: None,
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
            bends: None,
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
            bends: None,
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
            bends: None,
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
pub(crate) fn mleader_argument_path_takes_a_bounded_multi_vertex_point_list() {
    // The multi-vertex form: options first, `PATH <count>`, `count` points
    // (first = arrow, last = landing, the points between them = typed bends) and
    // the remainder as the annotation text.
    let parsed = parse_mleader_argument("PATHTYPE SPLINE PATH 4 0 0 3 4 6 4 10 2 Curve text")
        .expect("the PATH form is admitted");
    assert_eq!(parsed.arrow, point(0.0, 0.0));
    assert_eq!(parsed.landing, point(10.0, 2.0));
    assert_eq!(parsed.bends, Some(vec![point(3.0, 4.0), point(6.0, 4.0)]));
    assert_eq!(parsed.text, "Curve text");
    assert_eq!(parsed.path_type, Some(MLeaderPathType::Spline));

    // `PATH 2` is the two-point rule (no bends) and the text may be empty.
    let two = parse_mleader_argument("PATH 2 0 0 10 2").expect("PATH 2 is admitted");
    assert_eq!(two.arrow, point(0.0, 0.0));
    assert_eq!(two.landing, point(10.0, 2.0));
    assert_eq!(two.bends, Some(Vec::new()));
    assert_eq!(two.text, "");

    // The legacy four-coordinate form reads exactly four numbers: numeric text
    // stays text and no bend is invented, so `PATH` does not make the old line
    // ambiguous.
    let legacy = parse_mleader_argument("0 0 10 2 20 0 note").expect("legacy numeric text");
    assert_eq!(legacy.arrow, point(0.0, 0.0));
    assert_eq!(legacy.landing, point(10.0, 2.0));
    assert_eq!(legacy.bends, None);
    assert_eq!(legacy.text, "20 0 note");

    // With `PATH` the count ends the coordinate run, so a numeric text tail is
    // still only text.
    let numeric_text =
        parse_mleader_argument("PATH 3 0 0 5 5 10 2 20 0 note").expect("numeric text tail");
    assert_eq!(numeric_text.arrow, point(0.0, 0.0));
    assert_eq!(numeric_text.landing, point(10.0, 2.0));
    assert_eq!(numeric_text.bends, Some(vec![point(5.0, 5.0)]));
    assert_eq!(numeric_text.text, "20 0 note");

    // The budget accepts 64 points and refuses 65 (and anything below 2) by
    // name, before any coordinate is read.
    let points: String = (0..64).map(|index| format!(" {index} {index}")).collect();
    let largest = parse_mleader_argument(&format!("PATH 64{points}")).expect("64 points");
    assert_eq!(largest.bends.expect("bends").len(), 62);
    assert_eq!(
        parse_mleader_argument("PATH 65 0 0 10 2"),
        Err(MLeaderParseError::PointBudget(65))
    );
    assert_eq!(
        parse_mleader_argument("PATH 1 0 0"),
        Err(MLeaderParseError::PointBudget(1))
    );
    assert_eq!(
        parse_mleader_argument("PATH 0 0 0"),
        Err(MLeaderParseError::PointBudget(0))
    );
    for refused in [
        "PATH",
        "PATH x 0 0 10 2",
        "PATH 2 0 0 10",
        "PATH 2 0 0 10 x",
        "PATH 3 0 0 1 1",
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
