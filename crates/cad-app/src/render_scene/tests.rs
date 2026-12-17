#![allow(unused_imports, unused_macros)]
use super::*;
use crate::viewer_config::OverlayVisibility;
use cad_db::DrawingDatabaseBuilder;
use cad_domain::{DatabaseId, LayoutId};

mod batch_half_extent;
mod flags_only_refresh_republishes_flags_without_tou;
mod overlays_without_reference;
mod point_cloud_cache;
pub(crate) use batch_half_extent::{
    batch_half_extent, snap_marker_size_is_a_fixed_screen_size_through_the_scene_assembly,
    the_pointer_cursor_is_a_renderer_transient_not_a_scene_batch,
};
pub(crate) use flags_only_refresh_republishes_flags_without_tou::{
    axes_and_grid_appear_only_when_enabled_and_keep_the_base,
    axes_without_bounds_report_a_diagnostic_instead_of_pretending,
    disabling_the_selection_highlight_omits_the_selection_flags,
    flags_only_refresh_republishes_flags_without_touching_the_scene,
    preview_change_rebuilds_only_the_highlight_overlay_and_cancel_clears_it, snap_hint,
    snap_hints_draw_only_when_enabled_and_keep_the_base,
};
pub(crate) use overlays_without_reference::{
    db_with_line, entity_selection_change_publishes_flags_without_rebuilding_the_overlay,
    failed_build_keeps_previous_version_and_close_publishes_empty_scene,
    fonts_change_rebuilds_the_base_and_a_repeat_is_a_no_op,
    image_cache_is_carried_into_the_prepared_scene_and_a_repeat_is_a_no_op,
    overlays_without_reference, prepare,
    shared_adoption_distinguishes_opens_even_with_equal_database_identity,
    viewport_grid_change_rebuilds_overlay_without_rebuilding_base,
};
