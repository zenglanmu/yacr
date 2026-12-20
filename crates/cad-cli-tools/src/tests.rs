//! Unit tests.

#![allow(unused_imports, unused_macros)]
use super::*;

mod mesh_textures;
#[cfg(not(target_arch = "wasm32"))]
mod nav_perf_skp;
mod render_camera;
mod texture_images;

mod benchmark_json_is_deterministic_for_an_unchanged;
mod gpu_memory_report_line_has_exact_field_order_and;
mod gpu_test_guard;
#[cfg(not(target_arch = "wasm32"))]
mod plot_layer_visibility;
pub(crate) use benchmark_json_is_deterministic_for_an_unchanged::atomic_write_leaves_no_temp_on_failure;
#[cfg(not(target_arch = "wasm32"))]
pub(crate) use benchmark_json_is_deterministic_for_an_unchanged::{
    benchmark_json_is_deterministic_for_an_unchanged_document,
    gpu_budget_flag_parses_and_wins_over_env_and_default,
    gpu_budget_percent_parses_with_its_own_precedence_and_range,
    plot_format_parses_and_defaults_to_png, plot_pdf_layout_to_a_structurally_valid_document,
    plot_svg_layout_to_a_structurally_valid_document, sample_budget_refusal_facts,
    sample_gpu_memory_report, the_resolved_policy_is_installed_on_a_renderer_without_a_gpu,
    vector_fixture_output, vector_plot_of_a_missing_input_fails_before_any_output,
    vector_plot_output_defaults_to_the_format_extension,
};
#[cfg(not(target_arch = "wasm32"))]
pub(crate) use gpu_memory_report_line_has_exact_field_order_and::{
    a_gpu_memory_refusal_has_its_own_code_and_exit_status, a_refused_frame_never_writes_the_png,
    gpu_memory_detail_line_lists_every_category_in_a_stable_order,
    gpu_memory_report_line_has_exact_field_order_and_none_spelling,
};
#[cfg(target_arch = "wasm32")]
pub(crate) use gpu_test_guard::render_on_wasm_is_explicitly_unsupported;
#[cfg(not(target_arch = "wasm32"))]
pub(crate) use gpu_test_guard::{
    a_drawing_without_images_loads_an_empty_image_cache,
    benchmark_json_has_reproducible_schema_and_real_measurements,
    build_scene_without_images_is_unchanged, gpu_test_guard, plot_fixture,
    plot_of_missing_input_fails_before_any_gpu_work, plot_renders_a_layout_to_a_non_empty_png,
    plot_scratch_dir, plot_unknown_layout_is_an_input_error, png_dimensions,
    render_and_plot_do_not_silently_ignore_invalid_fonts,
    render_of_missing_input_fails_before_any_gpu_work, synthetic_plot_scene_is_a_drawable_a4_sheet,
};
pub(crate) use gpu_test_guard::{
    cli_error_stays_below_the_large_err_ceiling, cli_operation_names_parse,
    error_document_has_stable_schema, gpu_selection_stable_names_parse_for_ui_and_cli,
    locale_normalizes_and_falls_back, scan_of_missing_file_is_an_input_error,
    scene_budget_fails_explicitly_instead_of_oom,
};
