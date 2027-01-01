//! Minor-127 `cad:Dimension.jog` / `breaks` codec: sparse keys, round trip and
//! strict decoding (unknown keys, bad targets, overlap, wrong subtype).

#![allow(unused_imports, unused_macros)]
use super::*;

use crate::ymodel::IdKind;
use crate::{
    DimensionBreak, DimensionBreakSource, DimensionBreakSourceKind, DimensionBreakTarget,
    DimensionJog, EntityId,
};

fn linear_dimension() -> DimensionGeometry {
    DimensionGeometry::synthesized(
        DimensionDefinition {
            kind: DimensionKind::Linear { rotation: 0.0 },
            points: DimensionPoints::Linear {
                first: origin(),
                second: p(10.0, 0.0, 0.0),
                dimension_line: p(5.0, -5.0, 0.0),
            },
            text_middle: origin(),
            text_rotation: 0.0,
            normal: z_axis(),
        },
        "Standard".to_string(),
        dimension_style_sample(),
        None,
    )
    .expect("linear fixture")
}

fn radial_dimension() -> DimensionGeometry {
    DimensionGeometry::synthesized(
        DimensionDefinition {
            kind: DimensionKind::Radius,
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
        None,
    )
    .expect("radial fixture")
}

fn jog() -> DimensionJog {
    DimensionJog::new(p(5.0, -5.0, 0.0), 2.5).expect("jog fixture")
}

fn gap() -> DimensionBreak {
    DimensionBreak::new(
        DimensionBreakTarget::DimensionLine,
        p(4.5, -5.0, 0.0),
        p(5.5, -5.0, 0.0),
    )
    .expect("gap fixture")
}

fn encoded(dimension: DimensionGeometry) -> Value {
    encode(&SemanticGeometry::Dimension(Box::new(dimension)))
}

#[test]
fn jog_and_breaks_round_trip_and_are_sparse_keys() {
    let base = linear_dimension();
    let plain = encoded(base.clone());
    assert!(plain.get("jog").is_none() && plain.get("breaks").is_none());
    assert_eq!(
        decode(&plain).expect("decode plain"),
        SemanticGeometry::Dimension(Box::new(base.clone()))
    );

    // Only a jog writes only `jog`.
    let jogged = base.with_jog(Some(jog())).expect("jog applies");
    let value = encoded(jogged.clone());
    assert!(value.get("jog").is_some());
    assert!(value.get("breaks").is_none(), "empty breaks are omitted");
    assert_eq!(
        value["jog"]["position"],
        serde_json::json!({"x": 5.0, "y": -5.0, "z": 0.0})
    );
    assert_eq!(value["jog"]["height"], serde_json::json!(2.5));
    let decoded = decode(&value).expect("decode jog");
    assert_eq!(decoded, SemanticGeometry::Dimension(Box::new(jogged)));
    assert_eq!(encode(&decoded), value, "jog payload fixed point");

    // Only breaks write only `breaks`.
    let broken = base.with_breaks(vec![gap()]).expect("breaks apply");
    let value = encoded(broken.clone());
    assert!(value.get("jog").is_none(), "no jog key without a jog");
    assert_eq!(
        value["breaks"][0]["target"],
        serde_json::json!("dimension_line")
    );
    assert_eq!(
        value["breaks"][0]["start"],
        serde_json::json!({"x": 4.5, "y": -5.0, "z": 0.0})
    );
    assert_eq!(
        value["breaks"][0]["end"],
        serde_json::json!({"x": 5.5, "y": -5.0, "z": 0.0})
    );
    let decoded = decode(&value).expect("decode breaks");
    assert_eq!(decoded, SemanticGeometry::Dimension(Box::new(broken)));
    assert_eq!(encode(&decoded), value, "breaks payload fixed point");

    // Both keys coexist and round-trip together.
    let both = base
        .with_line_decorations(Some(jog()), vec![gap()])
        .expect("decorations apply");
    let value = encoded(both.clone());
    assert!(value.get("jog").is_some() && value.get("breaks").is_some());
    let decoded = decode(&value).expect("decode both");
    assert_eq!(decoded, SemanticGeometry::Dimension(Box::new(both)));
    assert_eq!(encode(&decoded), value, "combined payload fixed point");
}

#[test]
fn absent_or_null_decoration_keys_decode_to_no_decorations() {
    let base = linear_dimension();
    let mut value = encoded(base.clone());
    value
        .as_object_mut()
        .expect("object")
        .insert("jog".into(), Value::Null);
    let decoded = decode(&value).expect("null jog");
    assert_eq!(decoded, SemanticGeometry::Dimension(Box::new(base.clone())));

    let mut value = encoded(base.clone());
    value
        .as_object_mut()
        .expect("object")
        .insert("breaks".into(), Value::Null);
    let decoded = decode(&value).expect("null breaks");
    assert_eq!(decoded, SemanticGeometry::Dimension(Box::new(base.clone())));

    let mut value = encoded(base.clone());
    value
        .as_object_mut()
        .expect("object")
        .insert("breaks".into(), serde_json::json!([]));
    let decoded = decode(&value).expect("empty breaks");
    assert_eq!(decoded, SemanticGeometry::Dimension(Box::new(base)));
}

#[test]
fn malformed_jog_and_break_records_are_refused() {
    let base = linear_dimension().with_jog(Some(jog())).expect("jog");
    let base_value = encoded(base);

    // Missing height.
    let mut value = base_value.clone();
    value["jog"]
        .as_object_mut()
        .expect("object")
        .remove("height");
    assert!(decode(&value).is_err(), "a missing height is refused");

    // Unknown key inside jog.
    let mut value = base_value.clone();
    value["jog"]["extra"] = serde_json::json!(1);
    assert!(decode(&value).is_err(), "an unknown jog field is refused");

    // Non-positive height.
    let mut value = base_value.clone();
    value["jog"]["height"] = serde_json::json!(0.0);
    assert!(decode(&value).is_err(), "a zero height is refused");

    // Non-finite position (escaped NaN) is refused.
    let mut value = base_value.clone();
    value["jog"]["position"] = serde_json::json!({"x": {"$f64": "nan"}, "y": -5.0, "z": 0.0});
    assert!(
        decode(&value).is_err(),
        "a non-finite jog position is refused"
    );

    let broken = linear_dimension().with_breaks(vec![gap()]).expect("breaks");
    let broken_value = encoded(broken);

    // Unknown target token.
    let mut value = broken_value.clone();
    value["breaks"][0]["target"] = serde_json::json!("center_line");
    assert!(
        decode(&value).is_err(),
        "an unknown break target is refused"
    );

    // Missing endpoint.
    let mut value = broken_value.clone();
    value["breaks"][0]
        .as_object_mut()
        .expect("object")
        .remove("end");
    assert!(decode(&value).is_err(), "a missing gap endpoint is refused");

    // Unknown field inside a gap row.
    let mut value = broken_value.clone();
    value["breaks"][0]["extra"] = serde_json::json!(1);
    assert!(decode(&value).is_err(), "an unknown break field is refused");

    // `breaks` must be an array.
    let mut value = broken_value.clone();
    value["breaks"] = serde_json::json!({"target": "dimension_line"});
    assert!(
        decode(&value).is_err(),
        "a non-array breaks value is refused"
    );

    // A zero-length gap is refused.
    let mut value = broken_value.clone();
    value["breaks"][0]["end"] = serde_json::json!({"x": 4.5, "y": -5.0, "z": 0.0});
    assert!(decode(&value).is_err(), "a zero-length gap is refused");

    // Two overlapping gaps on the same target are refused by the model check.
    let mut value = broken_value;
    let overlap = serde_json::json!({
        "target": "dimension_line",
        "start": {"x": 5.0, "y": -5.0, "z": 0.0},
        "end": {"x": 6.0, "y": -5.0, "z": 0.0}
    });
    value["breaks"].as_array_mut().expect("array").push(overlap);
    let error = decode(&value).expect_err("overlapping gaps are refused");
    assert!(
        format!("{error}").contains("overlap"),
        "the refusal names the overlap: {error}"
    );

    // A jog on a radius dimension is refused by the subtype check.
    let mut value = encoded(radial_dimension());
    value["jog"] = serde_json::json!({
        "position": {"x": 5.0, "y": 0.0, "z": 0.0},
        "height": 2.5
    });
    let error = decode(&value).expect_err("a radius dimension cannot be jogged");
    assert!(
        format!("{error}").contains("only a linear or aligned dimension"),
        "{error}"
    );
    // A break on a radius dimension is refused too.
    let mut value = encoded(radial_dimension());
    value["breaks"] = serde_json::json!([{
        "target": "dimension_line",
        "start": {"x": 4.5, "y": 0.0, "z": 0.0},
        "end": {"x": 5.5, "y": 0.0, "z": 0.0}
    }]);
    let error = decode(&value).expect_err("a radius dimension cannot be broken");
    assert!(
        format!("{error}").contains("only a linear or aligned dimension"),
        "{error}"
    );
}

fn break_source(entity: u128, kind: DimensionBreakSourceKind) -> DimensionBreakSource {
    DimensionBreakSource::new(EntityId(entity), kind).expect("valid source")
}

#[test]
fn associative_break_sources_round_trip_and_static_rows_keep_the_pre_131_shape() {
    // A static gap writes no `sources` key at all.
    let static_value = encoded(
        linear_dimension()
            .with_breaks(vec![gap()])
            .expect("static breaks"),
    );
    assert!(
        static_value["breaks"][0].get("sources").is_none(),
        "a static gap row keeps its pre-131 shape: {static_value}"
    );
    assert_eq!(
        decode(&static_value).expect("static decode"),
        SemanticGeometry::Dimension(Box::new(
            linear_dimension()
                .with_breaks(vec![gap()])
                .expect("static breaks")
        ))
    );

    // An associative gap writes `sources` after the three core keys and
    // round-trips; source order is entity-id order.
    let associative = gap()
        .with_sources(vec![
            break_source(9, DimensionBreakSourceKind::Circle),
            break_source(7, DimensionBreakSourceKind::Line),
        ])
        .expect("sources");
    let dimension = linear_dimension()
        .with_breaks(vec![associative])
        .expect("breaks apply");
    let value = encoded(dimension.clone());
    let sources = value["breaks"][0]["sources"]
        .as_array()
        .expect("sources array");
    assert_eq!(sources.len(), 2);
    assert_eq!(sources[0]["entity"], id_ref_value(IdKind::Entity, 7));
    assert_eq!(sources[0]["kind"], serde_json::json!("line"));
    assert_eq!(sources[1]["entity"], id_ref_value(IdKind::Entity, 9));
    assert_eq!(sources[1]["kind"], serde_json::json!("circle"));
    let decoded = decode(&value).expect("decode associative");
    assert_eq!(decoded, SemanticGeometry::Dimension(Box::new(dimension)));
    assert_eq!(
        encode(&decoded),
        value,
        "associative break payload fixed point"
    );
}

#[test]
fn break_source_decoding_is_strict_and_a_source_less_row_is_static() {
    let associative = gap()
        .with_sources(vec![break_source(7, DimensionBreakSourceKind::Line)])
        .expect("sources");
    let dimension = linear_dimension()
        .with_breaks(vec![associative])
        .expect("breaks apply");
    let value = encoded(dimension);

    // `sources: null` and an absent `sources` key both decode to a static gap
    // (the pre-131 shape).
    let mut without_key = value.clone();
    without_key["breaks"][0]
        .as_object_mut()
        .unwrap()
        .remove("sources");
    let mut null_key = value.clone();
    null_key["breaks"][0]["sources"] = Value::Null;
    for static_value in [without_key, null_key] {
        let decoded = decode(&static_value).expect("static decoding");
        let SemanticGeometry::Dimension(dimension) = decoded else {
            panic!("expected a dimension");
        };
        assert!(dimension.breaks()[0].is_static());
    }

    // Unknown crossing kind.
    let mut bad = value.clone();
    bad["breaks"][0]["sources"][0]["kind"] = serde_json::json!("spline");
    let error = decode(&bad).expect_err("unknown kind refused");
    assert!(
        format!("{error}").contains("unknown crossing kind"),
        "{error}"
    );

    // Zero entity id.
    let mut bad = value.clone();
    bad["breaks"][0]["sources"][0]["entity"] = id_ref_value(IdKind::Entity, 0);
    let error = decode(&bad).expect_err("zero entity refused");
    assert!(format!("{error}").contains("non-zero"), "{error}");

    // Wrong identifier family.
    let mut bad = value.clone();
    bad["breaks"][0]["sources"][0]["entity"] = id_ref_value(IdKind::Layer, 7);
    assert!(decode(&bad).is_err(), "a layer id is not a crossing entity");

    // Duplicate entity on one gap.
    let mut bad = value.clone();
    let first = bad["breaks"][0]["sources"][0].clone();
    bad["breaks"][0]["sources"]
        .as_array_mut()
        .unwrap()
        .push(first);
    let error = decode(&bad).expect_err("duplicate source refused");
    assert!(format!("{error}").contains("listed twice"), "{error}");

    // An empty source array must be omitted, not written.
    let mut bad = value.clone();
    bad["breaks"][0]["sources"] = serde_json::json!([]);
    let error = decode(&bad).expect_err("empty sources refused");
    assert!(format!("{error}").contains("empty source list"), "{error}");

    // Unknown key inside a source object.
    let mut bad = value.clone();
    bad["breaks"][0]["sources"][0]["extra"] = serde_json::json!(1);
    assert!(decode(&bad).is_err(), "unknown source key refused");

    // Over the per-gap source cap.
    let mut bad = value.clone();
    bad["breaks"][0]["sources"] = Value::Array(
        (1..=(crate::MAX_DIMENSION_BREAK_SOURCES + 1))
            .map(|id| {
                let entity = id_ref_value(IdKind::Entity, id as u128);
                serde_json::json!({ "entity": entity, "kind": "line" })
            })
            .collect(),
    );
    let error = decode(&bad).expect_err("over-cap sources refused");
    assert!(format!("{error}").contains("at most"), "{error}");
}
