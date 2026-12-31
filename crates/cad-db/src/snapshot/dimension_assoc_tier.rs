//! Tier predicate for the bounded associative-dimension record (minor 124;
//! `123` is the parallel dimension-text lane, added on its own branch).
//!
//! Kept in its own module so the snapshot encoder/decoder modules stay inside
//! the code-size gate. The predicate answers the one question the store needs:
//! does any element payload carry a `cad:Dimension` with an `assoc` key? A
//! pre-124 reader would refuse the unknown payload key, so the store stamps any
//! such document 124 and refuses lower-minor archives carrying one as
//! `unsupported_minor`.

#![allow(unused_imports, unused_macros)]
use super::*;

impl DocumentSnapshot {
    /// Whether any element payload carries a `cad:Dimension` with the optional
    /// `assoc` association record.
    pub fn has_associative_dimension(&self) -> bool {
        self.shards
            .iter()
            .flat_map(|shard| &shard.elements)
            .any(|element| payload_has_assoc_dimension(&element.payload))
    }
}

/// Whether a payload tree contains a `cad:Dimension` object with a non-null
/// `assoc` key.
///
/// The element payload stores the geometry under a `geometry` object; scanning
/// recursively also handles a dimension nested anywhere else the element codec
/// can place it. The writer omits the key on a non-associative dimension, so a
/// present non-null value is the evidence of the tier.
fn payload_has_assoc_dimension(value: &serde_json::Value) -> bool {
    match value {
        serde_json::Value::Object(map) => {
            if map.get("class").and_then(serde_json::Value::as_str) == Some("cad:Dimension")
                && map.get("assoc").is_some_and(|assoc| !assoc.is_null())
            {
                return true;
            }
            map.values().any(payload_has_assoc_dimension)
        }
        serde_json::Value::Array(items) => items.iter().any(payload_has_assoc_dimension),
        _ => false,
    }
}
