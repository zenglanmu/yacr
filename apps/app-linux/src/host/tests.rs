#![allow(unused_imports, unused_macros)]
use super::admission::{
    aligned_metrics, cad_present_admission, cad_render_geometry, cad_surface_geometry, css_to_gtk,
    gtk_margins, gtk_rect, layout_needs_revalidate, CadPresentAdmission,
};
use super::options::start_maximized;
use super::postload::{
    label_file_name, pan_report_matches_run, parse_pan_report, parse_pan_run_id,
    postload_pan_camera_changed, postload_pan_final_ok, postload_pan_gesture_complete,
    postload_pan_import_ready, postload_pan_step, resolve_process_exit, ActualRenderSummary,
    PanReport, PostloadPanAction, PostloadPanPhase,
};
use super::telemetry::{
    cad_frame_log_state, frame_completeness_label, gpu_memory_line, opt_telemetry_u128,
    opt_telemetry_u64, should_log_render_diag, CadFrameLogState,
};
use cad_engine::render::FrameCompleteness;

#[path = "settings_tests.rs"]
mod settings_tests;

mod pan_run_id_and_match_helpers_track_the_unique_ru;
mod start_maximized_defaults_true_and_opts_out_expli;
mod the_gpu_memory_line_names_the_policy_and_the_ren;
pub(crate) use pan_run_id_and_match_helpers_track_the_unique_ru::{
    css_insets_use_the_css_viewport_not_the_gtk_container,
    gtk_margins_and_the_drawing_area_guard_agree_at_every_ratio,
    layout_revalidates_when_the_container_bounds_change_without_a_new_sequence,
    pan_run_id_and_match_helpers_track_the_unique_run,
    postload_pan_step_is_bounded_and_never_fakes_a_pass,
    process_exit_status_maps_a_driver_failure_to_non_zero,
    scale_two_odd_cad_size_becomes_a_legal_wayland_buffer,
    text_scaling_page_zoom_is_converted_not_treated_as_gtk_logical,
    the_converted_rect_covers_the_fractional_dom_hole,
    the_tick_geometry_uses_the_render_size_authority_not_the_gtk_allocation,
    webview_dpr_maps_css_to_device_geometry,
};
pub(crate) use start_maximized_defaults_true_and_opts_out_expli::{
    actual, cad_frame_log_state_never_claims_a_present_for_unknown_or_waiting,
    cad_present_admission_maps_each_bridge_state_without_fake_success,
    parse_pan_report_decodes_the_json_quoted_callback_payload,
    parse_pan_report_extracts_the_structured_marker,
    postload_pan_final_ok_requires_a_new_render_at_a_changed_view,
    postload_pan_gesture_complete_requires_moves_up_elapsed_and_admission,
    postload_pan_import_gate_rejects_demo_loading_and_wrong_document,
    postload_pan_readiness_requires_presented_and_matching_actual_render,
    render_diag_logs_on_change_or_heartbeat_but_never_per_frame, report,
    start_maximized_defaults_true_and_opts_out_explicitly,
    the_tool_status_projects_awaiting_text_on_the_wire_for_the_react_contract,
};
pub(crate) use the_gpu_memory_line_names_the_policy_and_the_ren::the_gpu_memory_line_names_the_policy_and_the_renderer_totals;
