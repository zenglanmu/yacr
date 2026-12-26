//! `DIMCONSTRAINT` argument parsing (length and angular driving dimensions).
//!
//! Local syntax only: the Rust router owns selection/solve semantics.

use crate::session::constraint_arguments::{
    parse_dimconstraint_argument, parse_geomconstraint_kind,
};
use cad_app::{SketchConstraint, SketchDimensionKind};

#[test]
fn dimconstraint_accepts_a_length_with_or_without_the_keyword() {
    for text in ["1", "12.5", " 80 ", "0.25", "LENGTH 12.5", "len 3"] {
        let (kind, value) = parse_dimconstraint_argument(text).expect(text);
        assert_eq!(kind, SketchDimensionKind::Length, "{text:?}");
        assert!(value > 0.0, "{text:?}");
    }
    assert_eq!(
        parse_dimconstraint_argument("12.5"),
        Ok((SketchDimensionKind::Length, 12.5))
    );
}

#[test]
fn dimconstraint_accepts_radial_and_diameter_dimensions() {
    for (text, kind, value) in [
        ("RADIUS 5", SketchDimensionKind::Radius, 5.0),
        ("rad 2.5", SketchDimensionKind::Radius, 2.5),
        ("DIAMETER 10", SketchDimensionKind::Diameter, 10.0),
        ("dia 4", SketchDimensionKind::Diameter, 4.0),
    ] {
        assert_eq!(
            parse_dimconstraint_argument(text),
            Ok((kind, value)),
            "{text}"
        );
    }
}

#[test]
fn dimconstraint_accepts_axis_and_coordinate_dimensions() {
    for (text, kind, value) in [
        ("HDIST 9", SketchDimensionKind::HorizontalDistance, 9.0),
        (
            "horizontal_distance 4.5",
            SketchDimensionKind::HorizontalDistance,
            4.5,
        ),
        ("VDIST 6", SketchDimensionKind::VerticalDistance, 6.0),
        ("COORDX -4", SketchDimensionKind::CoordinateX, -4.0),
        ("xcoord 2.5", SketchDimensionKind::CoordinateX, 2.5),
        ("COORDY 7", SketchDimensionKind::CoordinateY, 7.0),
        ("COORDXEND 30", SketchDimensionKind::CoordinateXEnd, 30.0),
        ("YEND -5", SketchDimensionKind::CoordinateYEnd, -5.0),
        (
            "COORDXPOINT 42",
            SketchDimensionKind::CoordinateXPoint,
            42.0,
        ),
        ("YPCOORD -8", SketchDimensionKind::CoordinateYPoint, -8.0),
    ] {
        assert_eq!(
            parse_dimconstraint_argument(text),
            Ok((kind, value)),
            "{text}"
        );
    }
}

#[test]
fn dimconstraint_accepts_an_angular_dimension_in_degrees() {
    for text in ["ANGULAR 45", "angle 90", "Angular 0.5", "ANGULAR 179.9"] {
        let (kind, value) = parse_dimconstraint_argument(text).expect(text);
        assert_eq!(kind, SketchDimensionKind::Angular, "{text:?}");
        assert!(value > 0.0 && value < 180.0, "{text:?}");
    }
    assert_eq!(
        parse_dimconstraint_argument("ANGULAR 45"),
        Ok((SketchDimensionKind::Angular, 45.0))
    );
}

#[test]
fn dimconstraint_accepts_aligned_and_distance_spellings() {
    for text in [
        "ALIGNED 12.5",
        "aligned 2",
        "ALIGN 7",
        "DISTANCE 9.25",
        "distance 3",
        "DIST 1.5",
    ] {
        let (kind, value) = parse_dimconstraint_argument(text).expect(text);
        assert_eq!(kind, SketchDimensionKind::Distance, "{text:?}");
        assert!(value > 0.0, "{text:?}");
    }
    assert_eq!(
        parse_dimconstraint_argument("ALIGNED 12.5"),
        Ok((SketchDimensionKind::Distance, 12.5))
    );
    assert_eq!(
        parse_dimconstraint_argument("DISTANCE 9.25"),
        Ok((SketchDimensionKind::Distance, 9.25))
    );
}

#[test]
fn dimconstraint_refuses_a_malformed_aligned_or_distance_value() {
    for text in [
        "ALIGNED",
        "DISTANCE",
        "ALIGNED 0",
        "DISTANCE -1",
        "DISTANCE NaN",
        "DIST inf",
    ] {
        let error = parse_dimconstraint_argument(text).expect_err(text);
        assert!(error.starts_with("constraint."), "{text:?}: {error}");
    }
}

#[test]
fn geomconstraint_accepts_concentric_case_insensitively() {
    for text in ["CONCENTRIC", "concentric", "Concentric", "CONC", "conc"] {
        assert_eq!(
            parse_geomconstraint_kind(text),
            Ok(SketchConstraint::Concentric),
            "{text:?}"
        );
    }
}

#[test]
fn geomconstraint_accepts_tangent_case_insensitively() {
    for text in ["TANGENT", "tangent", "Tangent", "TAN", "tan"] {
        assert_eq!(
            parse_geomconstraint_kind(text),
            Ok(SketchConstraint::Tangent),
            "{text:?}"
        );
    }
}

#[test]
fn geomconstraint_accepts_midpoint_and_symmetric_case_insensitively() {
    for text in ["MIDPOINT", "midpoint", "Midpoint", "MID", "mid"] {
        assert_eq!(
            parse_geomconstraint_kind(text),
            Ok(SketchConstraint::Midpoint),
            "{text:?}"
        );
    }
    for text in ["SYMMETRIC", "symmetric", "Symmetric", "SYM", "sym"] {
        assert_eq!(
            parse_geomconstraint_kind(text),
            Ok(SketchConstraint::Symmetric),
            "{text:?}"
        );
    }
}

#[test]
fn geomconstraint_accepts_fix_case_insensitively() {
    for text in ["FIX", "fix", "Fix", "FIXED", "fixed"] {
        assert_eq!(
            parse_geomconstraint_kind(text),
            Ok(SketchConstraint::Fix),
            "{text:?}"
        );
    }
}

#[test]
fn geomconstraint_accepts_pierce_case_insensitively() {
    for text in ["PIERCE", "pierce", "Pierce", " pierce "] {
        assert_eq!(
            parse_geomconstraint_kind(text),
            Ok(SketchConstraint::Pierce),
            "{text:?}"
        );
    }
}

#[test]
fn geomconstraint_refuses_an_unknown_kind_by_name() {
    for text in [
        "",
        "  ",
        "FIX 10",
        "PIERCE 2",
        "PIERCE X",
        "COLLINEAR",
        "TANGENT 2",
        "MIDPOINT 2",
        "SYMMETRIC 2",
    ] {
        let error = parse_geomconstraint_kind(text).expect_err(text);
        assert!(
            error.starts_with("constraint.unknown_kind"),
            "{text:?}: {error}"
        );
    }
}

#[test]
fn dimconstraint_refuses_missing_zero_negative_reflex_and_non_numeric_values() {
    for text in [
        "", "   ", "0", "-1", "12,5", "abc", "1 2", "LENGTH", "ANGULAR",
    ] {
        let error = parse_dimconstraint_argument(text).expect_err(text);
        assert!(error.starts_with("constraint."), "{text:?}: {error}");
    }
    for text in [
        "ANGULAR 0",
        "ANGULAR 180",
        "ANGULAR 200",
        "ANGULAR -45",
        "ANGULAR NaN",
    ] {
        let error = parse_dimconstraint_argument(text).expect_err(text);
        assert!(
            error.starts_with("constraint.angle_invalid"),
            "{text:?}: {error}"
        );
    }
    assert!(parse_dimconstraint_argument("NaN").is_err());
    assert!(parse_dimconstraint_argument("inf").is_err());
}
