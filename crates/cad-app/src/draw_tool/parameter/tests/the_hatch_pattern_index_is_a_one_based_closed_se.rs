#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn the_hatch_pattern_index_is_a_one_based_closed_set_of_the_implemented_table() {
    let count = cad_domain::hatch::predefined_patterns().len();
    assert_eq!(count, 3, "ANSI31, ANSI32 and ANSI37 are implemented");
    for index in 1..=count {
        ToolParameter::HatchPattern
            .validate(ToolValue::Number(index as f64))
            .unwrap_or_else(|error| panic!("index {index} refused: {error}"));
        // The accepted index really resolves, and it is 1-based.
        assert_eq!(
            cad_domain::hatch::predefined_pattern_by_index(index).map(|pattern| pattern.name),
            Some(cad_domain::hatch::predefined_patterns()[index - 1].name),
            "index {index} is 1-based"
        );
    }
    // 0 (an off-by-one), anything past the table, a fraction and non-finite
    // values are refused by name: never clamped onto the nearest pattern.
    for refused in [0.0, -1.0, (count + 1) as f64, 1.5, f64::NAN, f64::INFINITY] {
        let message = match ToolParameter::HatchPattern
            .validate(ToolValue::Number(refused))
            .unwrap_err()
        {
            CadError::InvalidInput(message) => message,
            other => panic!("expected an InvalidInput refusal, got {other:?}"),
        };
        assert!(message.contains("hatchPattern"), "{message}");
        assert!(message.contains("ANSI31"), "{message}");
    }
    assert_refusal_names_parameter(
        ToolParameter::HatchPattern
            .validate(ToolValue::Flag(true))
            .unwrap_err(),
        "hatchPattern",
    );
    // The member joined the frozen vocabulary with its own stable key.
    assert_eq!(ToolParameter::HatchPattern.key(), "hatchPattern");
    assert_eq!(
        ToolParameter::from_key("hatchPattern"),
        Some(ToolParameter::HatchPattern)
    );
}
#[test]
pub(crate) fn hatch_gradient_defaults_are_valid_and_visually_distinct() {
    // The four gradient parameters joined the frozen vocabulary with their own
    // stable keys, appended after the existing members so the slot order of the
    // pre-existing parameters does not move.
    for (parameter, key, index) in [
        (ToolParameter::HatchGradientKind, "hatchGradientKind", 19),
        (ToolParameter::HatchGradientAngle, "hatchGradientAngle", 20),
        (
            ToolParameter::HatchGradientColorA,
            "hatchGradientColorA",
            21,
        ),
        (
            ToolParameter::HatchGradientColorB,
            "hatchGradientColorB",
            22,
        ),
    ] {
        assert_eq!(parameter.key(), key);
        assert_eq!(ToolParameter::from_key(key), Some(parameter));
        assert_eq!(parameter.index(), index, "{key} slot");
        assert_eq!(parameter.kind(), ToolValueKind::Number, "{key}");
        // A default the channel would refuse at commit would make the tool limp
        // into a forced error, so every gradient default must itself be valid.
        parameter
            .validate(parameter.default_value())
            .unwrap_or_else(|error| panic!("{key} default refused: {error}"));
    }
    assert_eq!(
        ToolParameter::HatchGradientKind.default_value(),
        ToolValue::Number(HATCH_GRADIENT_LINEAR)
    );
    assert_eq!(
        ToolParameter::HatchGradientAngle.default_value(),
        ToolValue::Number(0.0)
    );
    assert_eq!(
        ToolParameter::HatchGradientColorA.default_value(),
        ToolValue::Number(1.0),
        "the start stop defaults to ACI 1 (red)"
    );
    assert_eq!(
        ToolParameter::HatchGradientColorB.default_value(),
        ToolValue::Number(5.0),
        "the end stop defaults to ACI 5 (blue)"
    );
    // The two defaults are real palette colours (ACI 0 is the ByBlock
    // placeholder with no sRGB triple at all) and they differ from each other.
    let rgb = |parameter: ToolParameter| {
        let ToolValue::Number(index) = parameter.default_value() else {
            panic!("{parameter:?} default is not a number");
        };
        crate::property_value::rgb_for_aci(index as u16)
            .unwrap_or_else(|| panic!("{parameter:?} default ACI {index} has no colour"))
    };
    assert_ne!(
        rgb(ToolParameter::HatchGradientColorA),
        rgb(ToolParameter::HatchGradientColorB),
        "the default stops must be visually distinct"
    );
    assert_eq!(rgb(ToolParameter::HatchGradientColorA), [255, 0, 0]);
    assert_eq!(rgb(ToolParameter::HatchGradientColorB), [0, 0, 255]);
}
#[test]
pub(crate) fn hatch_gradient_kind_is_a_closed_set_of_linear_and_spherical() {
    for accepted in [HATCH_GRADIENT_LINEAR, HATCH_GRADIENT_SPHERICAL] {
        ToolParameter::HatchGradientKind
            .validate(ToolValue::Number(accepted))
            .unwrap_or_else(|error| panic!("kind {accepted} refused: {error}"));
    }
    // 2 is `CYLINDER`-adjacent territory and is not offered at all: the domain
    // bakes `CYLINDER` as spherical, so a second spelling would be a second name
    // for one behaviour.
    for refused in [2.0, -1.0, 0.5, f64::NAN, f64::INFINITY] {
        let message = match ToolParameter::HatchGradientKind
            .validate(ToolValue::Number(refused))
            .unwrap_err()
        {
            CadError::InvalidInput(message) => message,
            other => panic!("expected an InvalidInput refusal, got {other:?}"),
        };
        assert!(message.contains("hatchGradientKind"), "{message}");
        assert!(message.contains("Linear"), "{message}");
        assert!(message.contains("Spherical"), "{message}");
    }
    assert_refusal_names_parameter(
        ToolParameter::HatchGradientKind
            .validate(ToolValue::Flag(true))
            .unwrap_err(),
        "hatchGradientKind",
    );
}
#[test]
pub(crate) fn hatch_gradient_angle_accepts_any_finite_degrees_value() {
    // Degrees on the channel (like `hatchAngle`), no implicit wrap; the command
    // converts exactly once with `.to_radians()`.
    for accepted in [0.0, 30.0, 90.0, -270.0, 1e6] {
        ToolParameter::HatchGradientAngle
            .validate(ToolValue::Number(accepted))
            .unwrap_or_else(|error| panic!("{accepted} refused: {error}"));
    }
    for refused in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert_refusal_names_parameter(
            ToolParameter::HatchGradientAngle
                .validate(ToolValue::Number(refused))
                .unwrap_err(),
            "hatchGradientAngle",
        );
    }
    assert_refusal_names_parameter(
        ToolParameter::HatchGradientAngle
            .validate(ToolValue::Flag(false))
            .unwrap_err(),
        "hatchGradientAngle",
    );
}
#[test]
pub(crate) fn hatch_gradient_colours_are_integer_aci_indices_in_range() {
    for parameter in [
        ToolParameter::HatchGradientColorA,
        ToolParameter::HatchGradientColorB,
    ] {
        for accepted in [0.0, 1.0, 7.0, 255.0] {
            parameter
                .validate(ToolValue::Number(accepted))
                .unwrap_or_else(|error| panic!("{accepted} refused: {error}"));
        }
        // Out of the ACI domain, fractional (never truncated to an index) and
        // non-finite values are refused by name.
        for refused in [256.0, -1.0, 1.5, f64::NAN, f64::INFINITY] {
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
pub(crate) fn text_rotation_and_mtext_attachment_are_appended_after_the_gradient_members() {
    // Both joined the frozen vocabulary **after** every pre-existing member, so no
    // earlier slot moved.
    for (parameter, key, index) in [
        (ToolParameter::TextRotation, "textRotation", 23),
        (ToolParameter::MTextAttachment, "mtextAttachment", 24),
    ] {
        assert_eq!(parameter.key(), key);
        assert_eq!(ToolParameter::from_key(key), Some(parameter));
        assert_eq!(parameter.index(), index, "{key} slot");
        assert_eq!(parameter.kind(), ToolValueKind::Number, "{key}");
        // A default the channel would refuse at commit would make the tool limp
        // into a forced error, so each default must itself be valid.
        parameter
            .validate(parameter.default_value())
            .unwrap_or_else(|error| panic!("{key} default refused: {error}"));
    }
    // 63 once the typed dimensions, REVOLVE's axis/angle, EXPLODEASSEMBLY's
    // distance, WELDSYMBOL's kind/length/angle, DATUMPLANE/DATUMAXIS's
    // axis/offset pairs, DRAFTCHECK's axis/minimum, THICKEN's distance,
    // SWEEP's total twist, SWEEP's twist law and CIRCLE's side count were
    // appended.
    // 70 once the five transient dynamic-input lock keys (`dynLockX`,
    // `dynLockY`, `dynLockDistance`, `dynLockAngle`, `dynLockClear`) were
    // appended last: they ride this one channel and are intercepted by the
    // session before the retained parameter store. 71 once EXTRUDE/EXTRUDECUT's
    // `extrudeSymmetric` mid-plane flag was appended after them.
    assert_eq!(ToolParameter::COUNT, 71);
    assert_eq!(ToolParameter::ALL.len(), 71);
    assert_eq!(
        ToolParameter::TextRotation.default_value(),
        ToolValue::Number(TEXT_DEFAULT_ROTATION_DEGREES)
    );
    assert_eq!(TEXT_DEFAULT_ROTATION_DEGREES, 0.0);
    assert_eq!(
        ToolParameter::MTextAttachment.default_value(),
        ToolValue::Number(MTEXT_ATTACHMENT_TOP_LEFT)
    );
    assert_eq!(
        MTEXT_ATTACHMENT_TOP_LEFT, 1.0,
        "AutoCAD's MTEXT default attachment is top-left"
    );
}
#[test]
pub(crate) fn text_rotation_accepts_any_finite_degrees_value_and_never_wraps() {
    // Degrees on the channel (like `hatchAngle`); no implicit wrap, so a negative
    // angle stays negative and creation stores exactly `.to_radians()` of it.
    for accepted in [0.0, 30.0, -30.0, 90.0, 360.0, -720.0, 1e6] {
        ToolParameter::TextRotation
            .validate(ToolValue::Number(accepted))
            .unwrap_or_else(|error| panic!("{accepted} refused: {error}"));
    }
    for refused in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert_refusal_names_parameter(
            ToolParameter::TextRotation
                .validate(ToolValue::Number(refused))
                .unwrap_err(),
            "textRotation",
        );
    }
    assert_refusal_names_parameter(
        ToolParameter::TextRotation
            .validate(ToolValue::Flag(false))
            .unwrap_err(),
        "textRotation",
    );
}
#[test]
pub(crate) fn mtext_attachment_is_the_closed_integer_set_one_to_nine() {
    for accepted in 1..=9 {
        ToolParameter::MTextAttachment
            .validate(ToolValue::Number(f64::from(accepted)))
            .unwrap_or_else(|error| panic!("{accepted} refused: {error}"));
    }
    // Out of the set, fractional (never rounded onto a neighbouring cell) and
    // non-finite values are refused by name.
    for refused in [0.0, 10.0, -1.0, 1.5, f64::NAN, f64::INFINITY] {
        let error = ToolParameter::MTextAttachment
            .validate(ToolValue::Number(refused))
            .unwrap_err();
        assert_refusal_names_parameter(error, "mtextAttachment");
    }
    // The refusal states the documented closed set.
    match ToolParameter::MTextAttachment
        .validate(ToolValue::Number(10.0))
        .unwrap_err()
    {
        CadError::InvalidInput(message) => {
            assert!(message.contains("between 1 and 9"), "{message}");
        }
        other => panic!("expected an InvalidInput refusal, got {other:?}"),
    }
    assert_refusal_names_parameter(
        ToolParameter::MTextAttachment
            .validate(ToolValue::Flag(true))
            .unwrap_err(),
        "mtextAttachment",
    );
}
#[test]
pub(crate) fn dim_rotation_is_any_finite_degrees_value_and_never_wraps() {
    // DIMROTATED's angle is a session parameter in degrees (AutoCAD's prompt
    // unit) and is converted to radians exactly once by the host. A negative
    // angle is a legal rotation the other way; no normalisation is applied.
    for accepted in [0.0, 30.0, 90.0, 180.0, -30.0, 390.0, 1e6] {
        ToolParameter::DimRotation
            .validate(ToolValue::Number(accepted))
            .unwrap_or_else(|error| panic!("{accepted} refused: {error}"));
    }
    for refused in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert_refusal_names_parameter(
            ToolParameter::DimRotation
                .validate(ToolValue::Number(refused))
                .unwrap_err(),
            "dimRotation",
        );
    }
    assert_refusal_names_parameter(
        ToolParameter::DimRotation
            .validate(ToolValue::Flag(false))
            .unwrap_err(),
        "dimRotation",
    );
    // The default is AutoCAD's `<0>` and the member is appended after every
    // pre-existing slot, so no earlier index moved.
    assert_eq!(
        ToolParameter::DimRotation.default_value(),
        ToolValue::Number(0.0)
    );
    assert_eq!(ToolParameter::DimRotation.index(), 29);
    assert_eq!(
        ToolParameter::from_key("dimRotation"),
        Some(ToolParameter::DimRotation)
    );
}
#[test]
pub(crate) fn polyline_width_is_a_finite_non_negative_number_appended_last() {
    // PLINE's width joined the frozen vocabulary last, so no earlier slot moved.
    assert_eq!(ToolParameter::PolylineWidth.key(), "polylineWidth");
    assert_eq!(
        ToolParameter::from_key("polylineWidth"),
        Some(ToolParameter::PolylineWidth)
    );
    assert_eq!(ToolParameter::PolylineWidth.index(), 34);
    assert_eq!(ToolParameter::PolylineWidth.kind(), ToolValueKind::Number);
    assert_eq!(
        ToolParameter::PolylineWidth.default_value(),
        ToolValue::Number(0.0)
    );
    // The hairline default and a real stroke are both accepted...
    for accepted in [0.0, 0.25, 1.5, 1e6] {
        ToolParameter::PolylineWidth
            .validate(ToolValue::Number(accepted))
            .unwrap_or_else(|error| panic!("{accepted} refused: {error}"));
    }
    // ...while a negative, non-finite or wrong-kind value is refused by name.
    for refused in [-1.0, f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert_refusal_names_parameter(
            ToolParameter::PolylineWidth
                .validate(ToolValue::Number(refused))
                .unwrap_err(),
            "polylineWidth",
        );
    }
    assert_refusal_names_parameter(
        ToolParameter::PolylineWidth
            .validate(ToolValue::Flag(true))
            .unwrap_err(),
        "polylineWidth",
    );
}
