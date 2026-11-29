#![allow(unused_imports, unused_macros)]
use super::*;

/// A refusal must name the parameter and the accepted range (or kind).
pub(crate) fn assert_refusal_names_parameter(error: CadError, key: &str) {
    match error {
        CadError::InvalidInput(message) => {
            assert!(
                message.contains(key),
                "the refusal must name the parameter '{key}': {message}"
            );
        }
        other => panic!("expected an InvalidInput refusal, got {other:?}"),
    }
}
#[test]
pub(crate) fn every_member_has_a_unique_stable_key_and_round_trips() {
    assert_eq!(ToolParameter::ALL.len(), ToolParameter::COUNT);
    let mut keys = std::collections::BTreeSet::new();
    for parameter in ToolParameter::ALL {
        assert!(
            keys.insert(parameter.key()),
            "duplicate key {}",
            parameter.key()
        );
        assert_eq!(
            ToolParameter::from_key(parameter.key()),
            Some(parameter),
            "the key must round-trip"
        );
    }
    assert_eq!(ToolParameter::from_key("nope"), None);
}
#[test]
pub(crate) fn defaults_are_the_documented_values() {
    assert_eq!(
        ToolParameter::PolygonSides.default_value(),
        ToolValue::Number(4.0)
    );
    assert_eq!(
        ToolParameter::FilletRadius.default_value(),
        ToolValue::Number(0.0)
    );
    assert_eq!(
        ToolParameter::ChamferDistanceA.default_value(),
        ToolValue::Number(0.0)
    );
    assert_eq!(
        ToolParameter::ChamferDistanceB.default_value(),
        ToolValue::Number(0.0)
    );
    assert_eq!(
        ToolParameter::AlignScale.default_value(),
        ToolValue::Flag(false)
    );
    assert_eq!(
        ToolParameter::ArrayRows.default_value(),
        ToolValue::Number(1.0)
    );
    assert_eq!(
        ToolParameter::ArrayColumns.default_value(),
        ToolValue::Number(1.0)
    );
    assert_eq!(
        ToolParameter::ArrayRowSpacing.default_value(),
        ToolValue::Number(0.0)
    );
    assert_eq!(
        ToolParameter::ArrayColumnSpacing.default_value(),
        ToolValue::Number(0.0)
    );
    assert_eq!(
        ToolParameter::ArrayItems.default_value(),
        ToolValue::Number(1.0)
    );
    assert_eq!(
        ToolParameter::ArrayFillAngle.default_value(),
        ToolValue::Number(360.0)
    );
    assert_eq!(
        ToolParameter::ArrayRotateItems.default_value(),
        ToolValue::Flag(false)
    );

    // The store starts at exactly those defaults.
    let store = ToolParameterStore::defaults();
    for parameter in ToolParameter::ALL {
        assert_eq!(store.get(parameter), parameter.default_value());
    }
}
#[test]
pub(crate) fn polygon_sides_accepts_the_integer_range_and_refuses_fractional_or_out_of_range() {
    for accepted in [3.0, 4.0, 1024.0] {
        ToolParameter::PolygonSides
            .validate(ToolValue::Number(accepted))
            .unwrap_or_else(|error| panic!("{accepted} refused: {error}"));
    }
    // Fractional 4.5 is refused, not rounded.
    assert_refusal_names_parameter(
        ToolParameter::PolygonSides
            .validate(ToolValue::Number(4.5))
            .unwrap_err(),
        "polygonSides",
    );
    for refused in [2.0, 0.0, 1025.0, f64::NAN, f64::INFINITY] {
        assert_refusal_names_parameter(
            ToolParameter::PolygonSides
                .validate(ToolValue::Number(refused))
                .unwrap_err(),
            "polygonSides",
        );
    }
    // A Flag for a numeric parameter is a kind mismatch.
    assert_refusal_names_parameter(
        ToolParameter::PolygonSides
            .validate(ToolValue::Flag(true))
            .unwrap_err(),
        "polygonSides",
    );
}
#[test]
pub(crate) fn fillet_radius_and_chamfer_distances_accept_zero_and_positive_finite() {
    for parameter in [
        ToolParameter::FilletRadius,
        ToolParameter::ChamferDistanceA,
        ToolParameter::ChamferDistanceB,
    ] {
        for accepted in [0.0, 0.5, 1e9] {
            parameter
                .validate(ToolValue::Number(accepted))
                .unwrap_or_else(|error| panic!("{accepted} refused: {error}"));
        }
        for refused in [-1e-9, -1.0, f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            assert_refusal_names_parameter(
                parameter.validate(ToolValue::Number(refused)).unwrap_err(),
                parameter.key(),
            );
        }
        assert_refusal_names_parameter(
            parameter.validate(ToolValue::Flag(true)).unwrap_err(),
            parameter.key(),
        );
    }
}
#[test]
pub(crate) fn array_counts_accept_one_and_above_and_refuse_zero_fractional_and_negative() {
    for parameter in [
        ToolParameter::ArrayRows,
        ToolParameter::ArrayColumns,
        ToolParameter::ArrayItems,
    ] {
        for accepted in [1.0, 2.0, 100.0] {
            parameter
                .validate(ToolValue::Number(accepted))
                .unwrap_or_else(|error| panic!("{accepted} refused: {error}"));
        }
        for refused in [0.0, 0.5, -1.0, f64::NAN, f64::INFINITY] {
            assert_refusal_names_parameter(
                parameter.validate(ToolValue::Number(refused)).unwrap_err(),
                parameter.key(),
            );
        }
        assert_refusal_names_parameter(
            parameter.validate(ToolValue::Flag(true)).unwrap_err(),
            parameter.key(),
        );
    }
}
#[test]
pub(crate) fn array_spacing_accepts_any_finite_value_and_refuses_non_finite() {
    for parameter in [
        ToolParameter::ArrayRowSpacing,
        ToolParameter::ArrayColumnSpacing,
    ] {
        // The channel accepts any finite spacing (including negative); the
        // ARRAYRECT command (P4c) is what refuses a negative spacing.
        for accepted in [0.0, 1.5, -2.0] {
            parameter
                .validate(ToolValue::Number(accepted))
                .unwrap_or_else(|error| panic!("{accepted} refused: {error}"));
        }
        for refused in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            assert_refusal_names_parameter(
                parameter.validate(ToolValue::Number(refused)).unwrap_err(),
                parameter.key(),
            );
        }
        assert_refusal_names_parameter(
            parameter.validate(ToolValue::Flag(false)).unwrap_err(),
            parameter.key(),
        );
    }
}
#[test]
pub(crate) fn array_fill_angle_accepts_within_a_turn_including_the_full_circle_and_refuses_zero_and_beyond(
) {
    // The legal range is `0 < |angle| <= 360`: the full-circle default 360 is
    // re-settable (and -360 too), so a user who steps away can return to it.
    for accepted in [90.0, 180.0, 359.0, -90.0, 0.5, 360.0, -360.0] {
        ToolParameter::ArrayFillAngle
            .validate(ToolValue::Number(accepted))
            .unwrap_or_else(|error| panic!("{accepted} refused: {error}"));
    }
    // 0, anything beyond a single turn, and non-finite values are refused
    // (no implicit wrap).
    for refused in [0.0, 360.5, 720.0, -720.0, -360.5, f64::NAN, f64::INFINITY] {
        assert_refusal_names_parameter(
            ToolParameter::ArrayFillAngle
                .validate(ToolValue::Number(refused))
                .unwrap_err(),
            "arrayFillAngle",
        );
    }
    assert_refusal_names_parameter(
        ToolParameter::ArrayFillAngle
            .validate(ToolValue::Flag(true))
            .unwrap_err(),
        "arrayFillAngle",
    );
}
#[test]
pub(crate) fn flags_accept_booleans_and_refuse_numbers() {
    for parameter in [ToolParameter::AlignScale, ToolParameter::ArrayRotateItems] {
        assert!(parameter.validate(ToolValue::Flag(true)).is_ok());
        assert!(parameter.validate(ToolValue::Flag(false)).is_ok());
        assert_refusal_names_parameter(
            parameter.validate(ToolValue::Number(1.0)).unwrap_err(),
            parameter.key(),
        );
    }
}
#[test]
pub(crate) fn the_store_round_trips_a_validated_value_per_slot() {
    let mut store = ToolParameterStore::defaults();
    store.set(ToolParameter::PolygonSides, ToolValue::Number(7.0));
    store.set(ToolParameter::AlignScale, ToolValue::Flag(true));
    assert_eq!(
        store.get(ToolParameter::PolygonSides),
        ToolValue::Number(7.0)
    );
    assert_eq!(store.get(ToolParameter::AlignScale), ToolValue::Flag(true));
    // Untouched slots keep their defaults.
    assert_eq!(
        store.get(ToolParameter::ArrayFillAngle),
        ToolValue::Number(360.0)
    );
}
#[test]
pub(crate) fn hatch_defaults_are_valid_and_documented() {
    assert_eq!(
        ToolParameter::HatchPatternType.default_value(),
        ToolValue::Number(HATCH_PATTERN_TYPE_SOLID)
    );
    assert_eq!(
        ToolParameter::HatchPattern.default_value(),
        ToolValue::Number(1.0),
        "the default predefined pattern is the first table entry (ANSI31)"
    );
    assert_eq!(
        ToolParameter::HatchSpacing.default_value(),
        ToolValue::Number(1.0)
    );
    assert_eq!(
        ToolParameter::HatchAngle.default_value(),
        ToolValue::Number(0.0)
    );
    assert_eq!(
        ToolParameter::HatchDouble.default_value(),
        ToolValue::Flag(false)
    );
    assert_eq!(
        ToolParameter::HatchStyle.default_value(),
        ToolValue::Number(HATCH_STYLE_NORMAL)
    );
    // A default the channel would refuse at commit would make the tool limp
    // into a forced error, so every HATCH default must itself be valid.
    for parameter in [
        ToolParameter::HatchPatternType,
        ToolParameter::HatchPattern,
        ToolParameter::HatchSpacing,
        ToolParameter::HatchAngle,
        ToolParameter::HatchDouble,
        ToolParameter::HatchStyle,
    ] {
        parameter
            .validate(parameter.default_value())
            .unwrap_or_else(|error| panic!("{parameter:?} default refused: {error}"));
    }
    assert_eq!(ToolParameter::HatchDouble.kind(), ToolValueKind::Flag);
    for parameter in [
        ToolParameter::HatchPatternType,
        ToolParameter::HatchPattern,
        ToolParameter::HatchSpacing,
        ToolParameter::HatchAngle,
        ToolParameter::HatchStyle,
    ] {
        assert_eq!(parameter.kind(), ToolValueKind::Number, "{parameter:?}");
    }
}
#[test]
pub(crate) fn hatch_spacing_is_finite_and_strictly_positive() {
    for accepted in [1e-9, 0.5, 1.0, 1e9] {
        ToolParameter::HatchSpacing
            .validate(ToolValue::Number(accepted))
            .unwrap_or_else(|error| panic!("{accepted} refused: {error}"));
    }
    for refused in [0.0, -1e-9, -2.0, f64::NAN, f64::INFINITY] {
        assert_refusal_names_parameter(
            ToolParameter::HatchSpacing
                .validate(ToolValue::Number(refused))
                .unwrap_err(),
            "hatchSpacing",
        );
    }
    assert_refusal_names_parameter(
        ToolParameter::HatchSpacing
            .validate(ToolValue::Flag(true))
            .unwrap_err(),
        "hatchSpacing",
    );
}
#[test]
pub(crate) fn hatch_angle_accepts_any_finite_value_and_refuses_non_finite() {
    for accepted in [0.0, 90.0, -270.0, 1e6] {
        ToolParameter::HatchAngle
            .validate(ToolValue::Number(accepted))
            .unwrap_or_else(|error| panic!("{accepted} refused: {error}"));
    }
    for refused in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert_refusal_names_parameter(
            ToolParameter::HatchAngle
                .validate(ToolValue::Number(refused))
                .unwrap_err(),
            "hatchAngle",
        );
    }
    assert_refusal_names_parameter(
        ToolParameter::HatchAngle
            .validate(ToolValue::Flag(false))
            .unwrap_err(),
        "hatchAngle",
    );
}
#[test]
pub(crate) fn hatch_pattern_type_and_style_are_closed_sets() {
    // Pattern type: 0 solid, 1 user-defined, 2 predefined (the hand-transcribed
    // ANSI31/ANSI32/ANSI37 table), 3 gradient. 4 and anything non-integral are
    // outside the implemented set (custom `76=2` patterns and `.pat` files are
    // NOT IMPLEMENTED).
    for accepted in [
        HATCH_PATTERN_TYPE_SOLID,
        HATCH_PATTERN_TYPE_USER_DEFINED,
        HATCH_PATTERN_TYPE_PREDEFINED,
        HATCH_PATTERN_TYPE_GRADIENT,
    ] {
        ToolParameter::HatchPatternType
            .validate(ToolValue::Number(accepted))
            .unwrap();
    }
    for refused in [4.0, -1.0, 0.5, f64::NAN, f64::INFINITY] {
        let message = match ToolParameter::HatchPatternType
            .validate(ToolValue::Number(refused))
            .unwrap_err()
        {
            CadError::InvalidInput(message) => message,
            other => panic!("expected an InvalidInput refusal, got {other:?}"),
        };
        assert!(message.contains("hatchPatternType"), "{message}");
        assert!(message.contains("user-defined"), "{message}");
        assert!(message.contains("predefined"), "{message}");
    }
    // Style: 0 Normal, 1 Outer, 2 Ignore.
    for accepted in [HATCH_STYLE_NORMAL, HATCH_STYLE_OUTER, HATCH_STYLE_IGNORE] {
        ToolParameter::HatchStyle
            .validate(ToolValue::Number(accepted))
            .unwrap();
    }
    for refused in [3.0, -1.0, 1.5, f64::NAN] {
        let message = match ToolParameter::HatchStyle
            .validate(ToolValue::Number(refused))
            .unwrap_err()
        {
            CadError::InvalidInput(message) => message,
            other => panic!("expected an InvalidInput refusal, got {other:?}"),
        };
        assert!(message.contains("hatchStyle"), "{message}");
        assert!(message.contains("Ignore"), "{message}");
    }
    assert_refusal_names_parameter(
        ToolParameter::HatchStyle
            .validate(ToolValue::Flag(true))
            .unwrap_err(),
        "hatchStyle",
    );
}
