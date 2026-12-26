//! Typed-argument contracts for the simple vertical `HOLE` command.

use super::super::super::*;
use cad_app::{CommandId, ExtendedCommandId, HoleCounterbore, HoleCountersink, HoleInput};

use crate::session::commands::{
    parse_hole_argument, ARGUMENT_SELECTORS, HOLE_MAX_DEPTH, HOLE_SELECTOR,
};

#[test]
fn hole_is_an_admitted_argument_selector_and_work_only_command() {
    assert!(
        ARGUMENT_SELECTORS.contains(&HOLE_SELECTOR),
        "HOLE must be an argument selector"
    );
    let id = CommandId::Extended(ExtendedCommandId::Hole);
    assert_eq!(normalize_command("HOLE"), Some(id));
    assert_eq!(normalize_command(" hole "), Some(id));
    assert_eq!(canonical_command_name("HOLE"), Some("HOLE"));
    assert!(
        id.requires_work_mode(),
        "HOLE rewrites one body, so Viewer must refuse it"
    );
}

#[test]
fn hole_argument_is_centre_diameter_and_depth_or_through() {
    assert_eq!(
        parse_hole_argument("1 2 10 5"),
        Ok(HoleInput {
            x: 1.0,
            y: 2.0,
            diameter: 10.0,
            depth: Some(5.0),
            counterbore: None,
            countersink: None,
            center_from_point: false,
            center_from_face: false,
            thread_nominal: None,
            thread_standard: None,
        })
    );
    assert_eq!(
        parse_hole_argument("-1.5 2.25 0.5 THROUGH"),
        Ok(HoleInput {
            x: -1.5,
            y: 2.25,
            diameter: 0.5,
            depth: None,
            counterbore: None,
            countersink: None,
            center_from_point: false,
            center_from_face: false,
            thread_nominal: None,
            thread_standard: None,
        })
    );
    assert_eq!(
        parse_hole_argument("0 0 4 through"),
        Ok(HoleInput {
            x: 0.0,
            y: 0.0,
            diameter: 4.0,
            depth: None,
            counterbore: None,
            countersink: None,
            center_from_point: false,
            center_from_face: false,
            thread_nominal: None,
            thread_standard: None,
        })
    );
}

#[test]
fn hole_argument_takes_an_optional_trailing_counterbore() {
    assert_eq!(
        parse_hole_argument("1 2 10 5 CBORE 16 2"),
        Ok(HoleInput {
            x: 1.0,
            y: 2.0,
            diameter: 10.0,
            depth: Some(5.0),
            counterbore: Some(HoleCounterbore {
                diameter: 16.0,
                depth: 2.0,
            }),
            countersink: None,
            center_from_point: false,
            center_from_face: false,
            thread_nominal: None,
            thread_standard: None,
        })
    );
    assert_eq!(
        parse_hole_argument("0 0 4 through cbore 8 1.5"),
        Ok(HoleInput {
            x: 0.0,
            y: 0.0,
            diameter: 4.0,
            depth: None,
            counterbore: Some(HoleCounterbore {
                diameter: 8.0,
                depth: 1.5,
            }),
            countersink: None,
            center_from_point: false,
            center_from_face: false,
            thread_nominal: None,
            thread_standard: None,
        })
    );
    assert_eq!(
        parse_hole_argument("1 2 10 5 CbOrE 16 2"),
        Ok(HoleInput {
            x: 1.0,
            y: 2.0,
            diameter: 10.0,
            depth: Some(5.0),
            counterbore: Some(HoleCounterbore {
                diameter: 16.0,
                depth: 2.0,
            }),
            countersink: None,
            center_from_point: false,
            center_from_face: false,
            thread_nominal: None,
            thread_standard: None,
        })
    );
}

#[test]
fn hole_argument_refuses_missing_extra_and_non_positive_tokens_by_name() {
    for (argument, code) in [
        ("", "hole.invalid_payload"),
        ("1 2 10", "hole.invalid_payload"),
        ("1 2 10 5 6", "hole.invalid_payload"),
        ("1 2 10 5 CBORE", "hole.invalid_payload"),
        ("1 2 10 5 CBORE 16", "hole.invalid_payload"),
        ("1 2 10 5 CBORE 16 2 3", "hole.invalid_payload"),
        ("1 2 10 UP", "hole.depth"),
        ("1 2 10 1e-2", "hole.depth"),
        ("x 2 10 5", "hole.coordinate"),
        ("1 y 10 5", "hole.coordinate"),
        ("1 2 zero 5", "hole.diameter"),
        ("1 2 0 5", "hole.diameter"),
        ("1 2 -2 5", "hole.diameter"),
        ("1 2 10 0", "hole.depth"),
        ("1 2 10 -3", "hole.depth"),
        ("1 2 10 1000001", "hole.depth"),
        ("1 2 10 5 CBORE x 2", "hole.counterbore_diameter"),
        ("1 2 10 5 CBORE 0 2", "hole.counterbore_diameter"),
        ("1 2 10 5 CBORE -2 2", "hole.counterbore_diameter"),
        ("1 2 10 5 CBORE 16 x", "hole.counterbore_depth"),
        ("1 2 10 5 CBORE 16 0", "hole.counterbore_depth"),
        ("1 2 10 5 CBORE 16 -2", "hole.counterbore_depth"),
        ("1 2 10 5 CBORE 16 1000001", "hole.counterbore_depth"),
    ] {
        let error = parse_hole_argument(argument).expect_err(argument);
        assert!(error.starts_with(code), "{argument}: {error}");
    }
    assert_eq!(HOLE_MAX_DEPTH, 1_000_000.0);
    assert!(parse_hole_argument("1 2 10 1000000").is_ok());
    assert!(parse_hole_argument("1 2 10 1000000.0001").is_err());
    assert!(parse_hole_argument("1 2 10 5 CBORE 16 1000000").is_ok());
    assert!(parse_hole_argument("1 2 10 5 CBORE 16 1000000.0001").is_err());
}

#[test]
fn hole_argument_takes_an_optional_trailing_countersink_but_not_both() {
    assert_eq!(
        parse_hole_argument("1 2 10 5 CSINK 16 60"),
        Ok(HoleInput {
            x: 1.0,
            y: 2.0,
            diameter: 10.0,
            depth: Some(5.0),
            counterbore: None,
            countersink: Some(HoleCountersink {
                diameter: 16.0,
                angle: 60.0,
            }),
            center_from_point: false,
            center_from_face: false,
            thread_nominal: None,
            thread_standard: None,
        })
    );
    assert_eq!(
        parse_hole_argument("0 0 4 through csink 8 90"),
        Ok(HoleInput {
            x: 0.0,
            y: 0.0,
            diameter: 4.0,
            depth: None,
            counterbore: None,
            countersink: Some(HoleCountersink {
                diameter: 8.0,
                angle: 90.0,
            }),
            center_from_point: false,
            center_from_face: false,
            thread_nominal: None,
            thread_standard: None,
        })
    );
    assert_eq!(
        parse_hole_argument("1 2 10 5 CsInK 16 2"),
        Ok(HoleInput {
            x: 1.0,
            y: 2.0,
            diameter: 10.0,
            depth: Some(5.0),
            counterbore: None,
            countersink: Some(HoleCountersink {
                diameter: 16.0,
                angle: 2.0,
            }),
            center_from_point: false,
            center_from_face: false,
            thread_nominal: None,
            thread_standard: None,
        })
    );
    // The grammar only requires a finite positive angle; the (0, 180) range is
    // enforced by the host as `hole.countersink_angle`.
    assert!(parse_hole_argument("1 2 10 5 CSINK 16 200").is_ok());
    for (argument, code) in [
        ("1 2 10 5 CSINK", "hole.invalid_payload"),
        ("1 2 10 5 CSINK 16", "hole.invalid_payload"),
        ("1 2 10 5 CSINK 16 2 3", "hole.invalid_payload"),
        ("1 2 10 5 CSINK 16 2 CBORE 20 1", "hole.invalid_payload"),
        ("1 2 10 5 CBORE 16 2 CSINK 20 1", "hole.invalid_payload"),
        ("1 2 10 5 CSINK x 60", "hole.countersink_diameter"),
        ("1 2 10 5 CSINK 0 60", "hole.countersink_diameter"),
        ("1 2 10 5 CSINK -2 60", "hole.countersink_diameter"),
        ("1 2 10 5 CSINK 16 x", "hole.countersink_angle"),
        ("1 2 10 5 CSINK 16 0", "hole.countersink_angle"),
        ("1 2 10 5 CSINK 16 -5", "hole.countersink_angle"),
    ] {
        let error = parse_hole_argument(argument).expect_err(argument);
        assert!(error.starts_with(code), "{argument}: {error}");
    }
}

#[test]
fn hole_point_form_takes_the_centre_from_the_selected_sketch_point() {
    assert_eq!(
        parse_hole_argument("POINT 8 6"),
        Ok(HoleInput {
            x: 0.0,
            y: 0.0,
            diameter: 8.0,
            depth: Some(6.0),
            counterbore: None,
            countersink: None,
            center_from_point: true,
            center_from_face: false,
            thread_nominal: None,
            thread_standard: None,
        })
    );
    assert_eq!(
        parse_hole_argument("point 8 through"),
        Ok(HoleInput {
            x: 0.0,
            y: 0.0,
            diameter: 8.0,
            depth: None,
            counterbore: None,
            countersink: None,
            center_from_point: true,
            center_from_face: false,
            thread_nominal: None,
            thread_standard: None,
        })
    );
    assert_eq!(
        parse_hole_argument("PoInT 8 6 CBORE 14 2"),
        Ok(HoleInput {
            x: 0.0,
            y: 0.0,
            diameter: 8.0,
            depth: Some(6.0),
            counterbore: Some(HoleCounterbore {
                diameter: 14.0,
                depth: 2.0,
            }),
            countersink: None,
            center_from_point: true,
            center_from_face: false,
            thread_nominal: None,
            thread_standard: None,
        })
    );
    assert_eq!(
        parse_hole_argument("POINT 8 THROUGH CSINK 14 90"),
        Ok(HoleInput {
            x: 0.0,
            y: 0.0,
            diameter: 8.0,
            depth: None,
            counterbore: None,
            countersink: Some(HoleCountersink {
                diameter: 14.0,
                angle: 90.0,
            }),
            center_from_point: true,
            center_from_face: false,
            thread_nominal: None,
            thread_standard: None,
        })
    );
    // The grammar only requires a finite positive angle; the (0, 180) range is
    // enforced by the host as `hole.countersink_angle`.
    assert!(parse_hole_argument("POINT 8 6 CSINK 14 200").is_ok());
}

#[test]
fn hole_point_form_refuses_bad_token_shapes_and_values_by_name() {
    for (argument, code) in [
        ("POINT", "hole.invalid_payload"),
        ("POINT 8", "hole.invalid_payload"),
        ("POINT 8 6 7", "hole.invalid_payload"),
        ("POINT x 6", "hole.invalid_payload"),
        ("POINT 8 y", "hole.invalid_payload"),
        ("POINT 8 6 CBORE", "hole.invalid_payload"),
        ("POINT 8 6 CBORE 14", "hole.invalid_payload"),
        ("POINT 8 6 CBORE 14 2 3", "hole.invalid_payload"),
        ("POINT 8 6 CSINK", "hole.invalid_payload"),
        ("POINT 8 6 CSINK 14", "hole.invalid_payload"),
        ("POINT 8 6 CSINK 14 90 1", "hole.invalid_payload"),
        ("POINT 8 6 CBORE 14 2 CSINK 16 90", "hole.invalid_payload"),
        ("POINT 0 6", "hole.diameter"),
        ("POINT -2 6", "hole.diameter"),
        ("POINT 8 0", "hole.depth"),
        ("POINT 8 -2", "hole.depth"),
        ("POINT 8 1000001", "hole.depth"),
        ("POINT 8 6 CBORE x 2", "hole.counterbore_diameter"),
        ("POINT 8 6 CBORE 0 2", "hole.counterbore_diameter"),
        ("POINT 8 6 CBORE 14 0", "hole.counterbore_depth"),
        ("POINT 8 6 CSINK x 90", "hole.countersink_diameter"),
        ("POINT 8 6 CSINK 0 90", "hole.countersink_diameter"),
        ("POINT 8 6 CSINK 14 x", "hole.countersink_angle"),
        ("POINT 8 6 CSINK 14 0", "hole.countersink_angle"),
    ] {
        let error = parse_hole_argument(argument).expect_err(argument);
        assert!(error.starts_with(code), "{argument}: {error}");
    }
    let shape = parse_hole_argument("POINT 8").expect_err("missing depth");
    assert!(
        shape.contains("HOLE POINT"),
        "the point-form payload refusal names the POINT form: {shape}"
    );
}

#[test]
fn hole_face_form_takes_the_centre_and_direction_from_the_selected_planar_face() {
    assert_eq!(
        parse_hole_argument("FACE 8 6"),
        Ok(HoleInput {
            x: 0.0,
            y: 0.0,
            diameter: 8.0,
            depth: Some(6.0),
            counterbore: None,
            countersink: None,
            center_from_point: false,
            center_from_face: true,
            thread_nominal: None,
            thread_standard: None,
        })
    );
    assert_eq!(
        parse_hole_argument("face 8 through"),
        Ok(HoleInput {
            x: 0.0,
            y: 0.0,
            diameter: 8.0,
            depth: None,
            counterbore: None,
            countersink: None,
            center_from_point: false,
            center_from_face: true,
            thread_nominal: None,
            thread_standard: None,
        })
    );
    assert_eq!(
        parse_hole_argument("FaCe 0.5 THROUGH"),
        Ok(HoleInput {
            x: 0.0,
            y: 0.0,
            diameter: 0.5,
            depth: None,
            counterbore: None,
            countersink: None,
            center_from_point: false,
            center_from_face: true,
            thread_nominal: None,
            thread_standard: None,
        })
    );
    assert_eq!(
        parse_hole_argument("FACE 8 6 CBORE 14 2"),
        Ok(HoleInput {
            x: 0.0,
            y: 0.0,
            diameter: 8.0,
            depth: Some(6.0),
            counterbore: Some(HoleCounterbore {
                diameter: 14.0,
                depth: 2.0,
            }),
            countersink: None,
            center_from_point: false,
            center_from_face: true,
            thread_nominal: None,
            thread_standard: None,
        })
    );
    assert_eq!(
        parse_hole_argument("face 8 THROUGH csink 14 90"),
        Ok(HoleInput {
            x: 0.0,
            y: 0.0,
            diameter: 8.0,
            depth: None,
            counterbore: None,
            countersink: Some(HoleCountersink {
                diameter: 14.0,
                angle: 90.0,
            }),
            center_from_point: false,
            center_from_face: true,
            thread_nominal: None,
            thread_standard: None,
        })
    );
    assert_eq!(
        parse_hole_argument("FACE 0.4 0.5 CsInK 0.8 90"),
        Ok(HoleInput {
            x: 0.0,
            y: 0.0,
            diameter: 0.4,
            depth: Some(0.5),
            counterbore: None,
            countersink: Some(HoleCountersink {
                diameter: 0.8,
                angle: 90.0,
            }),
            center_from_point: false,
            center_from_face: true,
            thread_nominal: None,
            thread_standard: None,
        })
    );
    // The grammar only requires a finite positive angle; the (0, 180) range is
    // enforced by the host as `hole.countersink_angle`.
    assert!(parse_hole_argument("FACE 8 6 CSINK 14 200").is_ok());
    assert!(parse_hole_argument("FACE 8 1000000").is_ok());
}

#[test]
fn hole_face_form_refuses_bad_token_shapes_values_and_feature_values() {
    for (argument, code) in [
        ("FACE", "hole.invalid_payload"),
        ("FACE 8", "hole.invalid_payload"),
        ("FACE 8 6 7", "hole.invalid_payload"),
        ("FACE 8 6 CBORE 14", "hole.invalid_payload"),
        ("FACE 8 6 CBORE 14 2 3", "hole.invalid_payload"),
        ("FACE 8 6 CSINK 14", "hole.invalid_payload"),
        ("FACE 8 6 CSINK 14 90 1", "hole.invalid_payload"),
        ("FACE 8 6 CBORE 14 2 CSINK 16 90", "hole.invalid_payload"),
        ("FACE 8 6 CSINK 14 90 CBORE 16 2", "hole.invalid_payload"),
        ("FACE x 6", "hole.invalid_payload"),
        ("FACE 8 y", "hole.invalid_payload"),
        ("FACE 0 6", "hole.diameter"),
        ("FACE -2 6", "hole.diameter"),
        ("FACE 8 0", "hole.depth"),
        ("FACE 8 -2", "hole.depth"),
        ("FACE 8 1000001", "hole.depth"),
        ("FACE 8 6 CBORE x 2", "hole.counterbore_diameter"),
        ("FACE 8 6 CBORE 0 2", "hole.counterbore_diameter"),
        ("FACE 8 6 CBORE 14 0", "hole.counterbore_depth"),
        ("FACE 8 6 CBORE 14 1000001", "hole.counterbore_depth"),
        ("FACE 8 6 CSINK x 90", "hole.countersink_diameter"),
        ("FACE 8 6 CSINK 0 90", "hole.countersink_diameter"),
        ("FACE 8 6 CSINK 14 x", "hole.countersink_angle"),
        ("FACE 8 6 CSINK 14 0", "hole.countersink_angle"),
        ("POINT 8 6 FACE 14 2", "hole.invalid_payload"),
        ("FACE POINT 8 6", "hole.invalid_payload"),
    ] {
        let error = parse_hole_argument(argument).expect_err(argument);
        assert!(error.starts_with(code), "{argument}: {error}");
    }
    for argument in ["FACE 8 6 7", "FACE 8 6 CBORE 14", "FACE 8 6 CSINK 14 90 1"] {
        let shape = parse_hole_argument(argument).expect_err(argument);
        assert!(
            shape.contains("HOLE FACE needs")
                && shape.contains("CBORE <diameter> <depth>")
                && shape.contains("CSINK <diameter> <angle>"),
            "the face-form refusal names the form and its options: {shape}"
        );
    }
}
