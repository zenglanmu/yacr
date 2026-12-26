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
    }
}

#[test]
fn hole_thread_parses_on_the_explicit_point_and_face_forms() {
    let explicit = HoleInput {
        x: 1.0,
        y: 2.0,
        thread_nominal: Some(12.0),
        ..base()
    };
    assert_eq!(parse_hole_argument("1 2 10 5 THREAD 12"), Ok(explicit));

    let explicit_through = HoleInput {
        x: 0.0,
        y: 0.0,
        diameter: 4.0,
        depth: None,
        thread_nominal: Some(6.0),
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
