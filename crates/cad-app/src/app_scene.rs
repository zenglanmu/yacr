//! `SCENE SAVE|RESTORE|LIST|DELETE|RENAME`: persisted scenes.
//!
//! A scene captures **presentation state**: the camera, 2D/3D mode, saved 2D
//! camera, work plane and active space (the same payload a named view stores),
//! the visual-style token this build implements (`WIREFRAME`/`SHADED`), the
//! **visible tags/layers** at save time, the document **Shadows/Fog record** and
//! the explicit per-entity **soften angles**.
//! Saving, deleting and renaming write `tables/scenes.json` as one revision and
//! one undo step; renaming keeps every captured field and only changes the row
//! name. Restoring is a session apply (camera/space/style/tag visibility), exactly
//! like `VIEW RESTORE`, and records a `ZOOM PREVIOUS` snapshot so `VIEWBACK`
//! undoes the view part. Tag visibility lives in the same session-only override
//! set as `LAYEROFF`, so a restore never rewrites the layer table. A saved
//! Shadows/Fog record that differs from the current one **is** document state:
//! restoring it is the same one-revision display write `SHADOWS`/`FOG` use, so a
//! Viewer restore with a differing record is refused before anything changes.
//!
//! Refusals: `scene.name_required`, `scene.unknown`, `scene.invalid_view`,
//! `scene.style_invalid`, plus the database's cap/duplicate markers. `SAVE` and
//! `DELETE`/`RENAME` refuse in Viewer mode (`PermissionDenied`); `RESTORE`/`LIST`
//! are Viewer-legal.

#![allow(unused_imports, unused_macros)]
use super::*;
use cad_domain::scene::{Scene, SceneSoften, SceneTag, SceneVisualStyle};
use cad_domain::{InstancePath, SelectionRef};
use cad_history::DrawingUndoRecord;

mod apply_scene_soften;
mod scene_command;
pub(crate) use apply_scene_soften::{checked_scene_name, scene_outcome, unknown_scene};
pub(crate) use scene_command::{
    apply_scene_hidden, apply_visible_tags, capture_scene_hidden, capture_scene_soften,
    capture_visible_tags, resolve_layer_by_name,
};
