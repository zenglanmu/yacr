//! `.ymodel` minor 123/126: the sparse `cad:Dimension.style.text_format`
//! snapshot round-trips, is omitted at the pinned default, and is strictly
//! decoded (the minor-126 `tolerance_vertical`/`fraction_format` keys are
//! sparse inside it and absent keys default to DIMTOLJ 1 / DIMFRAC 0).

#![allow(unused_imports, unused_macros)]
use super::*;

use crate::dimension::DimensionTextFormat;

fn dimension_with(style: crate::DimensionStyleValues) -> SemanticGeometry {
    let definition = DimensionDefinition {
        kind: DimensionKind::Linear { rotation: 0.0 },
        points: DimensionPoints::Linear {
            first: p(0.0, 0.0, 0.0),
            second: p(10.0, 0.0, 0.0),
            dimension_line: p(5.0, -5.0, 0.0),
        },
        text_middle: p(0.0, 0.0, 0.0),
        text_rotation: 0.0,
        normal: p(0.0, 0.0, 1.0),
    };
    SemanticGeometry::Dimension(Box::new(
        DimensionGeometry::synthesized(definition, "Standard".to_string(), style, None)
            .expect("synthesized"),
    ))
}

#[test]
fn dimension_text_format_snapshot_round_trips_through_the_payload() {
    let mut style = dimension_style_sample();
    style.text_format = DimensionTextFormat {
        text_fraction_scale: 0.5,
        display_alternate_units: true,
        alt_unit_format: 2,
        alt_decimals: 4,
        alt_multiplier: 25.4,
        alt_round: 0.25,
        alt_post: " mm".to_string(),
        alt_zero_suppression: 8,
        tolerance_generate: true,
        tolerance_limits: false,
        tolerance_decimals: 3,
        tolerance_upper: 0.05,
        tolerance_lower: 0.02,
        tolerance_zero_suppression: 4,
        alt_tolerance_decimals: 2,
        alt_tolerance_zero_suppression: 12,
        angular_unit_format: 1,
        angular_decimals: 2,
        angular_zero_suppression: 3,
        tolerance_vertical: 0,
        fraction_format: 2,
    };
    let geometry = dimension_with(style.clone());
    let encoded = encode(&geometry);
    let payload = encoded["style"]["text_format"]
        .as_object()
        .expect("the non-default text_format object is written");
    assert_eq!(
        payload.get("tolerance_upper").and_then(Value::as_f64),
        Some(0.05)
    );
    assert_eq!(
        payload.get("tolerance_vertical").and_then(Value::as_i64),
        Some(0),
        "the non-default DIMTOLJ key is written (minor 126)"
    );
    assert_eq!(
        payload.get("fraction_format").and_then(Value::as_i64),
        Some(2),
        "the non-default DIMFRAC key is written (minor 126)"
    );
    let decoded = decode(&encoded).expect("the text_format payload decodes");
    let SemanticGeometry::Dimension(dimension) = decoded else {
        panic!("expected a dimension");
    };
    assert_eq!(dimension.style().text_format, style.text_format);

    // The fixed point (keys, JSON text and decoded equality).
    assert_round_trips(&geometry);
}

#[test]
fn a_default_text_format_writes_no_key_and_an_absent_key_decodes_to_default() {
    let geometry = dimension_with(dimension_style_sample());
    let encoded = encode(&geometry);
    assert!(
        encoded["style"].get("text_format").is_none(),
        "a default text-format snapshot is omitted so ordinary documents keep their minor"
    );
    let decoded = decode(&encoded).expect("decode without the key");
    let SemanticGeometry::Dimension(dimension) = decoded else {
        panic!("expected a dimension");
    };
    assert_eq!(
        dimension.style().text_format,
        DimensionTextFormat::default(),
        "an absent key decodes to the pinned metric default"
    );
}

#[test]
fn a_present_text_format_object_is_strictly_decoded() {
    let mut style = dimension_style_sample();
    style.text_format.tolerance_generate = true;
    style.text_format.tolerance_upper = 0.05;
    let geometry = dimension_with(style);
    let mut encoded = encode(&geometry);
    // A missing field inside a present text_format object is refused.
    encoded["style"]["text_format"]
        .as_object_mut()
        .expect("text_format object")
        .remove("tolerance_upper");
    let error = decode(&encoded).expect_err("a partial text_format object is refused");
    assert!(
        format!("{error}").contains("tolerance_upper"),
        "the refusal names the missing field: {error}"
    );

    // An unknown field is refused too (the object is closed).
    let mut style = dimension_style_sample();
    style.text_format.tolerance_generate = true;
    style.text_format.tolerance_upper = 0.05;
    let geometry = dimension_with(style);
    let mut encoded = encode(&geometry);
    encoded["style"]["text_format"]
        .as_object_mut()
        .expect("text_format object")
        .insert("bogus".to_string(), Value::Bool(true));
    let error = decode(&encoded).expect_err("an unknown text_format field is refused");
    assert!(
        format!("{error}").contains("bogus"),
        "the refusal names the unknown field: {error}"
    );
}

#[test]
fn the_layout_keys_are_sparse_inside_text_format() {
    // Only a non-default tolerance_vertical/fraction_format adds its key; a
    // pre-126 text-format object keeps its exact keys and decodes with the
    // pinned defaults.
    let mut style = dimension_style_sample();
    style.text_format.tolerance_generate = true;
    style.text_format.tolerance_upper = 0.05;
    let geometry = dimension_with(style.clone());
    let encoded = encode(&geometry);
    let object = encoded["style"]["text_format"]
        .as_object()
        .expect("text_format object");
    assert!(!object.contains_key("tolerance_vertical"));
    assert!(!object.contains_key("fraction_format"));
    let decoded = decode(&encoded).expect("decode the pre-126 text-format object");
    let SemanticGeometry::Dimension(dimension) = decoded else {
        panic!("expected a dimension");
    };
    assert_eq!(dimension.style().text_format, style.text_format);

    // A hand-written minor-123 object with only the old fields decodes to the
    // DIMTOLJ 1 / DIMFRAC 0 defaults.
    let mut legacy = encoded.clone();
    legacy["style"]["text_format"]
        .as_object_mut()
        .expect("text_format object")
        .remove("tolerance_vertical");
    legacy["style"]["text_format"]
        .as_object_mut()
        .expect("text_format object")
        .remove("fraction_format");
    let decoded = decode(&legacy).expect("decode an older text-format object");
    let SemanticGeometry::Dimension(dimension) = decoded else {
        panic!("expected a dimension");
    };
    assert_eq!(dimension.style().text_format.tolerance_vertical, 1);
    assert_eq!(dimension.style().text_format.fraction_format, 0);

    // Each new key alone is written.
    for (key, value) in [("tolerance_vertical", 0_i16), ("fraction_format", 2_i16)] {
        let mut style = dimension_style_sample();
        if key == "tolerance_vertical" {
            style.text_format.tolerance_vertical = value;
        } else {
            style.text_format.fraction_format = value;
        }
        let geometry = dimension_with(style);
        let encoded = encode(&geometry);
        let object = encoded["style"]["text_format"]
            .as_object()
            .expect("text_format object");
        assert_eq!(object.get(key).and_then(Value::as_i64), Some(value as i64));
        assert_round_trips(&geometry);
    }

    // A present non-integer layout key is refused instead of defaulted.
    let mut style = dimension_style_sample();
    style.text_format.tolerance_vertical = 0;
    let geometry = dimension_with(style);
    let mut encoded = encode(&geometry);
    encoded["style"]["text_format"]
        .as_object_mut()
        .expect("text_format object")
        .insert("tolerance_vertical".to_string(), Value::String("x".into()));
    let error = decode(&encoded).expect_err("a non-integer tolerance_vertical is refused");
    assert!(
        format!("{error}").contains("tolerance_vertical"),
        "the refusal names the field: {error}"
    );
}
