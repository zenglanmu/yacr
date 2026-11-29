//! Persisted scenes (`tables/scenes.json`, `.ymodel` minor 20; a row with the
//! `tags` snapshot makes the writer stamp minor 23, a row with `display` minor
//! 24, a row with `hidden` minor 31).
//!
//! A scene is SketchUp's page: a named snapshot of **presentation state** that a
//! click restores. This cut captures exactly the state this build can restore
//! and render:
//!
//! * the camera, 2D/3D mode, saved 2D camera, work plane and active space — the
//!   same payload a named view stores ([`crate::NamedView`]);
//! * the **visual style** token (`WIREFRAME`/`SHADED`), the one real display
//!   style this build implements (`VSCURRENT`);
//! * the **visible tags/layers** at save time (name + effective visibility,
//!   applied on restore as session overrides; the layer table itself is never
//!   rewritten by a scene);
//! * the document **Shadows/Fog record** (`tables/display.json`), applied on
//!   restore as the same one-revision display write the `SHADOWS`/`FOG`
//!   commands use when the saved record differs from the current one;
//! * the document **section plane** at save time (`Some(None)` captures "no
//!   plane"), applied on restore as the same one-revision write `SECTIONPLANE`
//!   uses;
//! * the **session-hidden top-level entities** at save time, restored by
//!   replacing this document's top-level hidden set (nested/sub-element hides
//!   are not representable in a row and stay untouched).
//!
//! It deliberately does **not** capture sections, scene thumbnails or manual
//! per-edge soften: those have no scene application path yet, and storing a
//! flag the renderer ignores would be a lie. The scene row is a named view plus
//! the style key and optional tag/display/soften/hidden snapshots, so it reuses
//! the view's strict codec and camera validation. A row whose `tags` key is
//! present makes the writer stamp the archive at minor 23, `display` at minor
//! 24, `hidden` at minor 31 and `section` at minor 32; a row without them stays a minor-20 row and
//! restores only the view/style.
//!
//! # Bounds and names
//!
//! [`SCENE_CAP`] = **32** rows. Saving a 33rd is refused by name rather than
//! evicting one; names are trimmed, non-empty, at most
//! [`crate::MAX_NAMED_VIEW_NAME_CHARS`] characters, unique case-insensitively
//! (exact match first, then a unique case-insensitive one), and saving an
//! existing name replaces it and moves it last. A scene name and a view name are
//! independent namespaces.

#![allow(unused_imports, unused_macros)]
use std::fmt;

use serde_json::{Map, Value};

use crate::display::DisplaySettings;
use crate::section::SectionPlane;
use crate::view::{NamedView, NamedViewError};
use crate::EntityId;

/// How many named views one document retains (re-exported for scene caps/tests).
pub use crate::view::NAMED_VIEW_CAP;

/// Stable refusal markers.
pub mod markers {
    /// The scene table holds more rows than [`super::SCENE_CAP`].
    pub const SCENE_TABLE_TOO_LARGE: &str = "scene.table_too_large";
    /// Saving a new name would exceed [`super::SCENE_CAP`].
    pub const SCENE_CAP_EXCEEDED: &str = "scene.cap_exceeded";
    /// Two rows share a name (case-insensitively).
    pub const SCENE_DUPLICATE_NAME: &str = "scene.duplicate_name";
    /// There is no scene of that name.
    pub const SCENE_UNKNOWN: &str = "scene.unknown";
    /// The style token is not one this build implements.
    pub const SCENE_STYLE_INVALID: &str = "scene.style_invalid";
    /// The row's view half is malformed (delegated to the view codec).
    pub const SCENE_INVALID_VIEW: &str = "scene.invalid_view";
    /// The captured tag snapshot is malformed or over budget.
    pub const SCENE_TAGS_INVALID: &str = "scene.tags_invalid";
    /// The captured Shadows/Fog record is malformed or out of range.
    pub const SCENE_DISPLAY_INVALID: &str = "scene.display_invalid";
    /// The captured soften snapshot is malformed, duplicated or over budget.
    pub const SCENE_SOFTEN_INVALID: &str = "scene.soften_invalid";
    /// The captured "clear these soften values" list is malformed or over budget.
    pub const SCENE_SOFTEN_CLEARED_INVALID: &str = "scene.soften_cleared_invalid";
    /// The captured hidden-entity snapshot is malformed, duplicated or over budget.
    pub const SCENE_HIDDEN_INVALID: &str = "scene.hidden_invalid";
    /// The captured section-plane record is malformed.
    pub const SCENE_SECTION_INVALID: &str = "scene.section_invalid";
}

mod from_json;
mod named;
mod scene_cap;
pub use from_json::SceneTable;
pub use scene_cap::{
    Scene, SceneError, SceneSoften, SceneTag, SceneVisualStyle, SCENE_CAP, SCENE_HIDDEN_CAP,
    SCENE_SOFTEN_CAP, SCENE_SOFTEN_CLEARED_CAP, SCENE_TAG_CAP, SCENE_TAG_NAME_MAX_CHARS,
};
