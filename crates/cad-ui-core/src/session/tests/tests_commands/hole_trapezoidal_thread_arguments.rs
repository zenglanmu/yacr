//! Typed-argument contracts for the custom metric trapezoidal `HOLE ...
//! THREAD Tr<major>x<pitch>` decoration.

use super::super::super::*;
use cad_app::{HoleCounterbore, HoleInput};

use crate::session::commands::{parse_hole_argument, HOLE_MAX_DEPTH};

fn base() -> HoleInput {
    HoleInput {
        x: 0.0,
        y: 0.0,
        diameter: 8.0,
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
fn hole_trapezoidal_thread_parses_on_all_three_forms_and_canonicalises() {
    let explicit = HoleInput {
        x: 1.0,
        y: 2.0,
        thread_nominal: Some(10.0),
        thread_standard: Some("Tr10x2".into()),
        ..base()
    };
    assert_eq!(
        parse_hole_argument("1 2 8 5 THREAD Tr10x2"),
        Ok(explicit),
        "the explicit form stores the canonical designation and major diameter"
    );

    let lowercase = HoleInput {
        x: 1.0,
        y: 2.0,
        thread_nominal: Some(10.0),
        thread_standard: Some("Tr10x2".into()),
        ..base()
    };
    assert_eq!(
        parse_hole_argument("1 2 8 5 THREAD tr10.0X2.00"),
        Ok(lowercase),
        "lowercase tr/uppercase X and trailing zeros canonicalise to Tr10x2"
    );

    let trailing_zero = HoleInput {
        x: 1.0,
        y: 2.0,
        diameter: 5.0,
        thread_nominal: Some(6.0),
        thread_standard: Some("Tr6x1".into()),
        ..base()
    };
    assert_eq!(
        parse_hole_argument("1 2 5 5 CBORE 10 2 THREAD TR6.0x1.000"),
        Ok(HoleInput {
            counterbore: Some(HoleCounterbore {
                diameter: 10.0,
                depth: 2.0,
            }),
            ..trailing_zero
        }),
        "TR6.0x1.000 canonicalises to Tr6x1 after CBORE"
    );

    let point = HoleInput {
        center_from_point: true,
        thread_nominal: Some(10.0),
        thread_standard: Some("Tr10x2".into()),
        ..base()
    };
    assert_eq!(
        parse_hole_argument("POINT 8 5 THREAD tr10X2"),
        Ok(point),
        "the point form accepts the trapezoidal designation"
    );

    let face = HoleInput {
        center_from_face: true,
        depth: None,
        thread_nominal: Some(20.0),
        thread_standard: Some("Tr20x3".into()),
        ..base()
    };
    assert_eq!(
        parse_hole_argument("FACE 8 THROUGH THREAD Tr20x3"),
        Ok(face),
        "the face form accepts the trapezoidal designation"
    );
}

#[test]
fn hole_trapezoidal_thread_keeps_the_table_first_and_old_paths() {
    for (token, name, nominal) in [
        ("M6", "M6", 6.0),
        ("M10x1.25", "M10x1.25", 10.0),
        ("#4-40", "#4-40", 2.8448),
        ("1/4-20", "1/4-20", 6.35),
    ] {
        let parsed = parse_hole_argument(&format!("1 2 8 5 THREAD {token}"))
            .unwrap_or_else(|error| panic!("{token}: {error}"));
        assert_eq!(parsed.thread_standard.as_deref(), Some(name), "{token}");
        assert_eq!(parsed.thread_nominal, Some(nominal), "{token}");
    }

    // The custom metric M path stays unchanged alongside Tr.
    let metric = parse_hole_argument("1 2 7 5 THREAD M7x1").expect("M7x1 custom");
    assert_eq!(metric.thread_standard.as_deref(), Some("M7x1"));
    assert_eq!(metric.thread_nominal, Some(7.0));

    // A numeric token keeps the old path (no standard name).
    let numeric = parse_hole_argument("1 2 8 5 THREAD 10").expect("numeric THREAD 10");
    assert_eq!(numeric.thread_standard, None);
    assert_eq!(numeric.thread_nominal, Some(10.0));
}

#[test]
fn hole_trapezoidal_thread_accepts_the_length_bounds() {
    assert_eq!(HOLE_MAX_DEPTH, 1_000_000.0);
    let parsed =
        parse_hole_argument("1 2 8 5 THREAD Tr1000000x999999").expect("the inclusive major bound");
    assert_eq!(parsed.thread_standard.as_deref(), Some("Tr1000000x999999"));
    assert_eq!(parsed.thread_nominal, Some(1_000_000.0));
}

#[test]
fn hole_trapezoidal_thread_refuses_malformed_and_out_of_range_tokens() {
    for argument in [
        "1 2 8 5 THREAD Tr10",
        "1 2 8 5 THREAD Tr10x",
        "1 2 8 5 THREAD Tr10x12",
        "1 2 8 5 THREAD Tr10x10",
        "1 2 8 5 THREAD Tr0x2",
        "1 2 8 5 THREAD Tr10x0",
        "1 2 8 5 THREAD Tr10x-1",
        "1 2 8 5 THREAD Tr-10x1",
        "1 2 8 5 THREAD Tr10xabc",
        "1 2 8 5 THREAD Tr10x1e2",
        "1 2 8 5 THREAD Tr10x1x2",
        "1 2 8 5 THREAD Tr10x1.",
        "1 2 8 5 THREAD Tr10x1000001",
        "1 2 8 5 THREAD Tr1000001x1",
        "1 2 8 5 THREAD Tr10.5",
        "1 2 8 5 THREAD Trx2",
        "1 2 8 5 THREAD MTr10x2",
        "1 2 8 5 THREAD TrM10x2",
        "POINT 8 5 THREAD Tr10x12",
        "FACE 8 THROUGH THREAD Tr10x0",
        "1 2 8 5 CBORE 10 2 THREAD TrM10x2",
    ] {
        let error = parse_hole_argument(argument).expect_err(argument);
        assert!(error.starts_with("hole.thread"), "{argument}: {error}");
        assert!(error.contains("Tr<major>x<pitch>"), "{argument}: {error}");
        assert!(error.contains("M<major>x<pitch>"), "{argument}: {error}");
    }
    let error = parse_hole_argument("1 2 8 5 THREAD Tr10x12").expect_err("Tr10x12");
    assert!(error.contains("got Tr10x12"), "{error}");
}
