#![allow(unused_imports, unused_macros)]
use super::*;
use cad_db::{DbEntity, DbObject, DrawingDatabaseBuilder, Layer};
use cad_domain::{DatabaseId, EntityId, LayerId, ObjectId, Point3, Revision, SpaceId};

mod document;
pub(crate) use document::{
    a_document_image_resource_answers_a_same_spelled_file_reference,
    a_file_reference_the_document_does_not_supply_stays_unresolved,
    an_over_budget_embedded_image_is_reported_and_not_cached,
    an_undecodable_embedded_image_is_reported_by_key_and_left_out,
    embedded_image_resources_decode_without_any_file_pass,
};
mod geometry;
#[cfg(not(target_arch = "wasm32"))]
pub(crate) use geometry::{
    candidates_prefer_the_binary_side_images_dir,
    case_insensitive_components_resolve_a_differently_cased_file,
    control_character_and_traversal_keys_are_rejected,
    drawing_directory_wins_over_the_explicit_images_directory,
    explicit_missing_image_dir_is_an_error_not_a_silent_fallback,
    missing_file_is_reported_and_never_inserted, path_escape_is_rejected_before_any_read,
    same_base_name_in_two_directories_keeps_distinct_keys, scratch,
    undecodable_file_is_reported_as_failed_not_loaded,
    valid_png_decodes_and_lands_in_the_cache_under_its_sanitized_key,
};
pub(crate) use geometry::{
    collects_deduplicated_image_file_keys_including_compounds, database_with_images,
    database_with_texture, encode_png, entity, image_geometry, image_report_summary_is_stable, p,
    two_by_two_png, TEXTURE_KEY,
};
mod textures;
pub(crate) use textures::has_document_textures_is_the_companion_to_requested_images;
#[cfg(not(target_arch = "wasm32"))]
pub(crate) use textures::{
    a_document_texture_wins_over_a_same_named_file_reference,
    an_over_budget_document_texture_is_reported_and_not_cached,
    an_undecodable_document_texture_is_reported_by_key_and_left_out,
    document_textures_decode_into_the_cache_without_a_file,
    without_document_textures_the_report_is_identical_to_the_file_only_pass,
};
