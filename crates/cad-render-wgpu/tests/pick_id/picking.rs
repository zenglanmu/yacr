#![allow(unused_imports, unused_macros)]
use super::*;

mod pick_before_any_frame_has_no_view;
mod the_packed_rgba8_fallback_picks_identically;
pub(crate) use pick_before_any_frame_has_no_view::{
    a_background_pixel_picks_nothing, a_flag_update_outside_the_key_space_is_rejected,
    a_flag_update_uploads_only_the_flags_table, a_line_pixel_resolves_to_its_entity,
    a_merged_glyph_mesh_pixel_resolves_to_its_entity,
    a_mesh_with_an_edge_overlay_resolves_to_the_same_entity_on_both_paths,
    a_multi_source_batch_reports_every_candidate_and_never_the_first,
    a_u128_truncation_collision_is_reported_and_still_resolves_exactly,
    enabling_the_toggle_applies_the_selected_tint,
    flags_are_off_by_default_and_a_flag_update_leaves_pixels_unchanged,
    pick_before_any_frame_has_no_view,
    r32uint_is_the_default_id_target_when_the_adapter_reports_it_renderable,
    separated_entities_pick_to_their_own_pixels, the_id_pass_does_not_disturb_the_color_frame,
};
pub(crate) use the_packed_rgba8_fallback_picks_identically::{
    a_scene_reset_clears_the_flag_table,
    a_scene_reset_with_resident_images_does_not_alias_pick_keys,
    an_image_pick_works_through_the_packed_rgba8_fallback,
    an_image_pixel_resolves_to_its_source_through_the_id_pass,
    flags_disabled_is_pixel_identical_for_every_draw_class,
    selection_flags_survive_an_incremental_commit_that_grows_the_key_space,
    the_packed_rgba8_fallback_picks_identically,
};
