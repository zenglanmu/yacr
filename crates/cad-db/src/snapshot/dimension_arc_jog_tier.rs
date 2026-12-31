//! Tier predicate for the arc-length / jogged large-radius dimension kinds
//! (minor 121; 120 is reserved by the parallel fields lane).
//!
//! Kept in its own module so the snapshot encoder/decoder modules stay inside
//! the code-size gate. The predicate answers the one question the store needs:
//! does any element payload carry a `cad:Dimension` whose definition kind is
//! `arc_length` or `large_radial`? A pre-121 reader's `DimensionKind` has no
//! such variant and would fail to decode the payload as an invalid document,
//! so the store stamps any such document 121 and refuses lower-minor archives
//! carrying one as `unsupported_minor`.

#![allow(unused_imports, unused_macros)]
use super::*;

impl DocumentSnapshot {
    /// Whether any element payload carries an arc-length or jogged
    /// large-radius `cad:Dimension` definition kind.
    pub fn has_arc_jogged_dimension(&self) -> bool {
        self.shards
            .iter()
            .flat_map(|shard| &shard.elements)
            .any(|element| payload_has_arc_jogged_dimension(&element.payload))
    }
}

/// Whether a payload tree contains a `cad:Dimension` whose definition kind is
/// `arc_length` or `large_radial`.
///
/// The element payload stores the geometry under a `geometry` object; scanning
/// recursively also handles a dimension nested anywhere else the element codec
/// can place it. `definition.kind` is itself a `{ "kind": <token>, ... }`
/// object (the same shape [`cad_domain::ymodel::payload`] writes).
fn payload_has_arc_jogged_dimension(value: &serde_json::Value) -> bool {
    match value {
        serde_json::Value::Object(map) => {
            if map.get("class").and_then(serde_json::Value::as_str) == Some("cad:Dimension") {
                let kind = map
                    .get("definition")
                    .and_then(|definition| definition.get("kind"))
                    .and_then(|kind| kind.get("kind"))
                    .and_then(serde_json::Value::as_str);
                if matches!(kind, Some("arc_length") | Some("large_radial")) {
                    return true;
                }
            }
            map.values().any(payload_has_arc_jogged_dimension)
        }
        serde_json::Value::Array(items) => items.iter().any(payload_has_arc_jogged_dimension),
        _ => false,
    }
}
