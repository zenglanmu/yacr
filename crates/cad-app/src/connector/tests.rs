#![allow(unused_imports, unused_macros)]
use super::table_tests::export_lanes;
use super::*;
use cad_connector_core::FidelityLevel;
use cad_domain::{DatabaseId, DocumentId};
use std::path::{Path, PathBuf};
use std::sync::Arc;

mod every_export_key_matches_its_descriptor_capabili;
mod fixtures_root;
#[cfg(feature = "formats-gltf")]
pub(crate) use every_export_key_matches_its_descriptor_capabili::a_glb_export_round_trips_through_the_registry_import;
#[cfg(feature = "formats-mesh")]
pub(crate) use every_export_key_matches_its_descriptor_capabili::registry_import_matches_the_probe_decision;
pub(crate) use every_export_key_matches_its_descriptor_capabili::{
    a_connector_descriptor_is_available_through_the_trait,
    every_export_key_matches_its_descriptor_capability,
    only_the_unverified_writers_are_experimental,
};
#[cfg(feature = "formats-all")]
pub(crate) use every_export_key_matches_its_descriptor_capabili::{
    every_registry_descriptor_declares_a_spec_visibility,
    every_writer_lane_writes_real_bytes_and_names_its_connector,
    spec_visibility_is_pinned_per_format,
    the_opened_source_projection_names_the_connector_and_its_writer,
};
#[cfg(feature = "formats-gltf")]
pub(crate) use fixtures_root::gltf_bytes_route_like_the_shared_detector;
#[cfg(any(feature = "formats-dgn", feature = "formats-rvt"))]
pub(crate) use fixtures_root::ole_sniff_happens_after_the_file_size_limit;
#[cfg(feature = "formats-all")]
pub(crate) use fixtures_root::{
    committed_fixtures_route_to_the_expected_connector, every_descriptor_is_listed_once,
    every_descriptor_without_a_writer_is_a_named_refusal, unimplemented_export_keys_refuse_by_name,
    unknown_bytes_are_the_single_unsupported_input_refusal,
};
pub(crate) use fixtures_root::{
    dxf_export_goes_through_the_acadrust_adapter, fixture, fixtures_root, one_line_db, request,
    triangle_db,
};
