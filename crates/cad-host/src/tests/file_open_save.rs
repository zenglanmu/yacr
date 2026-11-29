#![allow(unused_imports, unused_macros)]
use super::*;

use std::path::Path;

mod a_glb_save_as_writes_the_gltf_connector_and_reco;
mod document_compat;
mod failed_async_publish_keeps_the_current_document;
pub(crate) use a_glb_save_as_writes_the_gltf_connector_and_reco::{
    a_glb_save_as_writes_the_gltf_connector_and_records_its_report,
    drawing_units_refuse_ifc_and_skp_by_name_without_writing,
    export_on_a_dxf_source_suggests_the_dxf_name, export_records_are_capped_to_the_newest_32,
    exporting_over_the_opened_source_as_a_connector_target_is_allowed,
};
pub(crate) use document_compat::{
    a_synchronous_export_completes_inside_the_gesture,
    a_synchronous_plot_writes_real_vector_content,
    an_async_export_waits_for_the_picker_then_exports_on_the_tick,
    an_explicit_path_opens_through_the_platform_open_funnel,
    an_explicit_path_while_a_load_runs_is_busy_and_is_not_started,
    cancelled_open_is_discarded_and_progress_is_cancellable_then_idle,
    delivered_open_retains_the_platform_target_until_publish, document_compat,
    error_text_unwraps_unsupported_and_not_implemented,
    exporting_a_drawing_with_a_3dsolid_says_the_file_is_written_as_ac1024,
    exporting_a_drawing_with_a_3dsolid_to_dwg_says_the_payload_is_sab,
    unbacked_new_plot_save_are_refused_without_side_effects,
};
pub(crate) use failed_async_publish_keeps_the_current_document::{
    a_connector_save_as_writes_registry_bytes_and_grades_its_own_status,
    a_connector_save_records_its_export_report_on_the_document,
    a_dwg_target_writes_experimental_dwg_bytes_and_warns,
    a_synchronous_open_resolves_xrefs_from_the_drawing_directory,
    an_async_open_resolves_xrefs_from_the_drawing_directory,
    an_open_without_a_real_path_keeps_references_unavailable,
    exporting_over_the_opened_dwg_source_is_allowed,
    exporting_to_a_dot_path_spelling_of_the_source_is_allowed,
    failed_async_publish_keeps_the_current_document, open_dwg_source, reference_status,
    synchronous_delivered_open_arms_the_guard_with_the_platform_target, write_xref_pair,
    xref_temp_dir, RecordingSaveFiles, HOST_XREF_DXF, REFERENCED_LINE_DXF,
};
