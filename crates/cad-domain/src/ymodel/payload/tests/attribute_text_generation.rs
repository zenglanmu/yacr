#![allow(unused_imports, unused_macros)]
use super::*;

use crate::{
    AttributeDefinition, AttributeFlags, AttributeText, AttributeValue, BlockId, LayerId, StyleId,
    TextAlignH, TextAlignV, TextLineSpacing,
};

fn definition(backwards: bool, upside_down: bool) -> SemanticGeometry {
    SemanticGeometry::AttributeDefinition(Box::new(AttributeDefinition {
        tag: "PART".to_string(),
        prompt: "Part?".to_string(),
        default_value: "N/A".to_string(),
        flags: AttributeFlags::default(),
        order: 0,
        text: AttributeText {
            position: p(1.0, 2.0, 0.0),
            height: 2.5,
            rotation: 0.0,
            style: StyleId(0),
            width_factor: 1.0,
            h_align: TextAlignH::Left,
            v_align: TextAlignV::Baseline,
            wrap_width: None,
            line_spacing: TextLineSpacing::default(),
            font: None,
            oblique: 0.0,
            backwards,
            upside_down,
        },
        single_line_value: None,
        source_handle: None,
    }))
}

fn insert(backwards: bool, upside_down: bool) -> SemanticGeometry {
    SemanticGeometry::Insert {
        block: BlockId(1),
        transform: Transform3::identity(),
        attributes: vec![AttributeValue {
            tag: "PART".to_string(),
            value: "A-100".to_string(),
            flags: AttributeFlags::default(),
            text: AttributeText {
                position: p(1.0, 2.0, 0.0),
                height: 2.5,
                rotation: 0.0,
                style: StyleId(0),
                width_factor: 1.0,
                h_align: TextAlignH::Left,
                v_align: TextAlignV::Baseline,
                wrap_width: None,
                line_spacing: TextLineSpacing::default(),
                font: None,
                oblique: 0.0,
                backwards,
                upside_down,
            },
            layer: LayerId(0),
            appearance: Default::default(),
            single_line_value: None,
            source_handle: None,
        }],
    }
}

/// Minor 68: the generation flags are omitted at their defaults, so the
/// pre-68 payload shape stays byte-identical.
#[test]
pub(crate) fn attribute_generation_flags_are_omitted_when_default() {
    for geometry in [definition(false, false), insert(false, false)] {
        let encoded = encode(&geometry);
        let text = match encoded.get("class").and_then(|class| class.as_str()) {
            Some("cad:AttributeDefinition") => encoded.get("text").expect("text"),
            Some("cad:Insert") => &encoded["attributes"][0]["text"],
            other => panic!("unexpected class {other:?}"),
        };
        assert!(
            text.get("backwards").is_none() && text.get("upside_down").is_none(),
            "{text:?}"
        );
        assert_round_trips(&geometry);
    }
}

/// Minor 68: each flag is an optional boolean; a present key round-trips and an
/// absent key decodes to `false`.
#[test]
pub(crate) fn attribute_generation_flags_round_trip_per_flag() {
    for (backwards, upside_down) in [(true, false), (false, true), (true, true)] {
        let definition = definition(backwards, upside_down);
        let encoded = encode(&definition);
        let text = encoded.get("text").expect("text");
        assert_eq!(
            text.get("backwards").and_then(Value::as_bool),
            backwards.then_some(true)
        );
        assert_eq!(
            text.get("upside_down").and_then(Value::as_bool),
            upside_down.then_some(true)
        );
        assert_round_trips(&definition);
        assert_round_trips(&insert(backwards, upside_down));
    }
    // An explicit `false` is tolerated on input and re-encodes to the omitted
    // default form, so a hand-edited payload cannot change the payload bytes
    // (the writer omits keys at their default).
    let encoded = encode(&insert(true, true));
    let mut false_backwards = encoded.clone();
    false_backwards["attributes"][0]["text"]["backwards"] = Value::Bool(false);
    let decoded = decode(&false_backwards).expect("an explicit false decodes");
    let SemanticGeometry::Insert { attributes, .. } = &decoded else {
        panic!("expected insert");
    };
    assert!(!attributes[0].text.backwards && attributes[0].text.upside_down);
    assert!(
        encode(&decoded)["attributes"][0]["text"]
            .get("backwards")
            .is_none(),
        "a false flag re-encodes to the omitted default"
    );
    let mut false_upside_down = encoded.clone();
    false_upside_down["attributes"][0]["text"]["upside_down"] = Value::Bool(false);
    assert!(decode(&false_upside_down).is_ok());
    // An old pre-68 payload (no keys at all) decodes to both `false`.
    let mut old = encoded;
    let text = old["attributes"][0]["text"].as_object_mut().expect("text");
    text.remove("backwards");
    text.remove("upside_down");
    let decoded = decode(&old).expect("a pre-68 attribute text decodes");
    let SemanticGeometry::Insert { attributes, .. } = decoded else {
        panic!("expected insert");
    };
    assert!(!attributes[0].text.backwards);
    assert!(!attributes[0].text.upside_down);
}
