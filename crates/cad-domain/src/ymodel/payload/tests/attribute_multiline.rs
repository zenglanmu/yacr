//! Minor 74 `multiple_lines` attribute flag codec.
//!
//! The flag lives on the `flags` object of an `ATTDEF` or an `INSERT` value,
//! is omitted at its default (`false`) so an ordinary attribute keeps the
//! pre-74 payload, and is decoded as `false` when absent. An explicit `false`
//! re-encodes to the omitted form.

#![allow(unused_imports, unused_macros)]
use super::*;

use crate::{
    AttributeDefinition, AttributeFlags, AttributeText, AttributeValue, BlockId, LayerId, StyleId,
    TextAlignH, TextAlignV, TextLineSpacing,
};

fn flags(multiple_lines: bool) -> AttributeFlags {
    AttributeFlags {
        multiple_lines,
        ..AttributeFlags::default()
    }
}

fn text() -> AttributeText {
    AttributeText {
        position: p(1.0, 2.0, 0.0),
        height: 2.5,
        rotation: 0.0,
        style: StyleId(0),
        width_factor: 1.0,
        h_align: TextAlignH::Left,
        v_align: TextAlignV::Baseline,
        wrap_width: Some(12.0),
        line_spacing: TextLineSpacing::default(),
        font: None,
        oblique: 0.0,
        backwards: false,
        upside_down: false,
    }
}

fn definition(multiple_lines: bool) -> SemanticGeometry {
    SemanticGeometry::AttributeDefinition(Box::new(AttributeDefinition {
        tag: "NOTES".to_string(),
        prompt: "Notes?".to_string(),
        default_value: "line one\\Pline two".to_string(),
        flags: flags(multiple_lines),
        order: 0,
        text: text(),
        single_line_value: None,
        source_handle: None,
    }))
}

fn insert(multiple_lines: bool) -> SemanticGeometry {
    SemanticGeometry::Insert {
        block: BlockId(1),
        transform: Transform3::identity(),
        attributes: vec![AttributeValue {
            tag: "NOTES".to_string(),
            value: "line one\\Pline two".to_string(),
            flags: flags(multiple_lines),
            text: text(),
            layer: LayerId(0),
            appearance: Default::default(),
            single_line_value: None,
            source_handle: None,
        }],
    }
}

#[test]
pub(crate) fn multiple_lines_is_omitted_when_default() {
    for geometry in [definition(false), insert(false)] {
        let encoded = encode(&geometry);
        let flags = match encoded.get("class").and_then(|class| class.as_str()) {
            Some("cad:AttributeDefinition") => encoded.get("flags").expect("flags"),
            Some("cad:Insert") => &encoded["attributes"][0]["flags"],
            other => panic!("unexpected class {other:?}"),
        };
        assert!(flags.get("multiple_lines").is_none(), "{flags:?}");
        assert_round_trips(&geometry);
    }
}

#[test]
pub(crate) fn multiple_lines_round_trips_and_absent_decodes_to_false() {
    for geometry in [definition(true), insert(true)] {
        let encoded = encode(&geometry);
        let flags = match encoded.get("class").and_then(|class| class.as_str()) {
            Some("cad:AttributeDefinition") => encoded.get("flags").expect("flags"),
            Some("cad:Insert") => &encoded["attributes"][0]["flags"],
            other => panic!("unexpected class {other:?}"),
        };
        assert_eq!(
            flags.get("multiple_lines").and_then(Value::as_bool),
            Some(true)
        );
        assert_round_trips(&geometry);
    }
    // A pre-74 payload (no key) decodes to false; an explicit false is
    // accepted and re-encodes to the omitted default.
    let mut old = encode(&definition(false));
    let decoded = decode(&old).expect("pre-74 attribute decodes");
    let SemanticGeometry::AttributeDefinition(definition) = decoded else {
        panic!("expected definition");
    };
    assert!(!definition.flags.multiple_lines);

    old["flags"]["multiple_lines"] = Value::Bool(false);
    let decoded = decode(&old).expect("explicit false decodes");
    let SemanticGeometry::AttributeDefinition(definition) = decoded else {
        panic!("expected definition");
    };
    assert!(!definition.flags.multiple_lines);
    let reencoded = encode(&SemanticGeometry::AttributeDefinition(definition));
    assert!(reencoded["flags"].get("multiple_lines").is_none());
}

#[test]
pub(crate) fn a_non_boolean_multiple_lines_flag_is_refused() {
    let mut encoded = encode(&definition(false));
    encoded["flags"]["multiple_lines"] = Value::String("yes".into());
    assert!(decode(&encoded).is_err());
}

fn definition_with_single_line(value: &str) -> SemanticGeometry {
    let SemanticGeometry::AttributeDefinition(mut definition) = definition(true) else {
        unreachable!()
    };
    definition.single_line_value = Some(value.to_string());
    SemanticGeometry::AttributeDefinition(definition)
}

fn insert_with_single_line(value: &str) -> SemanticGeometry {
    let SemanticGeometry::Insert {
        block,
        transform,
        mut attributes,
    } = insert(true)
    else {
        unreachable!()
    };
    attributes[0].single_line_value = Some(value.to_string());
    SemanticGeometry::Insert {
        block,
        transform,
        attributes,
    }
}

#[test]
pub(crate) fn single_line_value_is_omitted_when_absent_and_round_trips_when_present() {
    for geometry in [definition(false), insert(false)] {
        let encoded = encode(&geometry);
        let stored = match encoded.get("class").and_then(|class| class.as_str()) {
            Some("cad:AttributeDefinition") => encoded.get("single_line_value"),
            Some("cad:Insert") => encoded["attributes"][0].get("single_line_value"),
            other => panic!("unexpected class {other:?}"),
        };
        assert!(stored.is_none(), "{encoded:?}");
        assert_round_trips(&geometry);
    }
    for (geometry, expected) in [
        (
            definition_with_single_line("first\\Psecond"),
            "first\\Psecond",
        ),
        (insert_with_single_line("%%C70"), "%%C70"),
    ] {
        let encoded = encode(&geometry);
        let stored = match encoded.get("class").and_then(|class| class.as_str()) {
            Some("cad:AttributeDefinition") => encoded.get("single_line_value"),
            Some("cad:Insert") => encoded["attributes"][0].get("single_line_value"),
            other => panic!("unexpected class {other:?}"),
        };
        assert_eq!(
            stored.and_then(Value::as_str),
            Some(expected),
            "{encoded:?}"
        );
        assert_round_trips(&geometry);
    }
}

#[test]
pub(crate) fn absent_or_null_single_line_value_decodes_to_none_and_a_non_string_is_refused() {
    for geometry in [definition(true), insert(true)] {
        let mut encoded = encode(&geometry);
        let is_definition =
            encoded.get("class").and_then(Value::as_str) == Some("cad:AttributeDefinition");
        let slot = if is_definition {
            encoded.as_object_mut().expect("object")
        } else {
            encoded["attributes"][0].as_object_mut().expect("attribute")
        };
        slot.insert("single_line_value".into(), Value::Null);
        let decoded = decode(&encoded).expect("explicit null decodes");
        match decoded {
            SemanticGeometry::AttributeDefinition(definition) => {
                assert!(definition.single_line_value.is_none())
            }
            SemanticGeometry::Insert { attributes, .. } => {
                assert!(attributes[0].single_line_value.is_none())
            }
            other => panic!("unexpected geometry {other:?}"),
        }
        let mut bad = encode(&geometry);
        let is_definition =
            bad.get("class").and_then(Value::as_str) == Some("cad:AttributeDefinition");
        let slot = if is_definition {
            bad.as_object_mut().expect("object")
        } else {
            bad["attributes"][0].as_object_mut().expect("attribute")
        };
        slot.insert("single_line_value".into(), Value::from(7));
        assert!(decode(&bad).is_err());
    }
}
