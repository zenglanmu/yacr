//! Status projection, diagnostics text and session-build contracts.

#![allow(unused_imports, unused_macros)]
use super::super::super::*;
use super::super::test_support::*;
use crate::session::status::{document_capabilities, DocumentCapabilities};

mod active_view_filter_projection;
mod advertised_capabilities;
mod assembly_projection;
mod clipboard_projection;
mod design_options_projection;
mod document_capabilities_follow_the_host_flags_and;
mod document_kind_projection;
mod dyn_input_projection;
mod global_parameters_projection;
mod grip_session_projection;
mod grips_projection;
mod keynote_library_projection;
mod project_info_projection;
mod sheet_format_projection;
mod tool_parameters_projection;
mod view_filter_projection;
mod view_template_projection;
mod workset_projection;
pub(crate) use active_view_filter_projection::{
    active_view_filters_is_absent_without_a_document,
    active_view_filters_is_absent_without_applied_filters,
    active_view_filters_tracks_apply_delete_and_clear,
    view_template_apply_projects_the_templates_active_filters,
};
pub(crate) use advertised_capabilities::{
    a_recovery_snapshot_offer_reaches_the_user_but_ordinary_status_does_not,
    advertised_capabilities, blank_status_reports_no_document_capabilities,
    close_is_admitted_and_projects_the_no_document_block,
    document_status_reports_counts_and_camera, empty_start_projects_the_start_page,
    no_capabilities, resource_diagnostics_are_technical_not_ui_text,
    status_error_is_locale_neutral,
};
pub(crate) use assembly_projection::{
    assemblies_is_always_an_array_without_a_document_or_assemblies,
    assemblies_project_category_rows_in_ascending_entity_id_order,
};
pub(crate) use clipboard_projection::{
    an_uncopied_session_publishes_an_empty_clipboard_block,
    copying_an_entity_publishes_its_length_and_new_clears_it,
};
pub(crate) use design_options_projection::{
    active_design_option_is_absent_without_a_design_options_record,
    active_design_option_is_absent_without_a_document,
    active_design_option_projects_the_documents_active_record,
    design_option_list_keeps_the_documents_order_after_a_switch_back,
};
pub(crate) use document_capabilities_follow_the_host_flags_and::{
    an_armed_grip_drag_reaches_the_status_flag_and_cancel_drops_it,
    document_capabilities_follow_the_host_flags_and_the_live_session_state,
    import_progress_projects_only_a_live_import_and_never_invents_counts,
    resource_install_failure_is_propagated_not_ignored,
    session_builds_and_reports_the_demo_document,
    session_document_readiness_flips_can_save_in_the_projected_status,
    session_status_projects_the_real_save_pending_state_onto_can_save,
    the_status_carries_the_grip_drag_flag_on_the_wire_in_both_states,
    the_status_wire_carries_the_open_pipeline_keys,
};
pub(crate) use document_kind_projection::{
    document_kind_is_absent_without_a_document,
    document_kind_is_assembly_when_the_model_space_holds_an_insert,
    document_kind_is_drawing_while_a_paper_layout_is_active,
    document_kind_is_part_for_an_empty_or_plain_model_space,
};
pub(crate) use dyn_input_projection::{
    a_live_capture_projects_the_fields_the_base_and_the_delta,
    a_pick_step_projects_pick_only_and_no_field, an_idle_session_omits_the_dynamic_input_block,
    the_delta_is_volatile_and_the_fields_and_base_are_not,
};
pub(crate) use global_parameters_projection::{
    global_parameters_is_absent_without_a_document,
    global_parameters_is_absent_without_a_global_parameter_table,
    global_parameters_projects_the_documents_sorted_rows,
};
pub(crate) use grip_session_projection::{
    an_idle_session_omits_the_block_and_a_click_projects_it,
    the_cycle_and_the_first_escape_reach_the_projection,
};
pub(crate) use grips_projection::{
    a_locked_layer_selected_object_projects_the_locked_count_only,
    an_over_limit_selection_projects_the_additive_block_and_omits_it_when_clear,
    the_effective_grip_size_is_projected_verbatim_and_follows_a_write,
};
pub(crate) use keynote_library_projection::{
    keynote_library_is_absent_without_a_document,
    keynote_library_is_absent_without_a_keynote_library_table,
    keynote_library_projects_the_documents_sorted_rows,
};
pub(crate) use project_info_projection::{
    project_info_is_absent_without_a_document, project_info_is_absent_without_a_project_info_table,
    project_info_projects_every_field_verbatim,
    project_info_projects_the_documents_fields_on_the_wire,
};
pub(crate) use sheet_format_projection::{
    sheet_format_follows_sheetformat_between_a4_and_a3,
    sheet_format_is_absent_in_model_space_and_without_a_standard_frame,
    sheet_format_is_absent_without_a_document,
    sheet_format_is_the_drawn_standard_frame_of_the_active_sheet,
    sheet_format_projects_ansi_formats,
};
pub(crate) use tool_parameters_projection::{
    a_live_session_publishes_every_retained_flag_at_its_default,
    a_status_without_a_session_omits_the_tool_parameters_block,
    new_and_close_reset_the_projected_flags_to_their_defaults,
    setting_interfere_create_projects_the_new_value_and_other_writes_leave_it_alone,
    the_projection_covers_exactly_the_retained_flag_parameters,
};
pub(crate) use view_filter_projection::{
    view_filters_is_absent_without_a_document, view_filters_is_absent_without_a_view_filter_table,
    view_filters_projects_the_documents_sorted_names,
};
pub(crate) use view_template_projection::{
    view_templates_is_absent_without_a_document,
    view_templates_is_absent_without_a_view_template_table,
    view_templates_projects_the_documents_sorted_names,
};
pub(crate) use workset_projection::{
    active_workset_is_absent_without_a_document,
    active_workset_is_absent_without_a_worksets_record,
    active_workset_projects_the_documents_active_record,
    workset_list_keeps_the_documents_order_after_a_switch_back,
};
