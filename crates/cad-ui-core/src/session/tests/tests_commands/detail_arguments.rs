//! Typed `DETAILVIEW` argument grammar: the historical circle form
//! (`cx cy r`), the rectangular form (`RECT x1 y1 x2 y2`), the polygonal and
//! elliptical forms, and the optional trailing `SCALE <factor>`.

use std::cell::RefCell;
use std::rc::Rc;

use super::super::super::*;
use super::super::test_support::*;
use cad_app::{CommandId, DetailViewInput};

use crate::session::drawing_arguments::parse_detailview_argument;

fn blank_session() -> CadSession {
    session(Rc::new(FakeFiles {
        events: RefCell::new(Vec::new()),
    }))
}

#[test]
fn detailview_rect_and_circle_forms_parse_to_their_payloads() {
    assert_eq!(
        parse_detailview_argument("RECT 10 10 60 40", "DETAILVIEW RECT 10 10 60 40"),
        Ok(DetailViewInput::Rect {
            min: [10.0, 10.0],
            max: [60.0, 40.0],
            scale: None,
        })
    );
    // The RECT keyword is case-insensitive.
    assert_eq!(
        parse_detailview_argument("rect 10 10 60 40", "DETAILVIEW rect 10 10 60 40"),
        Ok(DetailViewInput::Rect {
            min: [10.0, 10.0],
            max: [60.0, 40.0],
            scale: None,
        })
    );
    // The historical circle form is unchanged: three numbers, no keyword.
    assert_eq!(
        parse_detailview_argument("10 10 20", "DETAILVIEW 10 10 20"),
        Ok(DetailViewInput::Circle {
            center: [10.0, 10.0],
            radius: 20.0,
            scale: None,
        })
    );
    assert_eq!(
        parse_detailview_argument(" 75 40 18 ", "DETAILVIEW 75 40 18"),
        Ok(DetailViewInput::Circle {
            center: [75.0, 40.0],
            radius: 18.0,
            scale: None,
        })
    );
}

#[test]
fn detailview_rect_refuses_missing_extra_and_non_numeric_values() {
    for (argument, text) in [
        ("RECT", "DETAILVIEW RECT"),
        ("RECT 10", "DETAILVIEW RECT 10"),
        ("RECT 10 10 60", "DETAILVIEW RECT 10 10 60"),
        ("RECT 10 10 60 40 50", "DETAILVIEW RECT 10 10 60 40 50"),
        ("RECT 10 10 x 40", "DETAILVIEW RECT 10 10 x 40"),
        (
            "RECT 10 10 60 40 extra",
            "DETAILVIEW RECT 10 10 60 40 extra",
        ),
        ("RECT 10 10 NaN 40", "DETAILVIEW RECT 10 10 NaN 40"),
        ("RECT 10 10 inf 40", "DETAILVIEW RECT 10 10 inf 40"),
    ] {
        let error = parse_detailview_argument(argument, text).expect_err("refused");
        assert!(
            error.starts_with("drawing.detail_argument:"),
            "unexpected code: {error}"
        );
        assert!(
            error.contains("DETAILVIEW RECT takes four finite model values"),
            "{error}"
        );
        assert!(error.contains(&format!("got {text}")), "{error}");
    }
    // The five-number form is neither a circle nor a RECT line.
    assert!(parse_detailview_argument("1 2 3 4 5", "DETAILVIEW 1 2 3 4 5").is_err());
    // The circle form keeps its three-number grammar and refusal wording.
    for (argument, text) in [
        ("10 10 20 30", "DETAILVIEW 10 10 20 30"),
        ("10 10", "DETAILVIEW 10 10"),
        ("", "DETAILVIEW"),
    ] {
        let error = parse_detailview_argument(argument, text).expect_err("refused");
        assert!(
            error.starts_with("drawing.detail_argument:"),
            "unexpected code: {error}"
        );
        assert!(
            error.contains("DETAILVIEW takes three finite model values"),
            "{error}"
        );
    }
}

#[test]
fn detailview_argument_dispatches_rect_and_circle_forms_to_the_command() {
    let session = blank_session();
    // A blank session has no paper sheet: a parsed argument stops at the
    // drawing command's sheet gate instead of a `drawing.detail_argument`
    // refusal.
    let error = session
        .detailview_argument("RECT 10 10 60 40", "DETAILVIEW RECT 10 10 60 40")
        .expect_err("the blank session has no sheet");
    assert!(
        error.contains("drawing.no_sheet") || error.contains("drawing.no_view"),
        "the rect argument parsed and reached the sheet gate: {error}"
    );
    let error = session
        .detailview_argument("10 10 20", "DETAILVIEW 10 10 20")
        .expect_err("the blank session has no sheet");
    assert!(
        error.contains("drawing.no_sheet") || error.contains("drawing.no_view"),
        "the circle argument still parses: {error}"
    );
    let error = session
        .detailview_argument("RECT 10 10 60", "DETAILVIEW RECT 10 10 60")
        .expect_err("a missing rect value is refused");
    assert!(error.contains("drawing.detail_argument"), "{error}");
    assert_eq!(normalize_command("DETAILVIEW"), Some(CommandId::DetailView));
}

#[test]
fn detailview_scale_parses_after_every_boundary_form() {
    assert_eq!(
        parse_detailview_argument("10 10 20 SCALE 2", "DETAILVIEW 10 10 20 SCALE 2"),
        Ok(DetailViewInput::Circle {
            center: [10.0, 10.0],
            radius: 20.0,
            scale: Some(2.0),
        })
    );
    assert_eq!(
        parse_detailview_argument("10 10 20 scale 0.5", "DETAILVIEW 10 10 20 scale 0.5"),
        Ok(DetailViewInput::Circle {
            center: [10.0, 10.0],
            radius: 20.0,
            scale: Some(0.5),
        })
    );
    assert_eq!(
        parse_detailview_argument(
            "RECT 10 10 60 40 Scale 1000",
            "DETAILVIEW RECT 10 10 60 40 Scale 1000"
        ),
        Ok(DetailViewInput::Rect {
            min: [10.0, 10.0],
            max: [60.0, 40.0],
            scale: Some(1000.0),
        })
    );
    assert_eq!(
        parse_detailview_argument(
            "poly 0 0 10 0 10 10 SCALE 2",
            "DETAILVIEW poly 0 0 10 0 10 10 SCALE 2"
        ),
        Ok(DetailViewInput::Poly {
            vertices: vec![[0.0, 0.0], [10.0, 0.0], [10.0, 10.0]],
            scale: Some(2.0),
        })
    );
    assert_eq!(
        parse_detailview_argument(
            "ELLIPSE 50 30 30 20 SCALE 0.5",
            "DETAILVIEW ELLIPSE 50 30 30 20 SCALE 0.5"
        ),
        Ok(DetailViewInput::Ellipse {
            center: [50.0, 30.0],
            rx: 30.0,
            ry: 20.0,
            angle_deg: 0.0,
            scale: Some(0.5),
        })
    );
    assert_eq!(
        parse_detailview_argument(
            "ELLIPSE 50 30 30 20 45 scale 2",
            "DETAILVIEW ELLIPSE 50 30 30 20 45 scale 2"
        ),
        Ok(DetailViewInput::Ellipse {
            center: [50.0, 30.0],
            rx: 30.0,
            ry: 20.0,
            angle_deg: 45.0,
            scale: Some(2.0),
        })
    );
    // Omitting SCALE keeps the automatic fit (`None`), not `Some(1.0)`.
    assert_eq!(
        parse_detailview_argument("POLY 0 0 10 0 10 10", "DETAILVIEW POLY 0 0 10 0 10 10"),
        Ok(DetailViewInput::Poly {
            vertices: vec![[0.0, 0.0], [10.0, 0.0], [10.0, 10.0]],
            scale: None,
        })
    );
}

#[test]
fn detailview_scale_refuses_invalid_factors_duplicates_and_bad_forms() {
    let bad = [
        ("10 10 20 SCALE 0", "DETAILVIEW 10 10 20 SCALE 0"),
        ("10 10 20 SCALE -1", "DETAILVIEW 10 10 20 SCALE -1"),
        ("10 10 20 SCALE NaN", "DETAILVIEW 10 10 20 SCALE NaN"),
        ("10 10 20 SCALE inf", "DETAILVIEW 10 10 20 SCALE inf"),
        ("10 10 20 SCALE 1000.1", "DETAILVIEW 10 10 20 SCALE 1000.1"),
        ("10 10 20 SCALE", "DETAILVIEW 10 10 20 SCALE"),
        ("10 10 20 SCALE 2 3", "DETAILVIEW 10 10 20 SCALE 2 3"),
        ("10 10 20 SCALE x", "DETAILVIEW 10 10 20 SCALE x"),
        (
            "10 10 20 SCALE 2 extra",
            "DETAILVIEW 10 10 20 SCALE 2 extra",
        ),
        (
            "10 10 20 SCALE 2 SCALE 3",
            "DETAILVIEW 10 10 20 SCALE 2 SCALE 3",
        ),
        (
            "RECT 10 10 60 40 SCALE 2 SCALE 3",
            "DETAILVIEW RECT 10 10 60 40 SCALE 2 SCALE 3",
        ),
        (
            "RECT 10 10 60 40 SCALE",
            "DETAILVIEW RECT 10 10 60 40 SCALE",
        ),
        (
            "RECT 10 10 60 40 SCALE 0",
            "DETAILVIEW RECT 10 10 60 40 SCALE 0",
        ),
        (
            "RECT 10 10 60 40 FOO 2",
            "DETAILVIEW RECT 10 10 60 40 FOO 2",
        ),
        ("POLY 1 2 3 4 SCALE 2", "DETAILVIEW POLY 1 2 3 4 SCALE 2"),
        (
            "POLY 0 0 10 0 10 SCALE 2",
            "DETAILVIEW POLY 0 0 10 0 10 SCALE 2",
        ),
        (
            "POLY 0 0 10 0 10 10 SCALE",
            "DETAILVIEW POLY 0 0 10 0 10 10 SCALE",
        ),
        (
            "ELLIPSE 50 30 30 20 45 0 SCALE 2",
            "DETAILVIEW ELLIPSE 50 30 30 20 45 0 SCALE 2",
        ),
        (
            "ELLIPSE 50 30 30 20 SCALE -2",
            "DETAILVIEW ELLIPSE 50 30 30 20 SCALE -2",
        ),
        (
            "ELLIPSE 50 30 30 20 SCALE 2 3",
            "DETAILVIEW ELLIPSE 50 30 30 20 SCALE 2 3",
        ),
    ];
    for (argument, text) in bad {
        let error = parse_detailview_argument(argument, text).expect_err("refused");
        assert!(
            error.starts_with("drawing.detail_argument:"),
            "{text}: unexpected code: {error}"
        );
        assert!(error.contains(&format!("got {text}")), "{error}");
    }
}

#[test]
fn detailview_scaled_arguments_reach_the_command_and_sheet_gate() {
    let session = blank_session();
    for (argument, text) in [
        ("10 10 20 SCALE 2", "DETAILVIEW 10 10 20 SCALE 2"),
        (
            "RECT 10 10 60 40 SCALE 0.5",
            "DETAILVIEW RECT 10 10 60 40 SCALE 0.5",
        ),
        (
            "POLY 0 0 10 0 10 10 SCALE 2",
            "DETAILVIEW POLY 0 0 10 0 10 10 SCALE 2",
        ),
        (
            "ELLIPSE 50 30 30 20 SCALE 2",
            "DETAILVIEW ELLIPSE 50 30 30 20 SCALE 2",
        ),
    ] {
        let error = session
            .detailview_argument(argument, text)
            .expect_err("the blank session has no sheet");
        assert!(
            error.contains("drawing.no_sheet") || error.contains("drawing.no_view"),
            "{text}: the scaled argument parsed and reached the sheet gate: {error}"
        );
    }
    let error = session
        .detailview_argument("10 10 20 SCALE 0", "DETAILVIEW 10 10 20 SCALE 0")
        .expect_err("a zero scale factor is refused");
    assert!(error.contains("drawing.detail_argument"), "{error}");
}
