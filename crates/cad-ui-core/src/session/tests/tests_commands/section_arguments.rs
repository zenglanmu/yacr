//! Typed `SECTIONVIEW` argument grammar: the historical four coordinates
//! `x1 y1 x2 y2` and the optional `ANGLE <degrees>` / `SCALE <factor>` /
//! `VIEWSCALE <factor>` extensions (keywords case-insensitive and accepted in
//! any order, each at most once; the host normalizes the angle modulo 180 and
//! validates both scale factors).

use std::cell::RefCell;
use std::rc::Rc;

use super::super::super::*;
use super::super::test_support::*;
use cad_app::{CommandId, SectionViewInput};

use crate::session::drawing_arguments::parse_sectionview_argument;

fn blank_session() -> CadSession {
    session(Rc::new(FakeFiles {
        events: RefCell::new(Vec::new()),
    }))
}

#[test]
fn sectionview_coordinates_and_optional_angle_parse_to_the_payload() {
    assert_eq!(
        parse_sectionview_argument("0 30 100 30", "SECTIONVIEW 0 30 100 30"),
        Ok(SectionViewInput {
            start: [0.0, 30.0],
            end: [100.0, 30.0],
            hatch_angle_deg: None,
            hatch_scale: None,
            view_scale: None,
            pattern: None,
        })
    );
    assert_eq!(
        parse_sectionview_argument(" 0 30 100 30 ", "SECTIONVIEW 0 30 100 30"),
        Ok(SectionViewInput {
            start: [0.0, 30.0],
            end: [100.0, 30.0],
            hatch_angle_deg: None,
            hatch_scale: None,
            view_scale: None,
            pattern: None,
        })
    );
    assert_eq!(
        parse_sectionview_argument("0 30 100 30 ANGLE 30", "SECTIONVIEW 0 30 100 30 ANGLE 30"),
        Ok(SectionViewInput {
            start: [0.0, 30.0],
            end: [100.0, 30.0],
            hatch_angle_deg: Some(30.0),
            hatch_scale: None,
            view_scale: None,
            pattern: None,
        })
    );
    // The ANGLE keyword is case-insensitive; negative and fractional degrees
    // pass through to the host, which normalizes modulo 180.
    assert_eq!(
        parse_sectionview_argument("0 30 100 30 angle -30", "SECTIONVIEW 0 30 100 30 angle -30"),
        Ok(SectionViewInput {
            start: [0.0, 30.0],
            end: [100.0, 30.0],
            hatch_angle_deg: Some(-30.0),
            hatch_scale: None,
            view_scale: None,
            pattern: None,
        })
    );
    assert_eq!(
        parse_sectionview_argument(
            "0 30 100 30 AnGlE 45.5",
            "SECTIONVIEW 0 30 100 30 AnGlE 45.5"
        ),
        Ok(SectionViewInput {
            start: [0.0, 30.0],
            end: [100.0, 30.0],
            hatch_angle_deg: Some(45.5),
            hatch_scale: None,
            view_scale: None,
            pattern: None,
        })
    );
}

#[test]
fn sectionview_scale_parses_in_either_order_with_the_angle() {
    assert_eq!(
        parse_sectionview_argument("0 30 100 30 SCALE 2", "SECTIONVIEW 0 30 100 30 SCALE 2"),
        Ok(SectionViewInput {
            start: [0.0, 30.0],
            end: [100.0, 30.0],
            hatch_angle_deg: None,
            hatch_scale: Some(2.0),
            view_scale: None,
            pattern: None,
        })
    );
    // The SCALE keyword is case-insensitive and fractional factors pass
    // through to the host.
    assert_eq!(
        parse_sectionview_argument("0 30 100 30 scale 0.5", "SECTIONVIEW 0 30 100 30 scale 0.5"),
        Ok(SectionViewInput {
            start: [0.0, 30.0],
            end: [100.0, 30.0],
            hatch_angle_deg: None,
            hatch_scale: Some(0.5),
            view_scale: None,
            pattern: None,
        })
    );
    let both = Ok(SectionViewInput {
        start: [0.0, 30.0],
        end: [100.0, 30.0],
        hatch_angle_deg: Some(30.0),
        hatch_scale: Some(2.0),
        view_scale: None,
        pattern: None,
    });
    assert_eq!(
        parse_sectionview_argument(
            "0 30 100 30 ANGLE 30 SCALE 2",
            "SECTIONVIEW 0 30 100 30 ANGLE 30 SCALE 2"
        ),
        both
    );
    assert_eq!(
        parse_sectionview_argument(
            "0 30 100 30 SCALE 2 AnGlE 30",
            "SECTIONVIEW 0 30 100 30 SCALE 2 AnGlE 30"
        ),
        both
    );
    // The upper bound (1000) is accepted, as is an explicit default scale 1
    // next to the default angle 45.
    assert_eq!(
        parse_sectionview_argument(
            "0 30 100 30 SCALE 1000",
            "SECTIONVIEW 0 30 100 30 SCALE 1000"
        ),
        Ok(SectionViewInput {
            start: [0.0, 30.0],
            end: [100.0, 30.0],
            hatch_angle_deg: None,
            hatch_scale: Some(1000.0),
            view_scale: None,
            pattern: None,
        })
    );
    assert_eq!(
        parse_sectionview_argument(
            "0 30 100 30 SCALE 1.0 ANGLE 45",
            "SECTIONVIEW 0 30 100 30 SCALE 1.0 ANGLE 45"
        ),
        Ok(SectionViewInput {
            start: [0.0, 30.0],
            end: [100.0, 30.0],
            hatch_angle_deg: Some(45.0),
            hatch_scale: Some(1.0),
            view_scale: None,
            pattern: None,
        })
    );
}

#[test]
fn sectionview_viewscale_parses_in_any_order_with_angle_and_scale() {
    assert_eq!(
        parse_sectionview_argument(
            "0 30 100 30 VIEWSCALE 2",
            "SECTIONVIEW 0 30 100 30 VIEWSCALE 2"
        ),
        Ok(SectionViewInput {
            start: [0.0, 30.0],
            end: [100.0, 30.0],
            hatch_angle_deg: None,
            hatch_scale: None,
            view_scale: Some(2.0),
            pattern: None,
        })
    );
    // The VIEWSCALE keyword is case-insensitive and fractional factors pass
    // through to the host.
    assert_eq!(
        parse_sectionview_argument(
            "0 30 100 30 viewscale 0.5",
            "SECTIONVIEW 0 30 100 30 viewscale 0.5"
        ),
        Ok(SectionViewInput {
            start: [0.0, 30.0],
            end: [100.0, 30.0],
            hatch_angle_deg: None,
            hatch_scale: None,
            view_scale: Some(0.5),
            pattern: None,
        })
    );
    let all = Ok(SectionViewInput {
        start: [0.0, 30.0],
        end: [100.0, 30.0],
        hatch_angle_deg: Some(30.0),
        hatch_scale: Some(2.0),
        view_scale: Some(0.5),
        pattern: None,
    });
    for argument in [
        "0 30 100 30 ANGLE 30 SCALE 2 VIEWSCALE 0.5",
        "0 30 100 30 VIEWSCALE 0.5 SCALE 2 ANGLE 30",
        "0 30 100 30 SCALE 2 VIEWSCALE 0.5 ANGLE 30",
        "0 30 100 30 viewscale 0.5 angle 30 scale 2",
    ] {
        assert_eq!(
            parse_sectionview_argument(argument, &format!("SECTIONVIEW {argument}")),
            all,
            "{argument}"
        );
    }
    // The upper bound (1000) is accepted for VIEWSCALE.
    assert_eq!(
        parse_sectionview_argument(
            "0 30 100 30 VIEWSCALE 1000",
            "SECTIONVIEW 0 30 100 30 VIEWSCALE 1000"
        ),
        Ok(SectionViewInput {
            start: [0.0, 30.0],
            end: [100.0, 30.0],
            hatch_angle_deg: None,
            hatch_scale: None,
            view_scale: Some(1000.0),
            pattern: None,
        })
    );
}

#[test]
fn sectionview_refuses_missing_extra_and_non_numeric_arguments() {
    for (argument, text) in [
        ("", "SECTIONVIEW"),
        ("0 30 100", "SECTIONVIEW 0 30 100"),
        ("0 30 100 30 45", "SECTIONVIEW 0 30 100 30 45"),
        ("0 30 100 30 SLOPE 30", "SECTIONVIEW 0 30 100 30 SLOPE 30"),
        ("0 30 100 30 ANGLE", "SECTIONVIEW 0 30 100 30 ANGLE"),
        ("0 30 100 30 ANGLE x", "SECTIONVIEW 0 30 100 30 ANGLE x"),
        ("0 30 100 30 ANGLE NaN", "SECTIONVIEW 0 30 100 30 ANGLE NaN"),
        ("0 30 100 30 ANGLE inf", "SECTIONVIEW 0 30 100 30 ANGLE inf"),
        (
            "0 30 100 30 ANGLE -inf",
            "SECTIONVIEW 0 30 100 30 ANGLE -inf",
        ),
        (
            "0 30 100 30 ANGLE 30 40",
            "SECTIONVIEW 0 30 100 30 ANGLE 30 40",
        ),
        (
            "0 30 100 30 ANGLE 30 ANGLE 45",
            "SECTIONVIEW 0 30 100 30 ANGLE 30 ANGLE 45",
        ),
        ("0 30 100 30 SCALE", "SECTIONVIEW 0 30 100 30 SCALE"),
        ("0 30 100 30 SCALE x", "SECTIONVIEW 0 30 100 30 SCALE x"),
        ("0 30 100 30 SCALE NaN", "SECTIONVIEW 0 30 100 30 SCALE NaN"),
        ("0 30 100 30 SCALE inf", "SECTIONVIEW 0 30 100 30 SCALE inf"),
        (
            "0 30 100 30 SCALE -inf",
            "SECTIONVIEW 0 30 100 30 SCALE -inf",
        ),
        ("0 30 100 30 SCALE 0", "SECTIONVIEW 0 30 100 30 SCALE 0"),
        ("0 30 100 30 SCALE -1", "SECTIONVIEW 0 30 100 30 SCALE -1"),
        (
            "0 30 100 30 SCALE 1000.1",
            "SECTIONVIEW 0 30 100 30 SCALE 1000.1",
        ),
        ("0 30 100 30 SCALE 2 3", "SECTIONVIEW 0 30 100 30 SCALE 2 3"),
        (
            "0 30 100 30 SCALE 2 SCALE 3",
            "SECTIONVIEW 0 30 100 30 SCALE 2 SCALE 3",
        ),
        (
            "0 30 100 30 SCALE 2 ANGLE",
            "SECTIONVIEW 0 30 100 30 SCALE 2 ANGLE",
        ),
        (
            "0 30 100 30 ANGLE 30 SCALE 2 3",
            "SECTIONVIEW 0 30 100 30 ANGLE 30 SCALE 2 3",
        ),
        ("0 30 100 30 SLOPE 2", "SECTIONVIEW 0 30 100 30 SLOPE 2"),
        ("0 30 100 x", "SECTIONVIEW 0 30 100 x"),
        ("NaN 30 100 30", "SECTIONVIEW NaN 30 100 30"),
        ("0 30 100 inf", "SECTIONVIEW 0 30 100 inf"),
        ("0 30 100 30 VIEWSCALE", "SECTIONVIEW 0 30 100 30 VIEWSCALE"),
        (
            "0 30 100 30 VIEWSCALE x",
            "SECTIONVIEW 0 30 100 30 VIEWSCALE x",
        ),
        (
            "0 30 100 30 VIEWSCALE NaN",
            "SECTIONVIEW 0 30 100 30 VIEWSCALE NaN",
        ),
        (
            "0 30 100 30 VIEWSCALE inf",
            "SECTIONVIEW 0 30 100 30 VIEWSCALE inf",
        ),
        (
            "0 30 100 30 VIEWSCALE -inf",
            "SECTIONVIEW 0 30 100 30 VIEWSCALE -inf",
        ),
        (
            "0 30 100 30 VIEWSCALE 0",
            "SECTIONVIEW 0 30 100 30 VIEWSCALE 0",
        ),
        (
            "0 30 100 30 VIEWSCALE -1",
            "SECTIONVIEW 0 30 100 30 VIEWSCALE -1",
        ),
        (
            "0 30 100 30 VIEWSCALE 1000.1",
            "SECTIONVIEW 0 30 100 30 VIEWSCALE 1000.1",
        ),
        (
            "0 30 100 30 VIEWSCALE 2 3",
            "SECTIONVIEW 0 30 100 30 VIEWSCALE 2 3",
        ),
        (
            "0 30 100 30 VIEWSCALE 2 VIEWSCALE 3",
            "SECTIONVIEW 0 30 100 30 VIEWSCALE 2 VIEWSCALE 3",
        ),
        (
            "0 30 100 30 VIEWSCALE 2 ANGLE",
            "SECTIONVIEW 0 30 100 30 VIEWSCALE 2 ANGLE",
        ),
        (
            "0 30 100 30 ANGLE 30 VIEWSCALE 2 SCALE",
            "SECTIONVIEW 0 30 100 30 ANGLE 30 VIEWSCALE 2 SCALE",
        ),
        (
            "0 30 100 30 VIEWSCALE 2 FOO 3",
            "SECTIONVIEW 0 30 100 30 VIEWSCALE 2 FOO 3",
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
fn sectionview_argument_dispatches_the_angle_form_to_the_command() {
    let session = blank_session();
    // A blank session has no paper sheet: a parsed argument stops at the
    // drawing command's sheet gate instead of a `drawing.section_argument`
    // refusal.
    let error = session
        .sectionview_argument("0 30 100 30", "SECTIONVIEW 0 30 100 30")
        .expect_err("the blank session has no sheet");
    assert!(
        error.contains("drawing.no_sheet") || error.contains("drawing.no_view"),
        "the four-coordinate form parsed and reached the sheet gate: {error}"
    );
    let error = session
        .sectionview_argument("0 30 100 30 ANGLE 30", "SECTIONVIEW 0 30 100 30 ANGLE 30")
        .expect_err("the blank session has no sheet");
    assert!(
        error.contains("drawing.no_sheet") || error.contains("drawing.no_view"),
        "the ANGLE form parsed and reached the sheet gate: {error}"
    );
    let error = session
        .sectionview_argument("0 30 100 30 SCALE 2", "SECTIONVIEW 0 30 100 30 SCALE 2")
        .expect_err("the blank session has no sheet");
    assert!(
        error.contains("drawing.no_sheet") || error.contains("drawing.no_view"),
        "the SCALE form parsed and reached the sheet gate: {error}"
    );
    let error = session
        .sectionview_argument(
            "0 30 100 30 SCALE 2 ANGLE 30",
            "SECTIONVIEW 0 30 100 30 SCALE 2 ANGLE 30",
        )
        .expect_err("the blank session has no sheet");
    assert!(
        error.contains("drawing.no_sheet") || error.contains("drawing.no_view"),
        "the SCALE-then-ANGLE form parsed and reached the sheet gate: {error}"
    );
    let error = session
        .sectionview_argument(
            "0 30 100 30 VIEWSCALE 0.5",
            "SECTIONVIEW 0 30 100 30 VIEWSCALE 0.5",
        )
        .expect_err("the blank session has no sheet");
    assert!(
        error.contains("drawing.no_sheet") || error.contains("drawing.no_view"),
        "the VIEWSCALE form parsed and reached the sheet gate: {error}"
    );
    let error = session
        .sectionview_argument(
            "0 30 100 30 VIEWSCALE 0.5 SCALE 2 ANGLE 30",
            "SECTIONVIEW 0 30 100 30 VIEWSCALE 0.5 SCALE 2 ANGLE 30",
        )
        .expect_err("the blank session has no sheet");
    assert!(
        error.contains("drawing.no_sheet") || error.contains("drawing.no_view"),
        "the VIEWSCALE-then-SCALE-then-ANGLE form parsed and reached the sheet gate: {error}"
    );
    let error = session
        .sectionview_argument("0 30 100 30 ANGLE x", "SECTIONVIEW 0 30 100 30 ANGLE x")
        .expect_err("a non-numeric angle is refused");
    assert!(error.contains("drawing.section_argument"), "{error}");
    let error = session
        .sectionview_argument("0 30 100 30 SCALE 0", "SECTIONVIEW 0 30 100 30 SCALE 0")
        .expect_err("a non-positive scale is refused");
    assert!(error.contains("drawing.section_argument"), "{error}");
    let error = session
        .sectionview_argument(
            "0 30 100 30 VIEWSCALE 0",
            "SECTIONVIEW 0 30 100 30 VIEWSCALE 0",
        )
        .expect_err("a non-positive view scale is refused");
    assert!(error.contains("drawing.section_argument"), "{error}");
    assert_eq!(
        normalize_command("SECTIONVIEW"),
        Some(CommandId::SectionView)
    );
}
