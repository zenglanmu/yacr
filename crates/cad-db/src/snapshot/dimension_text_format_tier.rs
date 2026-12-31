//! Tier predicates for the dimension text-format snapshot (`.ymodel` minor 123
//! and the minor-126 layout keys inside it).
//!
//! Kept in its own module so the snapshot encoder/decoder modules stay inside
//! the code-size gate. The predicates answer the questions the store needs:
//! does any element payload carry a `cad:Dimension` whose `style` object has the
//! sparse `text_format` key (minor 123), and does that object carry the
//! `tolerance_vertical`/`fraction_format` layout key (minor 126)? Each field is
//! written only when it differs from the pinned metric default, so a pre-123 /
//! pre-126 reader would refuse it as an unknown field instead of
//! `unsupported_minor`; the store stamps any such document at its own tier and
//! refuses lower-minor archives carrying it.

#![allow(unused_imports, unused_macros)]
use super::*;

impl DocumentSnapshot {
    /// Whether any element payload carries a `cad:Dimension` with a non-default
    /// `style.text_format` snapshot.
    pub fn has_dimension_text_format(&self) -> bool {
        self.shards
            .iter()
            .flat_map(|shard| &shard.elements)
            .any(|element| payload_has_dimension_text_format(&element.payload))
    }

    /// Whether any element payload carries a `cad:Dimension` whose
    /// `style.text_format` object contains the minor-126 `tolerance_vertical` or
    /// `fraction_format` key (`DIMTOLJ`/`DIMFRAC`, sparse inside the object).
    pub fn has_dimension_text_format_layout(&self) -> bool {
        self.shards
            .iter()
            .flat_map(|shard| &shard.elements)
            .any(|element| payload_has_dimension_text_format_layout(&element.payload))
    }
}

/// Whether a payload tree contains a `cad:Dimension` whose `style` object has
/// the `text_format` key.
///
/// The element payload stores the geometry under a `geometry` object; scanning
/// recursively also handles a dimension nested anywhere else the element codec
/// can place it. The `style` object is the dimension's resolved DIMSTYLE
/// snapshot, so the `text_format` key is a direct child there.
fn payload_has_dimension_text_format(value: &serde_json::Value) -> bool {
    match value {
        serde_json::Value::Object(map) => {
            if map.get("class").and_then(serde_json::Value::as_str) == Some("cad:Dimension") {
                let has_key = map
                    .get("style")
                    .and_then(serde_json::Value::as_object)
                    .is_some_and(|style| style.contains_key("text_format"));
                if has_key {
                    return true;
                }
            }
            map.values().any(payload_has_dimension_text_format)
        }
        serde_json::Value::Array(items) => items.iter().any(payload_has_dimension_text_format),
        _ => false,
    }
}

/// Whether a payload tree contains a `cad:Dimension` whose `style.text_format`
/// object carries either minor-126 layout key.
fn payload_has_dimension_text_format_layout(value: &serde_json::Value) -> bool {
    match value {
        serde_json::Value::Object(map) => {
            if map.get("class").and_then(serde_json::Value::as_str) == Some("cad:Dimension") {
                let has_key = map
                    .get("style")
                    .and_then(serde_json::Value::as_object)
                    .and_then(|style| style.get("text_format"))
                    .and_then(serde_json::Value::as_object)
                    .is_some_and(|format| {
                        format.contains_key("tolerance_vertical")
                            || format.contains_key("fraction_format")
                    });
                if has_key {
                    return true;
                }
            }
            map.values().any(payload_has_dimension_text_format_layout)
        }
        serde_json::Value::Array(items) => {
            items.iter().any(payload_has_dimension_text_format_layout)
        }
        _ => false,
    }
}
