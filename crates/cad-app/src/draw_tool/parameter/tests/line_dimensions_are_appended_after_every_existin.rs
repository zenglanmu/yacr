#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn line_dimensions_are_appended_after_every_existing_member() {
    for (parameter, key, index) in [
        (ToolParameter::LineLength, "lineLength", 36),
        (ToolParameter::LineAngle, "lineAngle", 37),
        (ToolParameter::RectWidth, "rectWidth", 38),
        (ToolParameter::RectHeight, "rectHeight", 39),
        (ToolParameter::CircleRadius, "circleRadius", 40),
        (ToolParameter::RotateAngle, "rotateAngle", 41),
        (ToolParameter::MoveDistance, "moveDistance", 42),
        (ToolParameter::ScaleFactor, "scaleFactor", 43),
        (ToolParameter::OffsetDistance, "offsetDistance", 44),
        (ToolParameter::PressPullDistance, "pressPullDistance", 45),
        (ToolParameter::ExtrudeDistance, "extrudeDistance", 46),
    ] {
        assert_eq!(parameter.key(), key);
        assert_eq!(ToolParameter::from_key(key), Some(parameter));
        assert_eq!(parameter.index(), index, "{key} slot");
        assert_eq!(parameter.kind(), ToolValueKind::Number, "{key}");
        assert_eq!(
            parameter.default_value(),
            ToolValue::Number(0.0),
            "{key} default"
        );
        parameter
            .validate(parameter.default_value())
            .unwrap_or_else(|error| panic!("{key} default refused: {error}"));
    }
    // Length: `0` is the unset sentinel, a positive value is a real distance.
    assert!(ToolParameter::LineLength
        .validate(ToolValue::Number(0.0))
        .is_ok());
    assert!(ToolParameter::LineLength
        .validate(ToolValue::Number(2.5))
        .is_ok());
    for refused in [-1.0, f64::NAN, f64::INFINITY] {
        assert_refusal_names_parameter(
            ToolParameter::LineLength
                .validate(ToolValue::Number(refused))
                .unwrap_err(),
            "lineLength",
        );
    }
    // Angle: any finite degrees value, no implicit wrap.
    assert!(ToolParameter::LineAngle
        .validate(ToolValue::Number(-30.0))
        .is_ok());
    assert!(ToolParameter::LineAngle
        .validate(ToolValue::Number(0.0))
        .is_ok());
    for refused in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert_refusal_names_parameter(
            ToolParameter::LineAngle
                .validate(ToolValue::Number(refused))
                .unwrap_err(),
            "lineAngle",
        );
    }
    // CIRCLE radius and the move/scale/offset magnitudes keep the non-negative
    // rule.
    for parameter in [
        ToolParameter::CircleRadius,
        ToolParameter::MoveDistance,
        ToolParameter::ScaleFactor,
        ToolParameter::OffsetDistance,
    ] {
        assert!(parameter.validate(ToolValue::Number(0.0)).is_ok());
        assert!(parameter.validate(ToolValue::Number(4.5)).is_ok());
        for refused in [-1.0, f64::NAN, f64::INFINITY] {
            assert_refusal_names_parameter(
                parameter.validate(ToolValue::Number(refused)).unwrap_err(),
                parameter.key(),
            );
        }
    }
    // RECTANG extents are signed: a negative value is the documented
    // opposite-direction form, while NaN/infinity are still refused.
    for parameter in [ToolParameter::RectWidth, ToolParameter::RectHeight] {
        for accepted in [0.0, 4.5, -4.5] {
            assert!(
                parameter.validate(ToolValue::Number(accepted)).is_ok(),
                "{} must accept {accepted}",
                parameter.key()
            );
        }
        for refused in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            assert_refusal_names_parameter(
                parameter.validate(ToolValue::Number(refused)).unwrap_err(),
                parameter.key(),
            );
        }
    }
    // CIRCLE's side count: 0 (analytic) or an integer 3..=1024.
    for accepted in [0.0, 3.0, 24.0, 1024.0] {
        assert!(ToolParameter::CircleSides
            .validate(ToolValue::Number(accepted))
            .is_ok());
    }
    for refused in [-1.0, 1.0, 2.0, 1025.0, 3.5, f64::NAN] {
        assert_refusal_names_parameter(
            ToolParameter::CircleSides
                .validate(ToolValue::Number(refused))
                .unwrap_err(),
            ToolParameter::CircleSides.key(),
        );
    }
    // EXTRUDE/EXTRUDECUT's mid-plane flag: appended last, `0` one side or `1`
    // both sides. Fractions, negatives, out-of-set codes and non-numbers are
    // refused by name, never folded.
    assert_eq!(ToolParameter::ExtrudeSymmetric.key(), "extrudeSymmetric");
    assert_eq!(
        ToolParameter::from_key("extrudeSymmetric"),
        Some(ToolParameter::ExtrudeSymmetric)
    );
    assert_eq!(ToolParameter::ExtrudeSymmetric.index(), 70);
    assert_eq!(
        ToolParameter::ExtrudeSymmetric.kind(),
        ToolValueKind::Number
    );
    assert_eq!(
        ToolParameter::ExtrudeSymmetric.default_value(),
        ToolValue::Number(0.0)
    );
    for accepted in [0.0, 1.0] {
        ToolParameter::ExtrudeSymmetric
            .validate(ToolValue::Number(accepted))
            .unwrap_or_else(|error| panic!("extrudeSymmetric={accepted} refused: {error}"));
    }
    for refused in [-1.0, 0.5, 2.0, f64::NAN, f64::INFINITY] {
        assert_refusal_names_parameter(
            ToolParameter::ExtrudeSymmetric
                .validate(ToolValue::Number(refused))
                .unwrap_err(),
            "extrudeSymmetric",
        );
    }
    assert_refusal_names_parameter(
        ToolParameter::ExtrudeSymmetric
            .validate(ToolValue::Flag(true))
            .unwrap_err(),
        "extrudeSymmetric",
    );
}
