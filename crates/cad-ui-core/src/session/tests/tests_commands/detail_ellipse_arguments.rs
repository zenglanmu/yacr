//! Typed `DETAILVIEW ELLIPSE cx cy rx ry` argument grammar: exactly four finite
//! model values with positive semi-axes (axis-aligned, no rotation). The
//! circle, rectangle and polygon forms stay unchanged.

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
fn detailview_ellipse_form_parses_to_its_payload() {
    assert_eq!(
        parse_detailview_argument("ELLIPSE 50 30 30 20", "DETAILVIEW ELLIPSE 50 30 30 20"),
        Ok(DetailViewInput::Ellipse {
            center: [50.0, 30.0],
            rx: 30.0,
            ry: 20.0,
        })
    );
    // The ELLIPSE keyword is case-insensitive and the semi-axes may be equal
    // (a circle written in the ellipse grammar).
    assert_eq!(
        parse_detailview_argument("ellipse 1 2 3 3", "DETAILVIEW ellipse 1 2 3 3"),
        Ok(DetailViewInput::Ellipse {
            center: [1.0, 2.0],
            rx: 3.0,
            ry: 3.0,
        })
    );
    // The historical circle form is unchanged: three numbers, no keyword.
    assert_eq!(
        parse_detailview_argument("10 10 20", "DETAILVIEW 10 10 20"),
        Ok(DetailViewInput::Circle {
            center: [10.0, 10.0],
            radius: 20.0,
        })
    );
    // The rectangle and polygon forms are unchanged.
    assert_eq!(
        parse_detailview_argument("RECT 10 10 60 40", "DETAILVIEW RECT 10 10 60 40"),
        Ok(DetailViewInput::Rect {
            min: [10.0, 10.0],
            max: [60.0, 40.0],
        })
    );
    assert_eq!(
        parse_detailview_argument("POLY 0 0 10 0 10 10", "DETAILVIEW POLY 0 0 10 0 10 10"),
        Ok(DetailViewInput::Poly {
            vertices: vec![[0.0, 0.0], [10.0, 0.0], [10.0, 10.0]],
        })
    );
}

#[test]
fn detailview_ellipse_refuses_missing_extra_and_invalid_axes() {
    for (argument, text) in [
        ("ELLIPSE", "DETAILVIEW ELLIPSE"),
        ("ELLIPSE 50", "DETAILVIEW ELLIPSE 50"),
        ("ELLIPSE 50 30 30", "DETAILVIEW ELLIPSE 50 30 30"),
        (
            "ELLIPSE 50 30 30 20 10",
            "DETAILVIEW ELLIPSE 50 30 30 20 10",
        ),
        (
            "ELLIPSE 50 30 30 20 extra",
            "DETAILVIEW ELLIPSE 50 30 30 20 extra",
        ),
        ("ELLIPSE 50 30 x 20", "DETAILVIEW ELLIPSE 50 30 x 20"),
        ("ELLIPSE 50 30 NaN 20", "DETAILVIEW ELLIPSE 50 30 NaN 20"),
        ("ELLIPSE 50 30 30 inf", "DETAILVIEW ELLIPSE 50 30 30 inf"),
        ("ELLIPSE 50 30 0 20", "DETAILVIEW ELLIPSE 50 30 0 20"),
        ("ELLIPSE 50 30 30 0", "DETAILVIEW ELLIPSE 50 30 30 0"),
        ("ELLIPSE 50 30 -3 20", "DETAILVIEW ELLIPSE 50 30 -3 20"),
        ("ELLIPSE 50 30 30 -2", "DETAILVIEW ELLIPSE 50 30 30 -2"),
    ] {
        let error = parse_detailview_argument(argument, text).expect_err("refused");
        assert!(
            error.starts_with("drawing.detail_argument:"),
            "unexpected code: {error}"
        );
        assert!(
            error.contains(
                "DETAILVIEW ELLIPSE takes four finite model values (cx cy rx ry) with rx > 0 and \
                 ry > 0"
            ),
            "{error}"
        );
        assert!(error.contains(&format!("got {text}")), "{error}");
    }
}

#[test]
fn detailview_argument_dispatches_the_ellipse_form_to_the_command() {
    let session = blank_session();
    // A blank session has no paper sheet: a parsed argument stops at the
    // drawing command's sheet gate instead of a `drawing.detail_argument`
    // refusal.
    let error = session
        .detailview_argument("ELLIPSE 50 30 30 20", "DETAILVIEW ELLIPSE 50 30 30 20")
        .expect_err("the blank session has no sheet");
    assert!(
        error.contains("drawing.no_sheet") || error.contains("drawing.no_view"),
        "the ellipse argument parsed and reached the sheet gate: {error}"
    );
    let error = session
        .detailview_argument("ELLIPSE 50 30 0 20", "DETAILVIEW ELLIPSE 50 30 0 20")
        .expect_err("a zero semi-axis is refused");
    assert!(error.contains("drawing.detail_argument"), "{error}");
    assert_eq!(normalize_command("DETAILVIEW"), Some(CommandId::DetailView));
}
