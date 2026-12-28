//! Typed `SECTIONVIEW ... PATTERN ANSI31|ANSI32|ANSI37` argument grammar:
//! omitted = `None` (the historical ANSI31 single family), the keyword and
//! value are case-insensitive and PATTERN composes in any order with
//! ANGLE/SCALE/VIEWSCALE (each keyword at most once). An unknown pattern value
//! is the stable `drawing.section_pattern` refusal; a missing value, a repeat
//! or any unknown keyword reuses the historical `drawing.section_argument`
//! refusal and its message.

use std::cell::RefCell;
use std::rc::Rc;

use super::super::super::*;
use super::super::test_support::*;
use cad_app::{CommandId, SectionPattern, SectionViewInput};

use crate::session::drawing_arguments::parse_sectionview_argument;

fn blank_session() -> CadSession {
    session(Rc::new(FakeFiles {
        events: RefCell::new(Vec::new()),
    }))
}

fn input(
    angle: Option<f64>,
    scale: Option<f64>,
    view_scale: Option<f64>,
    pattern: Option<SectionPattern>,
) -> SectionViewInput {
    SectionViewInput {
        start: [0.0, 30.0],
        end: [100.0, 30.0],
        hatch_angle_deg: angle,
        hatch_scale: scale,
        view_scale,
        pattern,
    }
}

#[test]
fn sectionview_pattern_defaults_to_none_and_parses_all_three_patterns() {
    // Omitted PATTERN is None (the host's ANSI31 default).
    assert_eq!(
        parse_sectionview_argument("0 30 100 30", "SECTIONVIEW 0 30 100 30"),
        Ok(input(None, None, None, None))
    );
    // Keyword and value are case-insensitive; canonical values are the three
    // ANSI pattern names.
    for (text, pattern) in [
        ("PATTERN ANSI31", SectionPattern::Ansi31),
        ("pattern ansi31", SectionPattern::Ansi31),
        ("Pattern AnSi31", SectionPattern::Ansi31),
        ("PATTERN ANSI32", SectionPattern::Ansi32),
        ("pattern ansi32", SectionPattern::Ansi32),
        ("PATTERN ANSI37", SectionPattern::Ansi37),
        ("pattern ansi37", SectionPattern::Ansi37),
    ] {
        let argument = format!("0 30 100 30 {text}");
        assert_eq!(
            parse_sectionview_argument(&argument, &format!("SECTIONVIEW {argument}")),
            Ok(input(None, None, None, Some(pattern))),
            "{text}"
        );
    }
}

#[test]
fn sectionview_pattern_parses_in_any_order_with_angle_scale_and_viewscale() {
    let all = Ok(input(
        Some(30.0),
        Some(2.0),
        Some(0.5),
        Some(SectionPattern::Ansi37),
    ));
    for argument in [
        "0 30 100 30 PATTERN ANSI37 ANGLE 30 SCALE 2 VIEWSCALE 0.5",
        "0 30 100 30 ANGLE 30 PATTERN ANSI37 SCALE 2 VIEWSCALE 0.5",
        "0 30 100 30 ANGLE 30 SCALE 2 PATTERN ANSI37 VIEWSCALE 0.5",
        "0 30 100 30 VIEWSCALE 0.5 SCALE 2 ANGLE 30 PATTERN ANSI37",
        "0 30 100 30 viewscale 0.5 pattern ansi37 scale 2 angle 30",
    ] {
        assert_eq!(
            parse_sectionview_argument(argument, &format!("SECTIONVIEW {argument}")),
            all,
            "{argument}"
        );
    }
    // PATTERN composes with every subset of the numeric options.
    for (argument, pattern) in [
        (
            "0 30 100 30 PATTERN ANSI32 ANGLE 45",
            SectionPattern::Ansi32,
        ),
        ("0 30 100 30 SCALE 2 PATTERN ANSI32", SectionPattern::Ansi32),
        (
            "0 30 100 30 VIEWSCALE 1.5 pattern ansi31",
            SectionPattern::Ansi31,
        ),
    ] {
        let parsed = parse_sectionview_argument(argument, &format!("SECTIONVIEW {argument}"))
            .expect("parsed");
        assert_eq!(parsed.pattern, Some(pattern), "{argument}");
    }
}

#[test]
fn sectionview_refuses_unknown_pattern_values_with_the_section_pattern_code() {
    for (argument, text) in [
        (
            "0 30 100 30 PATTERN ANSI30",
            "SECTIONVIEW 0 30 100 30 PATTERN ANSI30",
        ),
        (
            "0 30 100 30 pattern ANSI33",
            "SECTIONVIEW 0 30 100 30 pattern ANSI33",
        ),
        (
            "0 30 100 30 PATTERN foo",
            "SECTIONVIEW 0 30 100 30 PATTERN foo",
        ),
        (
            "0 30 100 30 PATTERN 31",
            "SECTIONVIEW 0 30 100 30 PATTERN 31",
        ),
        (
            "0 30 100 30 ANGLE 30 PATTERN ANSI99",
            "SECTIONVIEW 0 30 100 30 ANGLE 30 PATTERN ANSI99",
        ),
    ] {
        let error = parse_sectionview_argument(argument, text).expect_err("unknown pattern");
        assert!(
            error.starts_with("drawing.section_pattern:"),
            "unexpected code: {error}"
        );
        assert!(error.contains("ANSI31"), "{error}");
        assert!(error.contains("ANSI32"), "{error}");
        assert!(error.contains("ANSI37"), "{error}");
        assert!(error.contains("got "), "{error}");
    }
}

#[test]
fn sectionview_missing_repeated_and_unknown_pattern_tokens_keep_the_old_refusal() {
    for (argument, text) in [
        ("0 30 100 30 PATTERN", "SECTIONVIEW 0 30 100 30 PATTERN"),
        (
            "0 30 100 30 PATTERN ANSI31 PATTERN ANSI32",
            "SECTIONVIEW 0 30 100 30 PATTERN ANSI31 PATTERN ANSI32",
        ),
        (
            "0 30 100 30 PATTERN ansi37 PATTERN",
            "SECTIONVIEW 0 30 100 30 PATTERN ansi37 PATTERN",
        ),
        (
            "0 30 100 30 PATTERN ANSI31 ANSI32",
            "SECTIONVIEW 0 30 100 30 PATTERN ANSI31 ANSI32",
        ),
        (
            "0 30 100 30 PATTERN ANSI31 BOGUS 1",
            "SECTIONVIEW 0 30 100 30 PATTERN ANSI31 BOGUS 1",
        ),
        (
            "0 30 100 30 ANGLE 30 PATTERN",
            "SECTIONVIEW 0 30 100 30 ANGLE 30 PATTERN",
        ),
    ] {
        let error = parse_sectionview_argument(argument, text).expect_err("refused");
        assert!(
            error.starts_with("drawing.section_argument:"),
            "unexpected code: {error}"
        );
        assert!(
            error.contains(
                "SECTIONVIEW takes four finite model coordinates (x1 y1 x2 y2), \
                 optionally followed by ANGLE <degrees>, SCALE <factor> \
                 and/or VIEWSCALE <factor>"
            ),
            "{error}"
        );
        assert!(error.contains(&format!("got {text}")), "{error}");
    }
}

#[test]
fn sectionview_pattern_form_dispatches_and_an_unknown_pattern_is_refused_before_dispatch() {
    let session = blank_session();
    // A blank session has no paper sheet: the PATTERN form parses and stops at
    // the drawing command's sheet gate instead of a parser refusal.
    let error = session
        .sectionview_argument(
            "0 30 100 30 PATTERN ANSI37",
            "SECTIONVIEW 0 30 100 30 PATTERN ANSI37",
        )
        .expect_err("the blank session has no sheet");
    assert!(
        error.contains("drawing.no_sheet") || error.contains("drawing.no_view"),
        "the PATTERN form parsed and reached the sheet gate: {error}"
    );
    // An unknown value is refused by the parser itself: it never reaches the
    // command dispatch (zero writes).
    let error = session
        .sectionview_argument(
            "0 30 100 30 PATTERN BOGUS",
            "SECTIONVIEW 0 30 100 30 PATTERN BOGUS",
        )
        .expect_err("an unknown pattern is refused before dispatch");
    assert!(error.contains("drawing.section_pattern"), "{error}");
    assert!(
        !error.contains("drawing.no_sheet") && !error.contains("drawing.no_view"),
        "the unknown pattern did not reach the command: {error}"
    );
    assert_eq!(
        normalize_command("SECTIONVIEW"),
        Some(CommandId::SectionView)
    );
}
