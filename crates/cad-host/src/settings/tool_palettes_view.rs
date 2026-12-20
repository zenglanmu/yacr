//! The persisted Tool Palettes **View Options** preference.
//!
//! `style`, `size` and `applyTo` are user display preferences, not drawing
//! state: they live under the root `toolPalettesView` leaf of `preference.json`
//! (exactly like `theme` and the other host-owned root leaves), never in a
//! `.ymodel` archive. The dialog writes them through `cad_set_setting` as one
//! strict JSON-text value; the host refuses anything outside the three closed
//! token sets and rolls an unpersistable write back, so `cad_settings` cannot
//! report a view the next start would lose.
//!
//! The tokens mirror `apps/desktop-ui/src/tools/tool-palettes.ts`; both sides
//! keep the same closed lists and the same documented default
//! (`iconWithText` / `medium` / `currentPalette`). A palette/group/tool model is
//! still not represented here: only these three display choices are persisted.

use serde::{Deserialize, Serialize};

/// The closed `style` tokens (`Icon only`, `Icon with text`, `List view`).
pub const TOOL_PALETTES_VIEW_STYLES: [&str; 3] = ["iconOnly", "iconWithText", "list"];
/// The closed `size` tokens, smallest first (the dialog slider's direction).
pub const TOOL_PALETTES_IMAGE_SIZES: [&str; 3] = ["small", "medium", "large"];
/// The closed `applyTo` tokens.
pub const TOOL_PALETTES_APPLY_TO: [&str; 2] = ["currentPalette", "allPalettes"];

/// The documented default style: `Icon with text`.
pub const TOOL_PALETTES_VIEW_DEFAULT_STYLE: &str = "iconWithText";
/// The documented default image size: the middle stop, `medium`.
pub const TOOL_PALETTES_IMAGE_DEFAULT_SIZE: &str = "medium";
/// The documented default `Apply to` value: `Current Palette`.
pub const TOOL_PALETTES_APPLY_TO_DEFAULT: &str = "currentPalette";

/// One complete Tool Palettes View Options preference.
///
/// Serialized with exactly the three camelCase fields `style`, `size` and
/// `applyTo`; `deny_unknown_fields` makes every persisted or wire payload
/// strict — a missing, extra or mistyped field is refused instead of filled
/// with a default.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ToolPalettesViewSettings {
    pub style: String,
    pub size: String,
    pub apply_to: String,
}

impl Default for ToolPalettesViewSettings {
    fn default() -> Self {
        Self {
            style: TOOL_PALETTES_VIEW_DEFAULT_STYLE.to_string(),
            size: TOOL_PALETTES_IMAGE_DEFAULT_SIZE.to_string(),
            apply_to: TOOL_PALETTES_APPLY_TO_DEFAULT.to_string(),
        }
    }
}

impl ToolPalettesViewSettings {
    /// Whether all three fields are in their closed token sets.
    pub fn is_valid(&self) -> bool {
        TOOL_PALETTES_VIEW_STYLES.contains(&self.style.as_str())
            && TOOL_PALETTES_IMAGE_SIZES.contains(&self.size.as_str())
            && TOOL_PALETTES_APPLY_TO.contains(&self.apply_to.as_str())
    }

    /// Strictly parse a JSON **value**: it must be an object with exactly the
    /// three string fields `style`, `size` and `applyTo`, each a closed token.
    ///
    /// The key set is checked on the `Value` before deserialization, so an
    /// extra field can never be silently ignored (and a missing or mistyped
    /// field can never be filled with a default). Any other shape is `None`,
    /// never a partial fill or a clamp.
    pub fn from_value_strict(value: &serde_json::Value) -> Option<Self> {
        let object = value.as_object()?;
        if object.len() != 3
            || !object.contains_key("style")
            || !object.contains_key("size")
            || !object.contains_key("applyTo")
        {
            return None;
        }
        let parsed: Self = serde_json::from_value(value.clone()).ok()?;
        parsed.is_valid().then_some(parsed)
    }

    /// Strictly parse the JSON-text payload of `cad_set_setting` (or a durable
    /// leaf value): exactly the three fields, each a closed token. Any other
    /// shape — bad JSON, a missing field, an extra field, an unknown token — is
    /// `None`, never a partial fill or a clamp.
    pub fn parse_json(text: &str) -> Option<Self> {
        let value: serde_json::Value = serde_json::from_str(text).ok()?;
        Self::from_value_strict(&value)
    }
}
