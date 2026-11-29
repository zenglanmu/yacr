#![allow(unused_imports, unused_macros)]
use super::*;

// ---------------------------------------------------------------------------
// Hardware GPU proof (ignored; real adapter).
// ---------------------------------------------------------------------------

mod current_cpu_scene_with_uncommitted_new_base_neve;
mod pending_overlay_inputs_keep_the_resident_suffix;
#[cfg(not(target_arch = "wasm32"))]
pub(crate) use current_cpu_scene_with_uncommitted_new_base_neve::{
    current_cpu_scene_with_uncommitted_new_base_never_presents_old_base, db_with_face_quads,
    pending_overlay_upload_never_labels_stale_suffix_current,
};
#[cfg(not(target_arch = "wasm32"))]
pub(crate) use pending_overlay_inputs_keep_the_resident_suffix::{
    camera_only_navigation_does_not_churn_the_overlay_suffix,
    pending_overlay_inputs_keep_the_resident_suffix,
    pending_overlay_progressive_page_restarts_on_camera_change,
    resident_scene_presentation_blocked_after_device_change_until_reuploaded,
};
