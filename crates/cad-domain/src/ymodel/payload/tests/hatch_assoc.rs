//! Minor-64 `cad:Hatch.assoc` codec and model validation.
//!
//! The record is optional: an associative hatch writes `assoc.paths` and round
//! trips; a non-associative hatch omits the key entirely (the pre-64 field set).
//! The decoder is strict about present values: bad loop indices, empty or
//! duplicate boundary lists, non-entity identifiers and unknown keys are refused.

#![allow(unused_imports, unused_macros)]
use super::*;

use crate::{EntityId, HatchAssocPath, HatchAssociativity, HatchLoop, HatchLoopFlags};

fn square_loop() -> HatchLoop {
    HatchLoop::new(
        vec![[0.0, 0.0], [4.0, 0.0], [4.0, 4.0], [0.0, 4.0]],
        vec![0.0; 4],
        HatchLoopFlags(HatchLoopFlags::POLYLINE),
    )
}

fn hatch_with(assoc: Option<HatchAssociativity>) -> HatchGeometry {
    let hatch = HatchGeometry::new(
        vec![square_loop()],
        HatchPlane::default(),
        HatchStyle::Normal,
        HatchFill::Solid,
        Vec::new(),
        None,
        HatchPatternType::Predefined,
    )
    .expect("fixture hatch");
    hatch.with_associativity(assoc).expect("valid association")
}

fn association() -> HatchAssociativity {
    HatchAssociativity::new(vec![HatchAssocPath::new(
        0,
        vec![EntityId(12), EntityId(13)],
    )])
}

fn encoded(hatch: HatchGeometry) -> Value {
    encode(&SemanticGeometry::Hatch(Box::new(hatch)))
}

fn decode_value(value: &Value) -> Result<SemanticGeometry, super::super::PayloadError> {
    decode(value)
}

#[test]
fn an_associative_hatch_writes_and_round_trips_assoc_paths() {
    let hatch = hatch_with(Some(association()));
    let value = encoded(hatch.clone());
    assert_eq!(
        value["assoc"]["paths"][0]["loop_index"].as_u64(),
        Some(0),
        "loop index is a JSON integer"
    );
    assert_eq!(
        value["assoc"]["paths"][0]["boundaries"]
            .as_array()
            .map(Vec::len),
        Some(2)
    );
    assert_round_trips(&SemanticGeometry::Hatch(Box::new(hatch)));
}

#[test]
fn a_non_associative_hatch_omits_the_assoc_key_and_keeps_the_pre_64_field_set() {
    let value = encoded(hatch_with(None));
    assert!(
        value.get("assoc").is_none(),
        "non-associative hatch must not write assoc: {value}"
    );
    // The associative payload differs from the non-associative one by `assoc`
    // alone: every pre-64 field is byte-for-byte the same value.
    let mut with_assoc = encoded(hatch_with(Some(association())));
    with_assoc
        .as_object_mut()
        .expect("payload object")
        .remove("assoc");
    assert_eq!(
        with_assoc, value,
        "omitting assoc must reproduce the pre-64 payload exactly"
    );
    assert_keys_match("cad:Hatch", &value);
    let keys: std::collections::BTreeSet<&str> = value
        .as_object()
        .expect("payload object")
        .keys()
        .map(String::as_str)
        .collect();
    assert_eq!(keys.len(), 10, "class + the nine pre-64 fields: {keys:?}");
}

#[test]
fn an_absent_or_null_assoc_key_decodes_to_none() {
    let mut value = encoded(hatch_with(None));
    let hatch = decode_value(&value).expect("absent assoc");
    let SemanticGeometry::Hatch(hatch) = hatch else {
        panic!("a hatch");
    };
    assert!(hatch.assoc().is_none());

    value
        .as_object_mut()
        .expect("payload object")
        .insert("assoc".into(), Value::Null);
    let hatch = decode_value(&value).expect("null assoc");
    let SemanticGeometry::Hatch(hatch) = hatch else {
        panic!("a hatch");
    };
    assert!(hatch.assoc().is_none(), "null is the absent form");
}

#[test]
fn a_malformed_assoc_record_is_refused() {
    let base = encoded(hatch_with(Some(association())));
    type Mutation = (&'static str, Box<dyn Fn(&mut Value)>);
    let cases: Vec<Mutation> = vec![
        (
            "loop index out of range",
            Box::new(|value| value["assoc"]["paths"][0]["loop_index"] = Value::from(1)),
        ),
        (
            "empty boundaries",
            Box::new(|value| value["assoc"]["paths"][0]["boundaries"] = Value::Array(Vec::new())),
        ),
        (
            "duplicate boundary",
            Box::new(|value| {
                let id = value["assoc"]["paths"][0]["boundaries"][0].clone();
                value["assoc"]["paths"][0]["boundaries"]
                    .as_array_mut()
                    .expect("array")
                    .push(id);
            }),
        ),
        (
            "non-entity boundary id",
            Box::new(|value| {
                value["assoc"]["paths"][0]["boundaries"] =
                    Value::Array(vec![id_ref_value(crate::ymodel::IdKind::Layer, 1)]);
            }),
        ),
        (
            "duplicate loop index",
            Box::new(|value| {
                let first = value["assoc"]["paths"][0].clone();
                value["assoc"]["paths"]
                    .as_array_mut()
                    .expect("array")
                    .push(first);
            }),
        ),
        (
            "unknown assoc key",
            Box::new(|value| {
                value["assoc"]
                    .as_object_mut()
                    .expect("object")
                    .insert("extra".into(), Value::Bool(true));
            }),
        ),
        (
            "paths not an array",
            Box::new(|value| {
                value["assoc"]["paths"] = Value::from(1);
            }),
        ),
        (
            "boundary id above the persistent range",
            Box::new(|value| {
                value["assoc"]["paths"][0]["boundaries"] = Value::Array(vec![Value::from(1i64)]);
            }),
        ),
    ];
    for (label, mutate) in cases {
        let mut value = base.clone();
        mutate(&mut value);
        assert!(
            decode_value(&value).is_err(),
            "{label} must be refused: {value}"
        );
    }
}

#[test]
fn model_validation_refuses_invalid_associations_and_constructors_preserve_a_valid_one() {
    let hatch = hatch_with(Some(association()));
    assert!(hatch
        .with_associativity(Some(HatchAssociativity::new(vec![HatchAssocPath::new(
            1,
            vec![EntityId(1)]
        )])))
        .is_err());
    assert!(hatch
        .with_associativity(Some(HatchAssociativity::new(vec![])))
        .is_err());
    let transform = Transform3::translation(Point3 {
        x: 0.0,
        y: 0.0,
        z: 1.0,
    });
    assert_eq!(
        hatch.transformed(&transform).expect("transform").assoc(),
        Some(&association())
    );
    assert_eq!(
        hatch
            .with_style_and_fill(
                HatchStyle::Outer,
                HatchFill::Solid,
                HatchPatternType::Predefined
            )
            .assoc(),
        Some(&association())
    );
    assert_eq!(
        hatch.with_pattern_origin([1.0, 2.0]).assoc(),
        Some(&association())
    );
}
