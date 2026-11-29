//! Unit tests.

#![allow(unused_imports, unused_macros)]
use super::*;

mod per_resource_and_pixel_budgets_are_explicit;
mod request;
pub(crate) use per_resource_and_pixel_budgets_are_explicit::{
    capability_table_does_not_claim_unsupported_categories,
    decode_rejects_decoded_payload_over_the_total_byte_budget,
    decode_rejects_over_pixel_budget_from_the_header,
    decode_rejects_unsupported_and_malformed_bytes_without_panicking,
    decoded_image_cache_round_trips_and_enforces_total_bytes, encode_png,
    font_plan_report_accounts_for_unresolved_and_unsupported,
    image_format_detects_png_and_jpeg_magic_bytes,
    image_pixel_budget_accepts_exact_representable_limits,
    image_pixel_budget_preserves_zero_dimension_behavior,
    image_pixel_overflow_is_rejected_even_with_the_maximum_budget, jpeg_fixture_decodes_to_rgba,
    per_resource_and_pixel_budgets_are_explicit, png_grayscale_expands_to_rgba,
    png_round_trips_to_rgba8, representable_image_pixel_over_budget_reports_the_exact_count,
    xref_recursion_limit_is_enforced, JPEG_1X1_RED,
};
pub(crate) use request::{
    chain_falls_back_only_for_missing_resources, chain_follows_priority_order,
    decoded_image_cache_keeps_two_paths_with_the_same_file_name_separately,
    font_catalog_parses_and_indexes_by_name_file_and_stem, font_catalog_records_kind_and_encoding,
    font_catalog_rejects_paths_and_lossy_file_names,
    font_plan_maps_requests_to_urls_and_dedups_files,
    font_urls_encode_reserved_characters_and_utf8_as_a_single_segment,
    font_urls_encode_spaces_and_default_to_the_mlightcad_catalog,
    grant_enforces_the_running_total_budget,
    image_key_preserves_the_relative_path_and_avoids_bare_name_collisions,
    malformed_font_catalog_is_rejected,
    manually_constructed_font_faces_cannot_inject_url_path_segments,
    missing_resource_is_reported_not_faked, rejects_absolute_and_traversal_references,
    replacing_a_resource_only_charges_the_resulting_total, request,
    sanitize_strips_directories_and_lowercases, unsafe_grant_is_rejected, CATALOG,
};
