//! Command normalization, status projection and lifecycle session tests.
//!
//! Split by theme across the submodules of this directory; every test is kept
//! verbatim and reaches the session items through `super::super::super::*` and
//! the shared fixtures through `super::super::test_support::*`.

mod alias_table;
mod annot_arguments;
mod assembly_arguments;
mod attribute_file;
mod battman_apply;
mod bim_expansion_arguments;
mod bim_export;
mod bom_arguments;
mod bom_export;
mod classic_status;
mod classic_status_mleader;
mod clip_arguments;
mod color_arguments;
mod command_vocabulary;
mod command_vocabulary_clipboard;
mod command_vocabulary_inquiry;
mod command_vocabulary_text;
mod dash_layer_arguments;
mod data_extraction;
mod design_table_export;
mod design_table_import;
mod detail_arguments;
mod detail_ellipse_arguments;
mod detail_poly_arguments;
mod dim_style_a2_status;
mod dim_style_a3_status;
mod dimension_arguments;
mod draw2_arguments;
mod draw3_arguments;
mod drawing_symbol_arguments;
mod dyn_input_settings;
mod export_arguments;
mod exportpdf;
mod extended_vocabulary;
mod extras_arguments;
mod feature_history_arguments;
mod field_arguments;
mod gradient;
mod hatch_assoc_setting;
mod hatchedit;
mod hatchedit_pattern_file;
mod header_arguments;
mod hole_arguments;
mod hole_bspt_thread_arguments;
mod hole_custom_thread_arguments;
mod hole_npt_thread_arguments;
mod hole_pipe_thread_arguments;
mod hole_thread_arguments;
mod hole_thread_fine_arguments;
mod hole_trapezoidal_thread_arguments;
mod ibl_environment;
mod image_arguments;
mod import_accounting;
mod input_and_lifecycle;
mod layer_arguments;
mod layer_settings_setting;
mod layerstate_file;
mod layout_arguments;
mod layout_status;
mod loft_arguments;
mod measure_interval;
mod mleader_arguments;
mod modify_arguments;
mod note_arguments;
mod opening_arguments;
mod orbit;
mod paint_arguments;
mod paper_arguments;
mod paper_table_arguments;
mod payload_options;
mod payload_reachability;
mod pedit;
mod pickadd;
mod point_style;
mod pointcloud_arguments;
mod polar_arguments;
mod publish;
mod publish_dsd;
mod refedit_arguments;
mod revision_arguments;
mod revision_table_export;
mod scale_list_arguments;
mod section_arguments;
mod select_filter;
mod selection_cycling;
mod shape_block_arguments;
mod sheet_format_arguments;
mod shell_settings;
mod snap_grid;
mod solid_arguments;
mod space_argument;
mod standard_view;
mod status_projection;
mod style_arguments;
mod style_usage_status;
mod table_arguments;
mod table_cell_format_status;
mod table_list_exports;
mod table_ops_arguments;
mod text_arguments;
mod text_batch;
mod ucs_arguments;
mod utility_arguments;
mod view_arguments;
mod view_status;
mod vocabulary_control;
mod vplayer_overrides_setting;
mod weldcutlist_export;
mod weldsymbol_leader_arguments;
mod xclip;
mod xref_status;
mod zoom_argument;
mod zoom_object_xp;
mod zoom_wheel_setting;
mod zoom_window_previous;

/// A committed synthetic, writer-produced AC1032 DWG with four LINE
/// entities (`fixtures/manifest`). It is not a vendor sample.
const SYNTHETIC_DWG: &[u8] = include_bytes!("../../../../../fixtures/dwg/synthetic-four-lines.dwg");

/// A committed synthetic DXF (a **public-spec** format): the "no
/// `openedSource`" half of the provenance projection.
const SYNTHETIC_DXF: &[u8] = include_bytes!("../../../../../fixtures/dxf/synthetic-acis-cube.dxf");
