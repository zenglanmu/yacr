//! Typed `DETAILVIEW POLY x1 y1 x2 y2 ...` argument grammar: an even list of at
//! least six finite model values forming a closed polygon. The circle and
//! rectangle forms stay unchanged.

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
fn detailview_poly_form_parses_to_its_payloads() {
    assert_eq!(
        parse_detailview_argument("POLY 0 0 10 0 10 10", "DETAILVIEW POLY 0 0 10 0 10 10"),
        Ok(DetailViewInput::Poly {
            vertices: vec![[0.0, 0.0], [10.0, 0.0], [10.0, 10.0]],
            scale: None,
        })
    );
    // The POLY keyword is case-insensitive, and more than three vertices are
    // accepted (pairs in input order).
    assert_eq!(
        parse_detailview_argument(
            "poly 0 0 10 0 10 10 0 10",
            "DETAILVIEW poly 0 0 10 0 10 10 0 10"
        ),
        Ok(DetailViewInput::Poly {
            vertices: vec![[0.0, 0.0], [10.0, 0.0], [10.0, 10.0], [0.0, 10.0]],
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
    // The rectangle form is unchanged.
    assert_eq!(
        parse_detailview_argument("RECT 10 10 60 40", "DETAILVIEW RECT 10 10 60 40"),
        Ok(DetailViewInput::Rect {
            min: [10.0, 10.0],
            max: [60.0, 40.0],
            scale: None,
        })
    );
}

#[test]
fn detailview_poly_refuses_missing_odd_and_non_numeric_values() {
    for (argument, text) in [
        ("POLY", "DETAILVIEW POLY"),
        ("POLY 0 0 10 0", "DETAILVIEW POLY 0 0 10 0"),
        ("POLY 0 0 10 0 10", "DETAILVIEW POLY 0 0 10 0 10"),
        ("POLY 0 0 10 0 10 10 5", "DETAILVIEW POLY 0 0 10 0 10 10 5"),
        ("POLY 0 0 10 x 10 10", "DETAILVIEW POLY 0 0 10 x 10 10"),
        ("POLY 0 0 10 0 NaN 10", "DETAILVIEW POLY 0 0 10 0 NaN 10"),
        ("POLY 0 0 10 0 inf 10", "DETAILVIEW POLY 0 0 10 0 inf 10"),
        (
            "POLY 0 0 10 0 10 10 extra",
            "DETAILVIEW POLY 0 0 10 0 10 10 extra",
        ),
    ] {
        let error = parse_detailview_argument(argument, text).expect_err("refused");
        assert!(
            error.starts_with("drawing.detail_argument:"),
            "unexpected code: {error}"
        );
        assert!(
            error
                .contains("DETAILVIEW POLY takes an even list of at least six finite model values"),
            "{error}"
        );
        assert!(error.contains(&format!("got {text}")), "{error}");
    }
}

#[test]
fn detailview_argument_dispatches_the_poly_form_to_the_command() {
    let session = blank_session();
    // A blank session has no paper sheet: a parsed argument stops at the
    // drawing command's sheet gate instead of a `drawing.detail_argument`
    // refusal.
    let error = session
        .detailview_argument("POLY 0 0 10 0 10 10", "DETAILVIEW POLY 0 0 10 0 10 10")
        .expect_err("the blank session has no sheet");
    assert!(
        error.contains("drawing.no_sheet") || error.contains("drawing.no_view"),
        "the poly argument parsed and reached the sheet gate: {error}"
    );
    let error = session
        .detailview_argument("POLY 0 0 10 0 10", "DETAILVIEW POLY 0 0 10 0 10")
        .expect_err("an odd poly value list is refused");
    assert!(error.contains("drawing.detail_argument"), "{error}");
    assert_eq!(normalize_command("DETAILVIEW"), Some(CommandId::DetailView));
}
