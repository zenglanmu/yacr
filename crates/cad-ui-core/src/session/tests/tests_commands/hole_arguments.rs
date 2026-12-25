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
