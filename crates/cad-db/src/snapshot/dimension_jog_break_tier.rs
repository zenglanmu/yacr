//! Tier predicate for the dimension line decorations (`jog` / `breaks` on a
//! `cad:Dimension` payload, `.ymodel` minor 127).
//!
//! Kept in its own module so the snapshot encoder/decoder modules stay inside
//! the code-size gate. The predicate answers the one question the store needs:
//! does any element payload carry a `cad:Dimension` with a `jog` or `breaks`
//! key? A pre-127 reader would refuse the unknown payload keys, so the store
//! stamps any such document 127 and refuses lower-minor archives carrying one
//! as `unsupported_minor`.

#![allow(unused_imports, unused_macros)]
use super::*;

impl DocumentSnapshot {
    /// Whether any element payload carries a `cad:Dimension` with the optional
    /// `jog` or `breaks` line-decoration record.
    pub fn has_dimension_line_decorations(&self) -> bool {
        self.shards
            .iter()
            .flat_map(|shard| &shard.elements)
            .any(|element| payload_has_dimension_line_decorations(&element.payload))
    }

    /// Whether any element payload carries a `cad:Dimension` whose `breaks`
    /// rows record the crossing entities they follow (`sources` inside a break
    /// row, `.ymodel` minor 131).
    ///
    /// A pre-131 reader refuses the unknown `sources` row key, so the writer
    /// stamps any document carrying one 131 and the read gate refuses a
    /// lower-minor archive carrying one instead of silently dropping the
    /// source link.
    pub fn has_dimension_break_sources(&self) -> bool {
        self.shards
            .iter()
            .flat_map(|shard| &shard.elements)
            .any(|element| payload_has_dimension_break_sources(&element.payload))
    }
}

/// Whether a payload tree contains a `cad:Dimension` object with a `jog` or
/// `breaks` key.
///
/// The writer omits each key when the dimension carries no such decoration, so
/// any presence is the evidence of the tier (even `null` or an empty array: a
/// pre-127 reader refuses the unknown key rather than decoding it as absent).
/// Scanning recursively also handles a dimension nested anywhere else the
/// element codec can place it.
fn payload_has_dimension_line_decorations(value: &serde_json::Value) -> bool {
    match value {
        serde_json::Value::Object(map) => {
            if map.get("class").and_then(serde_json::Value::as_str) == Some("cad:Dimension")
                && (map.contains_key("jog") || map.contains_key("breaks"))
            {
                return true;
            }
            map.values().any(payload_has_dimension_line_decorations)
        }
        serde_json::Value::Array(items) => items.iter().any(payload_has_dimension_line_decorations),
        _ => false,
    }
}

/// Whether a payload tree contains a `cad:Dimension` whose `breaks` array has
/// a row with a `sources` key (even an empty one: its presence is the tier
/// evidence, since a pre-131 reader refuses the unknown row key).
fn payload_has_dimension_break_sources(value: &serde_json::Value) -> bool {
    match value {
        serde_json::Value::Object(map) => {
            if map.get("class").and_then(serde_json::Value::as_str) == Some("cad:Dimension") {
                if map
                    .get("breaks")
                    .and_then(serde_json::Value::as_array)
                    .is_some_and(|rows| {
                        rows.iter().any(|row| {
                            row.as_object()
                                .is_some_and(|object| object.contains_key("sources"))
                        })
                    })
                {
                    return true;
                }
            }
            map.values().any(payload_has_dimension_break_sources)
        }
        serde_json::Value::Array(items) => items.iter().any(payload_has_dimension_break_sources),
        _ => false,
    }
}
