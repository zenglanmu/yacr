//! Typed-argument contracts for the optional `HOLE ... THREAD <nominal>`
//! cosmetic thread decoration (all three forms, alone or after CBORE/CSINK).

use super::super::super::*;
use cad_app::{HoleCounterbore, HoleCountersink, HoleInput};

use crate::session::commands::{parse_hole_argument, HOLE_MAX_DEPTH};

fn base() -> HoleInput {
    HoleInput {
        x: 0.0,
        y: 0.0,
        diameter: 10.0,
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
fn hole_thread_parses_on_the_explicit_point_and_face_forms() {
    let explicit = HoleInput {
        x: 1.0,
        y: 2.0,
        thread_nominal: Some(12.0),
        thread_standard: None,
        ..base()
    };
    assert_eq!(parse_hole_argument("1 2 10 5 THREAD 12"), Ok(explicit));

    let explicit_through = HoleInput {
        x: 0.0,
        y: 0.0,
        diameter: 4.0,
        depth: None,
        thread_nominal: Some(6.0),
        thread_standard: None,
        ..base()
    };
    assert_eq!(
        parse_hole_argument("0 0 4 through thread 6"),
        Ok(explicit_through)
    );

    let explicit_cbore = HoleInput {
        x: 1.0,
        y: 2.0,
        counterbore: Some(HoleCounterbore {
            diameter: 16.0,
            depth: 2.0,
        }),
        thread_nominal: Some(12.0),
        thread_standard: None,
        ..base()
    };
    assert_eq!(
        parse_hole_argument("1 2 10 5 CBORE 16 2 THREAD 12"),
        Ok(explicit_cbore)
    );

    let explicit_csink = HoleInput {
        x: 1.0,
        y: 2.0,
        countersink: Some(HoleCountersink {
            diameter: 16.0,
            angle: 60.0,
        }),
        thread_nominal: Some(12.0),
        thread_standard: None,
        ..base()
    };
    assert_eq!(
        parse_hole_argument("1 2 10 5 CSINK 16 60 THREAD 12"),
        Ok(explicit_csink)
    );

    let point = HoleInput {
        diameter: 8.0,
        depth: Some(6.0),
        center_from_point: true,
        thread_nominal: Some(10.0),
        thread_standard: None,
        ..base()
    };
    assert_eq!(parse_hole_argument("POINT 8 6 THREAD 10"), Ok(point));

    let point_cbore = HoleInput {
        diameter: 8.0,
        depth: None,
        counterbore: Some(HoleCounterbore {
            diameter: 14.0,
            depth: 2.0,
        }),
        center_from_point: true,
        thread_nominal: Some(10.0),
        thread_standard: None,
        ..base()
    };
    assert_eq!(
        parse_hole_argument("POINT 8 THROUGH CBORE 14 2 THREAD 10"),
        Ok(point_cbore)
    );

    let point_csink = HoleInput {
        diameter: 8.0,
        depth: Some(6.0),
        countersink: Some(HoleCountersink {
            diameter: 14.0,
            angle: 90.0,
        }),
        center_from_point: true,
        thread_nominal: Some(10.0),
        thread_standard: None,
        ..base()
    };
    assert_eq!(
        parse_hole_argument("POINT 8 6 CSINK 14 90 THREAD 10"),
        Ok(point_csink)
    );

    let face = HoleInput {
        diameter: 8.0,
        depth: Some(6.0),
        center_from_face: true,
        thread_nominal: Some(10.0),
        thread_standard: None,
        ..base()
    };
    assert_eq!(parse_hole_argument("FACE 8 6 THREAD 10"), Ok(face));

    let face_cbore = HoleInput {
        diameter: 8.0,
        depth: Some(6.0),
        counterbore: Some(HoleCounterbore {
            diameter: 14.0,
            depth: 2.0,
        }),
        center_from_face: true,
        thread_nominal: Some(10.0),
        thread_standard: None,
        ..base()
    };
    assert_eq!(
        parse_hole_argument("FACE 8 6 CbOrE 14 2 tHrEaD 10"),
        Ok(face_cbore)
    );

    let face_csink = HoleInput {
        diameter: 8.0,
        depth: None,
        countersink: Some(HoleCountersink {
            diameter: 14.0,
            angle: 90.0,
        }),
        center_from_face: true,
        thread_nominal: Some(10.0),
        thread_standard: None,
        ..base()
    };
    assert_eq!(
        parse_hole_argument("FACE 8 THROUGH CSINK 14 90 THREAD 10"),
        Ok(face_csink)
    );

    // No THREAD keeps the old payload exactly (the additive field stays None).
    assert_eq!(
        parse_hole_argument("1 2 10 5"),
        Ok(HoleInput {
            x: 1.0,
            y: 2.0,
            thread_nominal: None,
            thread_standard: None,
            ..base()
        })
    );
    assert_eq!(
        parse_hole_argument("FACE 8 6"),
        Ok(HoleInput {
            diameter: 8.0,
            depth: Some(6.0),
            center_from_face: true,
            ..base()
        })
    );
}

#[test]
fn hole_thread_accepts_the_inclusive_length_bound_and_leaves_the_cross_value_check_to_the_host() {
    assert_eq!(HOLE_MAX_DEPTH, 1_000_000.0);
    assert_eq!(
        parse_hole_argument("1 2 10 5 THREAD 1000000")
            .expect("the inclusive bound")
            .thread_nominal,
        Some(1_000_000.0)
    );
    // The grammar only checks the nominal's own length bounds; whether it is
    // larger than the main hole diameter is the host's `hole.thread_diameter`.
    assert_eq!(
        parse_hole_argument("FACE 8 6 THREAD 5")
            .expect("a nominal below the main diameter reaches the host")
            .thread_nominal,
        Some(5.0)
    );
}

#[test]
fn hole_thread_refuses_missing_non_numeric_and_out_of_range_nominals_by_name() {
    for (argument, code) in [
        ("1 2 10 5 THREAD", "hole.invalid_payload"),
        ("1 2 10 5 THREAD 12 13", "hole.invalid_payload"),
        ("1 2 10 5 THREAD x", "hole.thread"),
        ("1 2 10 5 THREAD NaN", "hole.thread"),
        ("1 2 10 5 THREAD inf", "hole.thread"),
        ("1 2 10 5 THREAD 0", "hole.thread"),
        ("1 2 10 5 THREAD -2", "hole.thread"),
        ("1 2 10 5 THREAD 1000001", "hole.thread"),
        ("1 2 10 5 CBORE 16 2 THREAD", "hole.invalid_payload"),
        ("1 2 10 5 CBORE 16 2 THREAD x", "hole.thread"),
        ("1 2 10 5 CSINK 16 60 THREAD 0", "hole.thread"),
        ("1 2 10 5 THREAD 12 CBORE 16 2", "hole.invalid_payload"),
        ("1 2 10 5 THREAD 12 CSINK 16 60", "hole.invalid_payload"),
        (
            "1 2 10 5 CBORE 16 2 CSINK 20 1 THREAD 12",
            "hole.invalid_payload",
        ),
        (
            "1 2 10 5 CSINK 16 60 CBORE 20 1 THREAD 12",
            "hole.invalid_payload",
        ),
        ("POINT 8 6 THREAD", "hole.invalid_payload"),
        ("POINT 8 6 THREAD x", "hole.thread"),
        ("POINT 8 6 THREAD 0", "hole.thread"),
        ("POINT 8 6 CBORE 14 2 THREAD -1", "hole.thread"),
        ("POINT 8 6 CSINK 14 90 THREAD 12 13", "hole.invalid_payload"),
        ("FACE 8 6 THREAD", "hole.invalid_payload"),
        ("FACE 8 6 THREAD x", "hole.thread"),
        ("FACE 8 6 THREAD 1000001", "hole.thread"),
        ("FACE 8 6 CBORE 14 2 THREAD 0", "hole.thread"),
        ("FACE 8 6 CSINK 14 90 THREAD", "hole.invalid_payload"),
        ("FACE 8 6 THREAD 10 CBORE 14 2", "hole.invalid_payload"),
    ] {
        let error = parse_hole_argument(argument).expect_err(argument);
        assert!(error.starts_with(code), "{argument}: {error}");
    }
}

#[test]
fn hole_thread_parses_standard_metric_threads_on_all_three_forms() {
    let explicit = HoleInput {
        x: 1.0,
        y: 2.0,
        diameter: 5.0,
        depth: Some(12.0),
        thread_nominal: Some(6.0),
        thread_standard: Some("M6".into()),
        ..base()
    };
    assert_eq!(parse_hole_argument("1 2 5 12 THREAD M6"), Ok(explicit));

    let explicit_through_lowercase = HoleInput {
        x: 0.0,
        y: 0.0,
        diameter: 5.0,
        depth: None,
        thread_nominal: Some(6.0),
        thread_standard: Some("M6".into()),
        ..base()
    };
    assert_eq!(
        parse_hole_argument("0 0 5 through thread m6"),
        Ok(explicit_through_lowercase),
        "a lowercase standard name is canonicalised to M6"
    );

    let point = HoleInput {
        diameter: 5.0,
        depth: Some(12.0),
        center_from_point: true,
        thread_nominal: Some(6.0),
        thread_standard: Some("M6".into()),
        ..base()
    };
    assert_eq!(parse_hole_argument("POINT 5 12 THREAD m6"), Ok(point));

    let face = HoleInput {
        diameter: 5.0,
        depth: None,
        center_from_face: true,
        thread_nominal: Some(6.0),
        thread_standard: Some("M6".into()),
        ..base()
    };
    assert_eq!(parse_hole_argument("FACE 5 THROUGH THREAD M6"), Ok(face));

    let explicit_cbore = HoleInput {
        x: 1.0,
        y: 2.0,
        diameter: 5.0,
        depth: Some(12.0),
        counterbore: Some(HoleCounterbore {
            diameter: 8.0,
            depth: 2.0,
        }),
        thread_nominal: Some(6.0),
        thread_standard: Some("M6".into()),
        ..base()
    };
    assert_eq!(
        parse_hole_argument("1 2 5 12 CBORE 8 2 THREAD M6"),
        Ok(explicit_cbore)
    );

    let point_csink = HoleInput {
        diameter: 6.8,
        depth: Some(10.0),
        center_from_point: true,
        countersink: Some(HoleCountersink {
            diameter: 10.0,
            angle: 90.0,
        }),
        thread_nominal: Some(8.0),
        thread_standard: Some("M8".into()),
        ..base()
    };
    assert_eq!(
        parse_hole_argument("POINT 6.8 10 CSINK 10 90 THREAD M8"),
        Ok(point_csink)
    );

    let face_cbore = HoleInput {
        diameter: 17.5,
        depth: None,
        center_from_face: true,
        counterbore: Some(HoleCounterbore {
            diameter: 24.0,
            depth: 3.0,
        }),
        thread_nominal: Some(20.0),
        thread_standard: Some("M20".into()),
        ..base()
    };
    assert_eq!(
        parse_hole_argument("FACE 17.5 THROUGH CBORE 24 3 THREAD M20"),
        Ok(face_cbore),
        "M20 remains a supported standard"
    );
}

#[test]
fn hole_thread_numeric_value_still_has_no_thread_standard() {
    let numeric = HoleInput {
        x: 1.0,
        y: 2.0,
        diameter: 5.0,
        depth: Some(12.0),
        thread_nominal: Some(6.0),
        thread_standard: None,
        ..base()
    };
    let parsed = parse_hole_argument("1 2 5 12 THREAD 6").expect("numeric THREAD 6");
    assert_eq!(parsed, numeric);
    assert_eq!(parsed.thread_standard, None);
    assert_eq!(
        parse_hole_argument("FACE 5 THROUGH THREAD 6")
            .expect("FACE numeric THREAD 6")
            .thread_standard,
        None
    );
}

#[test]
fn hole_thread_refuses_unknown_standard_names_as_hole_thread() {
    for argument in [
        "1 2 5 12 THREAD M7",
        "1 2 5 12 THREAD M0",
        "1 2 5 12 THREAD xyz",
        "POINT 5 12 THREAD M7",
        "FACE 5 THROUGH THREAD m7",
        "1 2 5 12 THREAD M7x",
        "1 2 5 12 CBORE 8 2 THREAD M7x8",
    ] {
        let error = parse_hole_argument(argument).expect_err(argument);
        assert!(error.starts_with("hole.thread"), "{argument}: {error}");
    }
    let error = parse_hole_argument("1 2 5 12 THREAD M7").expect_err("M7");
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
    assert!(error.contains("M<major>x<pitch>"), "{error}");
    assert!(error.contains("got M7"), "{error}");
}

#[test]
fn hole_thread_standard_keeps_the_position_and_token_count_rules() {
    for (argument, code) in [
        ("1 2 5 12 THREAD", "hole.invalid_payload"),
        ("1 2 5 12 THREAD M6 7", "hole.invalid_payload"),
        ("1 2 5 12 THREAD M6 CBORE 8 2", "hole.invalid_payload"),
        ("POINT 5 12 THREAD", "hole.invalid_payload"),
        ("POINT 5 12 THREAD M6 7", "hole.invalid_payload"),
        ("FACE 5 THROUGH THREAD", "hole.invalid_payload"),
        (
            "1 2 5 12 CBORE 8 2 CSINK 9 90 THREAD M6",
            "hole.invalid_payload",
        ),
    ] {
        let error = parse_hole_argument(argument).expect_err(argument);
        assert!(error.starts_with(code), "{argument}: {error}");
    }
}
