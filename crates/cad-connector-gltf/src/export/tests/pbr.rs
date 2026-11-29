//! PBR channel emission and its round trip (ADR-0039 D5).
//!
//! The written document is parsed back with `gltf::Gltf::from_slice` — the same
//! reader the importer uses — so every assertion is about the file's meaning, not
//! about the JSON this crate happened to build.

#![allow(unused_imports, unused_macros)]
use super::*;

use cad_domain::{Completeness, MeshPbr, SupportStatus};
use gltf::Semantic;

mod metallic_roughness;
mod pbr_document;
pub(crate) use metallic_roughness::{
    a_pbr_only_material_keeps_one_image_per_distinct_key,
    a_pbr_texture_without_bytes_is_reported_and_the_rest_is_written, full_pbr, full_pbr_database,
    glb_writes_every_pbr_channel_and_its_images, keyed_png, only_primitive, pbr_mesh,
    pbr_none_writes_no_pbr_key_and_no_extra_bytes, png_bytes, round_trip_png,
    two_meshes_with_different_pbr_get_two_materials, EMISSIVE, METALLIC_ROUGHNESS, NORMAL,
    OCCLUSION,
};
pub(crate) use pbr_document::{
    assert_close, import_export_import_keeps_every_pbr_channel, pbr_document,
};
