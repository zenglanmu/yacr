//! Minor-124 `cad:Dimension.assoc` codec and model validation.
//!
//! The record is optional: an associated dimension writes
//! `assoc = {"source": <entity id>, "anchor": "<token>"}` and round-trips; a
//! non-associative dimension omits the key entirely (the pre-124 field set).
//! The decoder is strict about present values: unknown anchor tokens, non-entity
//! identifiers, unknown keys and an anchor that does not match the dimension
//! subtype are refused.

#![allow(unused_imports, unused_macros)]
use super::*;

use crate::ymodel::IdKind;
use crate::{DimensionAssocAnchor, DimensionAssociativity, EntityId};

fn radial(kind: DimensionKind) -> DimensionGeometry {
    DimensionGeometry::synthesized(
        DimensionDefinition {
            kind,
            points: DimensionPoints::Radial {
                center: origin(),
                point_on_arc: p(5.0, 0.0, 0.0),
                leader_length: 0.0,
            },
            text_middle: origin(),
            text_rotation: 0.0,
            normal: z_axis(),
        },
        "Standard".to_string(),
        dimension_style_sample(),
        Some("R<>".to_string()),
    )
    .expect("fixture dimension")
}

fn association() -> DimensionAssociativity {
    DimensionAssociativity::new(EntityId(7), DimensionAssocAnchor::CenterRadius)
}

fn encoded(dimension: DimensionGeometry) -> Value {
    encode(&SemanticGeometry::Dimension(Box::new(dimension)))
}

fn decode_value(value: &Value) -> Result<SemanticGeometry, super::super::PayloadError> {
    decode(value)
}

#[test]
fn an_associative_dimension_writes_and_round_trips_the_assoc_record() {
    let dimension = radial(DimensionKind::Radius)
        .with_associativity(Some(association()))
        .expect("valid association");
    let value = encoded(dimension.clone());
    assert_eq!(
        value["assoc"]["source"],
        id_ref_value(IdKind::Entity, 7),
        "the source is an entity identifier of the entity family"
    );
    assert_eq!(value["assoc"]["anchor"], serde_json::json!("center_radius"));
    let decoded = decode_value(&value).expect("decode");
    assert_eq!(
        decoded,
        SemanticGeometry::Dimension(Box::new(dimension)),
        "the association round-trips"
    );
    assert_eq!(encode(&decoded), value, "payload fixed point");
}

#[test]
fn a_non_associative_dimension_omits_the_assoc_key_and_keeps_the_pre_124_field_set() {
    let non_assoc = radial(DimensionKind::Radius);
    let value = encoded(non_assoc);
    assert!(
        value.get("assoc").is_none(),
        "a non-associative dimension must not write assoc: {value}"
    );
    let mut with_assoc = encoded(
        radial(DimensionKind::Radius)
            .with_associativity(Some(association()))
            .expect("valid association"),
    );
    // The associative payload differs from the non-associative one by `assoc`
    // alone.
    with_assoc.as_object_mut().expect("object").remove("assoc");
    assert_eq!(
        with_assoc, value,
        "omitting assoc must reproduce the pre-124 payload exactly"
    );
}

#[test]
fn an_absent_or_null_assoc_key_decodes_to_none() {
    let value = encoded(radial(DimensionKind::Radius));
    let decoded = decode_value(&value).expect("absent assoc");
    let SemanticGeometry::Dimension(dimension) = decoded else {
        panic!("expected a dimension");
    };
    assert!(dimension.assoc().is_none());

    let mut with_null = value.clone();
    with_null
        .as_object_mut()
        .expect("object")
        .insert("assoc".into(), Value::Null);
    let decoded = decode_value(&with_null).expect("null assoc");
    let SemanticGeometry::Dimension(dimension) = decoded else {
        panic!("expected a dimension");
    };
    assert!(dimension.assoc().is_none(), "null is the absent form");
}

#[test]
fn an_anchor_must_match_the_dimension_subtype() {
    // The model refuses a record whose anchor does not belong to the subtype.
    let error = radial(DimensionKind::Radius)
        .with_associativity(Some(DimensionAssociativity::new(
            EntityId(7),
            DimensionAssocAnchor::CenterRadiusAngles,
        )))
        .expect_err("a radius dimension uses the center_radius anchor");
    assert!(
        format!("{error:?}").contains("does not match the dimension subtype"),
        "{error:?}"
    );
    // A linear dimension has no association at all.
    let linear = DimensionGeometry::synthesized(
        DimensionDefinition {
            kind: DimensionKind::Linear { rotation: 0.0 },
            points: DimensionPoints::Linear {
                first: origin(),
                second: p(10.0, 0.0, 0.0),
                dimension_line: p(5.0, 3.0, 0.0),
            },
            text_middle: origin(),
            text_rotation: 0.0,
            normal: z_axis(),
        },
        "Standard".to_string(),
        dimension_style_sample(),
        None,
    )
    .expect("linear fixture");
    let error = linear
        .with_associativity(Some(association()))
        .expect_err("linear dimensions are not associative here");
    assert!(
        format!("{error:?}").contains("does not support an association"),
        "{error:?}"
    );
    // The decoder refuses the same mismatch as an invalid payload.
    let mut value = encoded(
        radial(DimensionKind::Diameter)
            .with_associativity(Some(association()))
            .expect("valid association"),
    );
    value["assoc"]["anchor"] = serde_json::json!("center_radius_chord");
    let error = decode_value(&value).expect_err("wrong anchor for the subtype");
    assert!(
        format!("{error}").contains("does not match the dimension subtype"),
        "{error}"
    );
}

#[test]
fn a_malformed_assoc_record_is_refused() {
    let base = encoded(
        radial(DimensionKind::Radius)
            .with_associativity(Some(association()))
            .expect("valid association"),
    );
    // Unknown anchor token.
    let mut value = base.clone();
    value["assoc"]["anchor"] = serde_json::json!("center_only");
    assert!(
        format!("{}", decode_value(&value).expect_err("unknown anchor")).contains("anchor"),
        "unknown anchor token is refused"
    );
    // Not an entity identifier (a layer id of the same sequence).
    let mut value = base.clone();
    value["assoc"]["source"] = id_ref_value(IdKind::Layer, 7);
    assert!(
        decode_value(&value).is_err(),
        "a non-entity source identifier is refused"
    );
    // Unknown field inside the record.
    let mut value = base.clone();
    value["assoc"]["extra"] = serde_json::json!(1);
    assert!(
        decode_value(&value).is_err(),
        "an unknown assoc field is refused"
    );
    // Missing anchor.
    let mut value = base;
    value["assoc"]
        .as_object_mut()
        .expect("object")
        .remove("anchor");
    assert!(decode_value(&value).is_err(), "a missing anchor is refused");
}
