//! The typed P3 option lines (`OVERKILL`, `REVCLOUD`, `WIPEOUT`, `TEXTMASK`,
//! `TXT2MTXT`) at the router boundary.
//!
//! Each form is an **argument of its canonical selector**, never a new name, and
//! a bare selector keeps the previous payload path. Malformed arguments are
//! refused by their stable grammar reason and record nothing. The dispatch tests
//! drive the real host application through `CadSession::command` so the built
//! payload is what the option-aware entry point actually consumes.

use super::super::super::commands::{
    invalid_overkill_argument_reason, invalid_revcloud_argument_reason,
    invalid_textmask_argument_reason, invalid_txt2mtext_argument_reason,
    invalid_wipeout_argument_reason, parse_overkill_argument, parse_revcloud_argument,
    parse_textmask_argument, parse_txt2mtext_argument, parse_wipeout_argument, RevCloudArgument,
    RevCloudConstruction, TextMaskArgument, Txt2MTextArgument, WipeoutArgument, OVERKILL_SELECTOR,
    REVCLOUD_SELECTOR, TEXTMASK_SELECTOR, TXT2MTXT_SELECTOR, WIPEOUT_SELECTOR,
};
use super::super::super::*;
use super::super::test_support::*;

use cad_app::{OverkillSettings, RevCloudStyle, TextMaskKind, TextOrder, WipeoutFrames};
use cad_domain::Point3;

fn point(x: f64, y: f64) -> Point3 {
    Point3 { x, y, z: 0.0 }
}

fn fresh_session() -> CadSession {
    session(Rc::new(FakeFiles {
        events: RefCell::new(Vec::new()),
    }))
}

fn recorded(session: &CadSession) -> Vec<String> {
    session
        .snapshot(None, None, 0)
        .command_log
        .iter()
        .filter_map(|entry| entry.command.clone())
        .collect()
}

#[test]
fn overkill_grammar_builds_the_dialog_settings() {
    assert_eq!(
        parse_overkill_argument("TOLERANCE 2.5"),
        Some(OverkillSettings {
            tolerance: 2.5,
            ..OverkillSettings::default()
        })
    );
    assert_eq!(
        parse_overkill_argument("TOLERANCE 0"),
        Some(OverkillSettings::default()),
        "zero tolerance is exact comparison"
    );
    let ignored =
        parse_overkill_argument("IGNORE COLOR LAYER LINETYPE LTSCALE LINEWEIGHT TRANSPARENCY")
            .expect("every modelled ignore property");
    assert!(ignored.ignore_color);
    assert!(ignored.ignore_layer);
    assert!(ignored.ignore_linetype);
    assert!(ignored.ignore_linetype_scale);
    assert!(ignored.ignore_lineweight);
    assert!(ignored.ignore_transparency);

    // Repeated IGNORE words accumulate for the invocation.
    let repeated = parse_overkill_argument("IGNORE COLOR IGNORE LAYER").expect("repeated IGNORE");
    assert!(repeated.ignore_color && repeated.ignore_layer);

    let disabled = parse_overkill_argument("NOOPTIMIZE NOBREAK NOCOLLINEAR NOENDTOEND")
        .expect("disabled option set");
    assert!(!disabled.optimize_segments);
    assert!(disabled.do_not_break_polylines);
    assert!(!disabled.combine_partial_overlap);
    assert!(!disabled.combine_end_to_end);

    let enabled =
        parse_overkill_argument("OPTIMIZE BREAK COLLINEAR ENDTOEND").expect("enabled option set");
    assert!(enabled.optimize_segments);
    assert!(!enabled.do_not_break_polylines);
    assert!(enabled.combine_partial_overlap);
    assert!(enabled.combine_end_to_end);

    for refused in [
        "TOLERANCE -1",
        "TOLERANCE NaN",
        "TOLERANCE",
        "IGNORE",
        "IGNORE THICKNESS",
        "IGNORE PLOTSTYLE",
        "IGNORE MATERIAL",
        "IGNORE COLOR BOGUS",
        "BOGUS",
    ] {
        assert_eq!(parse_overkill_argument(refused), None, "{refused:?}");
    }
    let reason = invalid_overkill_argument_reason("OVERKILL BOGUS");
    assert!(reason.contains("OVERKILL needs TOLERANCE"), "{reason}");
    assert!(reason.contains("THICKNESS"), "{reason}");
}

#[test]
fn revcloud_grammar_builds_each_mode_and_rejects_bad_chords() {
    assert_eq!(
        parse_revcloud_argument("ARC 2.5"),
        Some(RevCloudArgument::Object {
            arc_length: Some(2.5)
        })
    );
    assert_eq!(
        parse_revcloud_argument("OBJECT"),
        Some(RevCloudArgument::Object { arc_length: None })
    );
    for word in ["RECT", "RECTANGULAR"] {
        assert_eq!(
            parse_revcloud_argument(word),
            Some(RevCloudArgument::Rectangular),
            "{word}"
        );
    }
    for word in ["POLY", "POLYGONAL"] {
        assert_eq!(
            parse_revcloud_argument(word),
            Some(RevCloudArgument::Polygonal),
            "{word}"
        );
    }
    assert_eq!(
        parse_revcloud_argument("FREEHAND"),
        Some(RevCloudArgument::Freehand)
    );
    assert_eq!(
        parse_revcloud_argument("STYLE NORMAL"),
        Some(RevCloudArgument::Style(RevCloudStyle::Normal))
    );
    assert_eq!(
        parse_revcloud_argument("STYLE CALLIGRAPHY"),
        Some(RevCloudArgument::Style(RevCloudStyle::Calligraphy)),
        "the grammar admits it; the command layer refuses it by name"
    );
    assert_eq!(
        parse_revcloud_argument("MODIFY"),
        Some(RevCloudArgument::Modify)
    );

    for refused in ["ARC 0", "ARC -1", "ARC", "STYLE WEIRD", "STYLE", "BOGUS"] {
        assert_eq!(parse_revcloud_argument(refused), None, "{refused:?}");
    }
    let reason = invalid_revcloud_argument_reason("REVCLOUD BOGUS");
    assert!(reason.contains("REVCLOUD needs ARC"), "{reason}");
}

#[test]
fn revcloud_coordinate_grammar_builds_rectangular_polygonal_and_freehand_runs() {
    assert_eq!(
        parse_revcloud_argument("RECT 0,0 10,10"),
        Some(RevCloudArgument::Construct {
            mode: RevCloudConstruction::Rectangular,
            points: vec![point(0.0, 0.0), point(10.0, 10.0)],
            closed: false,
            arc_length: None,
        })
    );
    assert_eq!(
        parse_revcloud_argument("RECTANGULAR 0,0 10,10 ARC 2.5"),
        Some(RevCloudArgument::Construct {
            mode: RevCloudConstruction::Rectangular,
            points: vec![point(0.0, 0.0), point(10.0, 10.0)],
            closed: false,
            arc_length: Some(2.5),
        })
    );
    assert_eq!(
        parse_revcloud_argument("POLY 0,0 10,0 10,10 CLOSE"),
        Some(RevCloudArgument::Construct {
            mode: RevCloudConstruction::Polygonal,
            points: vec![point(0.0, 0.0), point(10.0, 0.0), point(10.0, 10.0)],
            closed: true,
            arc_length: None,
        })
    );
    assert_eq!(
        parse_revcloud_argument("POLYGONAL 0,0 10,0 10,10 CLOSE ARC 1"),
        Some(RevCloudArgument::Construct {
            mode: RevCloudConstruction::Polygonal,
            points: vec![point(0.0, 0.0), point(10.0, 0.0), point(10.0, 10.0)],
            closed: true,
            arc_length: Some(1.0),
        })
    );
    assert_eq!(
        parse_revcloud_argument("FREEHAND 0,0 10,0 10,10"),
        Some(RevCloudArgument::Construct {
            mode: RevCloudConstruction::Freehand,
            points: vec![point(0.0, 0.0), point(10.0, 0.0), point(10.0, 10.0)],
            closed: false,
            arc_length: None,
        })
    );
    assert_eq!(
        parse_revcloud_argument("FREEHAND 0,0 10,0 10,10 CLOSE ARC 1.5").and_then(|parsed| {
            match parsed {
                RevCloudArgument::Construct {
                    arc_length, closed, ..
                } => Some((closed, arc_length)),
                _ => None,
            }
        }),
        Some((true, Some(1.5)))
    );

    for refused in [
        "RECT 0,0",
        "RECT 0,0 10,10 20,20",
        "RECT 0,0 10,10 CLOSE",
        "RECT 0,0 10,10 ARC 0",
        "RECT 0,0 10,10 ARC",
        "RECT 0,0 10,10 ARC 1 ARC 2",
        "POLY 0,0",
        "POLY 0,0 CLOSE",
        "POLY 0,0 10,10 ARC",
        "POLY 0,0 10,10 ARC 1 CLOSE",
        "POLY 0,0 10,10 CLOSE CLOSE",
        "POLY 0,0 10,10 BOGUS",
        "FREEHAND 0,0 10,10 BOGUS",
    ] {
        assert_eq!(parse_revcloud_argument(refused), None, "{refused:?}");
    }
}

#[test]
fn revcloud_coordinate_rect_builds_without_a_selection() {
    let session = fresh_session();
    let text = "REVCLOUD RECT 0,0 10,10";
    assert_eq!(
        typed_command_argument(text),
        Some((REVCLOUD_SELECTOR, "RECT 0,0 10,10")),
        "the coordinate form is an argument of the REVCLOUD selector"
    );
    let before = session
        .snapshot(None, None, 0)
        .entity_count
        .expect("the demo document has an entity count");
    session
        .command(text)
        .expect("a coordinate RECT needs no selection");
    let after = session
        .snapshot(None, None, 0)
        .entity_count
        .expect("the demo document has an entity count");
    assert_eq!(after, before + 1, "the rectangular cloud was created");
    assert_eq!(recorded(&session), vec!["REVCLOUD".to_string()]);

    // The same cloud without coordinates keeps the selection-based path: an
    // empty selection is a stable refusal, never a fabricated rectangle.
    let error = session.command("REVCLOUD RECT").unwrap_err();
    assert!(error.contains("revcloud.selection"), "{error}");
}

#[test]
fn wipeout_grammar_builds_frames_and_polyline_options() {
    assert_eq!(
        parse_wipeout_argument("FRAMES ON"),
        Some(WipeoutArgument::Frames(WipeoutFrames::On))
    );
    assert_eq!(
        parse_wipeout_argument("FRAMES OFF"),
        Some(WipeoutArgument::Frames(WipeoutFrames::Off))
    );
    assert_eq!(
        parse_wipeout_argument("FRAMES DISPLAY"),
        Some(WipeoutArgument::Frames(WipeoutFrames::DisplayNotPlot)),
        "DISPLAY is display-but-not-plot"
    );
    // The singular spelling is the same argument.
    for mode in ["ON", "OFF", "DISPLAY"] {
        assert_eq!(
            parse_wipeout_argument(&format!("FRAME {mode}")),
            parse_wipeout_argument(&format!("FRAMES {mode}")),
            "FRAME {mode} parses like FRAMES {mode}"
        );
    }
    assert_eq!(
        parse_wipeout_argument("POLYLINE"),
        Some(WipeoutArgument::Polyline { erase: false })
    );
    assert_eq!(
        parse_wipeout_argument("POLYLINE ERASE YES"),
        Some(WipeoutArgument::Polyline { erase: true })
    );
    assert_eq!(
        parse_wipeout_argument("POLYLINE ERASE NO"),
        Some(WipeoutArgument::Polyline { erase: false })
    );

    for refused in [
        "FRAMES MAYBE",
        "FRAMES",
        "FRAME MAYBE",
        "FRAME",
        "POLYLINE ERASE MAYBE",
        "POLYLINE ERASE",
        "BOGUS",
    ] {
        assert_eq!(parse_wipeout_argument(refused), None, "{refused:?}");
    }
    let reason = invalid_wipeout_argument_reason("WIPEOUT BOGUS");
    assert!(reason.contains("WIPEOUT needs FRAMES"), "{reason}");
}

#[test]
fn textmask_grammar_builds_offset_and_mask_types() {
    assert_eq!(
        parse_textmask_argument("OFFSET 0"),
        Some(TextMaskArgument::Offset(0.0))
    );
    assert_eq!(
        parse_textmask_argument("OFFSET 0.35"),
        Some(TextMaskArgument::Offset(0.35))
    );
    assert_eq!(
        parse_textmask_argument("MASK WIPEOUT"),
        Some(TextMaskArgument::Mask(TextMaskKind::Wipeout))
    );
    assert_eq!(
        parse_textmask_argument("MASK 3DFACE"),
        Some(TextMaskArgument::Mask(TextMaskKind::Face3d))
    );
    assert_eq!(
        parse_textmask_argument("MASK SOLID"),
        Some(TextMaskArgument::Mask(TextMaskKind::Solid))
    );

    for refused in ["OFFSET -1", "OFFSET", "MASK BOGUS", "BOGUS"] {
        assert_eq!(parse_textmask_argument(refused), None, "{refused:?}");
    }
    let reason = invalid_textmask_argument_reason("TEXTMASK BOGUS");
    assert!(reason.contains("TEXTMASK needs OFFSET"), "{reason}");
}

#[test]
fn txt2mtext_grammar_builds_each_settings_toggle() {
    assert_eq!(
        parse_txt2mtext_argument("COMBINE"),
        Some(Txt2MTextArgument::Combine(true))
    );
    assert_eq!(
        parse_txt2mtext_argument("SEPARATE"),
        Some(Txt2MTextArgument::Combine(false))
    );
    assert_eq!(
        parse_txt2mtext_argument("ORDER TOPDOWN"),
        Some(Txt2MTextArgument::Order(TextOrder::TopDown))
    );
    assert_eq!(
        parse_txt2mtext_argument("ORDER SELECT"),
        Some(Txt2MTextArgument::Order(TextOrder::Selection))
    );
    assert_eq!(
        parse_txt2mtext_argument("WRAP"),
        Some(Txt2MTextArgument::WordWrap)
    );
    assert_eq!(
        parse_txt2mtext_argument("UNIFORM 2.5"),
        Some(Txt2MTextArgument::Uniform(2.5))
    );
    assert_eq!(
        parse_txt2mtext_argument("UNIFORM 0"),
        Some(Txt2MTextArgument::Uniform(0.0)),
        "the grammar takes any finite decimal; the command refuses an out-of-range factor by name"
    );

    for refused in [
        "ORDER BOGUS",
        "ORDER",
        "COMBINE NOW",
        "UNIFORM",
        "UNIFORM inf",
        "UNIFORM nan",
        "UNIFORM 1 2",
        "BOGUS",
    ] {
        assert_eq!(parse_txt2mtext_argument(refused), None, "{refused:?}");
    }
    let reason = invalid_txt2mtext_argument_reason("TXT2MTXT BOGUS");
    assert!(reason.contains("TXT2MTXT needs COMBINE"), "{reason}");
}

#[test]
fn the_five_selectors_are_admitted_and_bare_names_stay_name_only() {
    for (line, selector, argument) in [
        ("OVERKILL TOLERANCE 1", OVERKILL_SELECTOR, "TOLERANCE 1"),
        ("REVCLOUD ARC 1", REVCLOUD_SELECTOR, "ARC 1"),
        ("WIPEOUT FRAMES ON", WIPEOUT_SELECTOR, "FRAMES ON"),
        ("TEXTMASK OFFSET 0.5", TEXTMASK_SELECTOR, "OFFSET 0.5"),
        ("TXT2MTXT COMBINE", TXT2MTXT_SELECTOR, "COMBINE"),
    ] {
        assert_eq!(
            typed_command_argument(line),
            Some((selector, argument)),
            "{line}"
        );
        assert!(ARGUMENT_SELECTORS.contains(&selector), "{selector}");
    }
    for bare in ["OVERKILL", "REVCLOUD", "WIPEOUT", "TEXTMASK", "TXT2MTXT"] {
        assert_eq!(typed_command_argument(bare), None, "{bare}");
    }
}

#[test]
fn wipeout_frames_reach_the_session_state_through_the_typed_line() {
    let session = fresh_session();
    let frames = || {
        session
            .core
            .controller
            .borrow()
            .session
            .drafting_extras
            .wipeout_frames()
    };
    session.command("WIPEOUT FRAMES OFF").expect("OFF");
    assert_eq!(frames(), WipeoutFrames::Off);
    session.command("WIPEOUT FRAMES DISPLAY").expect("DISPLAY");
    assert_eq!(frames(), WipeoutFrames::DisplayNotPlot);
    session.command("WIPEOUT FRAMES ON").expect("ON");
    assert_eq!(frames(), WipeoutFrames::On);
    assert!(
        recorded(&session)
            .iter()
            .filter(|name| name.as_str() == "WIPEOUT")
            .count()
            >= 3,
        "each typed line echoes the canonical selector"
    );
}

#[test]
fn option_payloads_reach_the_command_layer() {
    let session = fresh_session();
    // The command layer checks these settings before it reads the selection, so
    // the refusal is proof the built payload arrived with the typed value.
    let error = session.command("TXT2MTXT UNIFORM 0").unwrap_err();
    assert!(
        error.contains("txt2mtxt.uniform_line_spacing_factor"),
        "{error}"
    );
    let error = session.command("TEXTMASK MASK 3DFACE").unwrap_err();
    assert!(error.contains("textmask.mask_type"), "{error}");
    let error = session.command("REVCLOUD STYLE CALLIGRAPHY").unwrap_err();
    assert!(error.contains("revcloud.style_unsupported"), "{error}");

    // These reach their option-aware entry point and refuse the empty selection
    // by name instead of falling through to the unsupported-command path.
    let error = session.command("TEXTMASK MASK SOLID").unwrap_err();
    assert!(error.contains("textmask.needs_selection"), "{error}");
    let error = session.command("OVERKILL TOLERANCE 1").unwrap_err();
    assert!(error.contains("overkill.selection"), "{error}");
    let error = session.command("REVCLOUD ARC 1").unwrap_err();
    assert!(error.contains("revcloud.selection"), "{error}");
    let error = session.command("TEXTMASK OFFSET 0.5").unwrap_err();
    assert!(error.contains("textmask.needs_selection"), "{error}");
    let error = session.command("TXT2MTXT SEPARATE").unwrap_err();
    assert!(error.contains("txt2mtxt.needs_selection"), "{error}");
    let error = session.command("WIPEOUT POLYLINE").unwrap_err();
    assert!(error.contains("wipeout.polyline_selection"), "{error}");
    let error = session.command("REVCLOUD RECT").unwrap_err();
    assert!(error.contains("revcloud.selection"), "{error}");
}

#[test]
fn dash_overkill_shares_the_option_grammar_and_the_command_layer() {
    // `-OVERKILL` is a pure alias row, so the typed line must build the *same*
    // settings, go through the *same* option-aware entry point and echo the
    // canonical selector. A dropped/repointed alias row would fall through to
    // "unsupported CAD command" and every assertion here would fail.
    let session = fresh_session();
    let alias = session.command("-OVERKILL TOLERANCE 1").unwrap_err();
    assert!(
        alias.contains("overkill.selection"),
        "the alias reached the command layer, not the unsupported-command path: {alias}"
    );
    // The canonical spelling produces the identical outcome for the same options,
    // which only holds while both spellings share the parser and the handler.
    let canonical = session.command("OVERKILL TOLERANCE 1").unwrap_err();
    assert_eq!(alias, canonical, "one implementation, one outcome");
    assert_eq!(
        recorded(&session),
        vec!["OVERKILL".to_string(); 2],
        "each line echoes the canonical selector once"
    );

    // A malformed option line is refused by the OVERKILL grammar reason (proving
    // the shared parser ran) and records nothing.
    let error = session.command("-OVERKILL TOLERANCE -1").unwrap_err();
    assert!(error.contains("OVERKILL needs TOLERANCE"), "{error}");
    assert_eq!(
        recorded(&session),
        vec!["OVERKILL".to_string(); 2],
        "a malformed alias line is never recorded"
    );
}

#[test]
fn malformed_option_lines_are_refused_and_not_recorded() {
    let session = fresh_session();
    for (line, grammar) in [
        ("OVERKILL TOLERANCE -1", "OVERKILL needs TOLERANCE"),
        ("OVERKILL IGNORE THICKNESS", "THICKNESS"),
        ("REVCLOUD ARC 0", "REVCLOUD needs ARC"),
        ("WIPEOUT FRAMES MAYBE", "WIPEOUT needs FRAMES"),
        ("TEXTMASK OFFSET -1", "TEXTMASK needs OFFSET"),
        ("TXT2MTXT ORDER BOGUS", "TXT2MTXT needs COMBINE"),
    ] {
        let before = recorded(&session).len();
        let error = session.command(line).unwrap_err();
        assert!(error.contains(grammar), "{line}: {error}");
        assert_eq!(
            recorded(&session).len(),
            before,
            "{line} must not be recorded as a command"
        );
    }
}
