//! Typed-argument contracts for the custom metric `HOLE ... THREAD
//! M<major>x<pitch>` decoration.

use super::super::super::*;
use cad_app::{HoleCounterbore, HoleInput};

use crate::session::commands::{parse_hole_argument, HOLE_MAX_DEPTH};

fn base() -> HoleInput {
    HoleInput {
        x: 0.0,
        y: 0.0,
        diameter: 6.0,
        depth: Some(5.0),
        counterbore: None,
        countersink: None,
        center_from_point: false,
        center_from_face: false,
        thread_nominal: None,
        thread_standard: None,
    }
}

#[test]
fn hole_custom_thread_parses_on_all_three_forms_and_canonicalises() {
    let explicit = HoleInput {
        x: 1.0,
        y: 2.0,
        thread_nominal: Some(7.0),
        thread_standard: Some("M7x1".into()),
        ..base()
    };
    assert_eq!(
        parse_hole_argument("1 2 6 5 THREAD M7x1"),
        Ok(explicit.clone())
    );

    let lowercase = HoleInput {
        x: 1.0,
        y: 2.0,
        thread_nominal: Some(7.5),
        thread_standard: Some("M7.5x1.25".into()),
        ..base()
    };
    assert_eq!(
        parse_hole_argument("1 2 6 5 THREAD m7.5X1.25"),
        Ok(lowercase),
        "lowercase m and uppercase X are canonicalised to M7.5x1.25"
    );

    let trailing_zero = HoleInput {
        x: 1.0,
        y: 2.0,
        thread_nominal: Some(7.0),
        thread_standard: Some("M7x1".into()),
        ..base()
    };
    assert_eq!(
        parse_hole_argument("1 2 6 5 CBORE 10 2 THREAD M7x1.0"),
        Ok(HoleInput {
            counterbore: Some(HoleCounterbore {
                diameter: 10.0,
                depth: 2.0,
            }),
            ..trailing_zero
        }),
        "M7x1.0 canonicalises to M7x1"
    );

    let point = HoleInput {
        center_from_point: true,
        thread_nominal: Some(7.5),
        thread_standard: Some("M7.5x1.25".into()),
        ..base()
    };
    assert_eq!(
        parse_hole_argument("POINT 6 5 THREAD m7.50x1.250"),
        Ok(point),
        "trailing zeros are dropped on the point form"
    );

    let face = HoleInput {
        center_from_face: true,
        depth: None,
        thread_nominal: Some(7.0),
        thread_standard: Some("M7x1".into()),
        ..base()
    };
    assert_eq!(
        parse_hole_argument("FACE 6 THROUGH THREAD M7X1"),
        Ok(face),
        "the face form accepts the uppercase separator"
    );
}

#[test]
fn hole_custom_thread_keeps_the_table_first_and_the_numeric_path() {
    for (token, name, nominal) in [
        ("M6", "M6", 6.0),
        ("M6x0.75", "M6x0.75", 6.0),
        ("M8x1", "M8x1", 8.0),
        ("M10x1.25", "M10x1.25", 10.0),
        ("#4-40", "#4-40", 2.8448),
        ("1/4-20", "1/4-20", 6.35),
    ] {
        let parsed = parse_hole_argument(&format!("1 2 6 5 THREAD {token}"))
            .unwrap_or_else(|error| panic!("{token}: {error}"));
        assert_eq!(parsed.thread_standard.as_deref(), Some(name), "{token}");
        assert_eq!(parsed.thread_nominal, Some(nominal), "{token}");
    }

    // A metric designation outside the table becomes a custom thread.
    let custom = parse_hole_argument("1 2 5 5 THREAD M6x1").expect("M6x1Custom");
    assert_eq!(custom.thread_standard.as_deref(), Some("M6x1"));
    assert_eq!(custom.thread_nominal, Some(6.0));

    // A numeric token keeps the old path (no standard name).
    let numeric = parse_hole_argument("1 2 6 5 THREAD 7").expect("numeric THREAD 7");
    assert_eq!(numeric.thread_standard, None);
    assert_eq!(numeric.thread_nominal, Some(7.0));
}

#[test]
fn hole_custom_thread_accepts_the_length_bounds() {
    assert_eq!(HOLE_MAX_DEPTH, 1_000_000.0);
    let parsed =
        parse_hole_argument("1 2 6 5 THREAD M1000000x999999").expect("the inclusive major bound");
    assert_eq!(parsed.thread_standard.as_deref(), Some("M1000000x999999"));
    assert_eq!(parsed.thread_nominal, Some(1_000_000.0));
}

#[test]
fn hole_custom_thread_refuses_malformed_and_out_of_range_tokens() {
    for argument in [
        "1 2 6 5 THREAD M7",
        "1 2 6 5 THREAD M7x",
        "1 2 6 5 THREAD M7x0",
        "1 2 6 5 THREAD M7x8",
        "1 2 6 5 THREAD M7x7",
        "1 2 6 5 THREAD M-7x1",
        "1 2 6 5 THREAD M7x-1",
        "1 2 6 5 THREAD M7x1x2",
        "1 2 6 5 THREAD M7xNaN",
        "1 2 6 5 THREAD M7x1.5foo",
        "1 2 6 5 THREAD M7x1e0",
        "1 2 6 5 THREAD M1000001x1",
        "1 2 6 5 THREAD M7.5",
        "1 2 6 5 THREAD #12-24",
        "1 2 6 5 THREAD Mx1",
        "1 2 6 5 THREAD M7x1.",
        "1 2 6 5 THREAD .5x1",
        "POINT 6 5 THREAD M7x8",
        "FACE 6 THROUGH THREAD M7x0",
        "1 2 6 5 CBORE 10 2 THREAD M7x1x2",
    ] {
        let error = parse_hole_argument(argument).expect_err(argument);
        assert!(error.starts_with("hole.thread"), "{argument}: {error}");
        assert!(error.contains("M<major>x<pitch>"), "{argument}: {error}");
    }
    let error = parse_hole_argument("1 2 6 5 THREAD M7x8").expect_err("M7x8");
    assert!(
        error.contains(
            "M3, M3x0.35, M4, M4x0.5, M5, M5x0.5, M6, M6x0.75, M8, M8x1, M10, \
             M10x1.25, M12, M12x1.25, M14x1.5, M16, M16x1.5, M18x1.5, M20, M20x1.5, \
             M24, M24x2, M30, M30x2, M36, M36x3, a unified inch UNC/UNF thread \
             #4-40, #6-32, #8-32, #10-24, #10-32, 1/4-20, 1/4-28, 5/16-18, \
             5/16-24, 3/8-16, 3/8-24, 7/16-14, 1/2-13, 1/2-20, 5/8-11, 3/4-10, \
             3/4-16, 7/8-9, 7/8-14, 1-8, 1-12, 1-1/4-7, 1-1/4-12, a BSPP parallel \
             pipe thread G1/8, G1/4, G3/8, G1/2, G3/4, G1, G1-1/4, G1-1/2, G2, a BSPT \
             taper pipe thread R1/8, R1/4, R3/8, R1/2, R3/4, R1, R1-1/4, R1-1/2, R2, an \
             NPT taper pipe thread NPT1/8, NPT1/4, NPT3/8, NPT1/2, NPT3/4, NPT1, \
             NPT1-1/4, NPT1-1/2, NPT2"
        ),
        "{error}"
    );
    assert!(error.contains("got M7x8"), "{error}");
}
