#![allow(unused_imports, unused_macros)]
use super::*;

// --- visible-canvas placement (full-window surfaces with chrome over the CAD) --
use cad_render_wgpu::Camera2d;

mod resource_generations_survive_unpublished_clear_a;
mod same_session_checks_shared_owner_state_identity;
pub(crate) use resource_generations_survive_unpublished_clear_a::{
    a_canvas_placement_change_is_a_real_view_change,
    a_missing_overlay_diagnostic_stays_the_host_error,
    a_partial_overlay_diagnostic_is_not_a_host_error,
    an_explicit_gpu_budget_cap_survives_a_percentage_change,
    an_explicit_view_diagnostic_outranks_the_demoted_overlay_verdict,
    an_origin_less_snapshot_stays_accepted, camera2d,
    canvas_placement_matches_rect_local_screen_to_world,
    canvas_placement_moves_only_the_camera_centre, canvas_placement_refuses_degenerate_rects,
    diagnostic, diagnostics_read_is_pure_and_never_labels_a_success,
    render_session_time_source_is_wasm_safe,
    resource_generations_survive_unpublished_clear_and_replacement, session_with_highlight,
    the_host_gpu_budget_percentage_is_remembered_without_a_device,
    zero_offset_placement_is_bit_identical,
};
pub(crate) use same_session_checks_shared_owner_state_identity::{
    a_cast_shadow_toggle_is_a_live_view_input_without_a_scene_rebuild,
    a_clear_colour_change_is_a_live_render_input,
    an_edit_receipt_added_after_a_same_arc_publish_reschedules_preparation,
    an_edit_receipt_survives_overlay_syncs_and_clears_only_on_a_new_drawing,
    an_ibl_toggle_is_a_live_render_input_without_a_scene_rebuild,
    an_msaa_sample_request_is_a_live_view_input_and_only_1_2_4_are_accepted,
    dirty_frame_errors_and_lost_lifecycle_never_mark_clean_or_retry,
    drawing_replacement_and_equal_view_are_ui_free_inputs,
    input_mutation_invalidates_current_scene_until_reprepared,
    invalid_space_snapshot_is_rejected_atomically,
    overlay_preparation_reuses_base_while_resource_replacement_invalidates_it,
    repeated_equal_setters_keep_input_token_stable,
    same_session_checks_shared_owner_state_identity,
    session_is_ui_independent_and_identical_view_does_not_dirty,
    sync_then_native_async_publication_uses_session_global_revisions,
    wipeout_frames_toggle_advances_the_input_and_unchanged_is_a_no_op,
};
