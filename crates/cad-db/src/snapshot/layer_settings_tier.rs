//! Tier predicate for the Layer Settings file-settings keys (minor 76).
//!
//! Kept in its own module so the large `bytes_equal.rs` does not grow past the
//! code-size gate. The predicate answers the one question the store needs: does
//! `variables.file_settings` carry any of the four Layer Settings keys?

#![allow(unused_imports, unused_macros)]
use super::*;

impl DocumentSnapshot {
    /// Whether `variables.file_settings` carries any of the minor-76 Layer
    /// Settings keys: `layereval`, `layernotify`, `visretain` or
    /// `xrefoverride`.
    ///
    /// The writer omits each key at its documented default (`0`, `0`, `true`,
    /// `false`), so a present non-null key is the evidence of the tier. A
    /// pre-76 reader refuses the unknown file-settings key instead of silently
    /// dropping the stored value.
    pub fn has_layer_settings(&self) -> bool {
        const KEYS: [&str; 4] = [
            "layereval",
            "layernotify",
            "visretain",
            "xrefoverride",
        ];
        self.header
            .variables
            .get("file_settings")
            .and_then(serde_json::Value::as_object)
            .is_some_and(|block| {
                KEYS.iter()
                    .any(|key| block.get(*key).is_some_and(|value| !value.is_null()))
            })
    }
}
