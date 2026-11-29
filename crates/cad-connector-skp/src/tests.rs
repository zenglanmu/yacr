//! Contract tests for the SketchUp preview adapter.
//!
//! Three layers:
//!
//! * unit tests for the release ceiling, version parsing and material mapping —
//!   they need no file at all;
//! * a **written-container round trip**: a textured model is serialized with the
//!   pinned 2026 writer to a real `.skp` under the system temp dir (deleted
//!   afterwards), then imported by [`SkpImporter`], so the §4v placement and the
//!   image entry are proved through the container rather than in memory. That is
//!   self-consistency (`skpwright` writing and reading its own output), not
//!   vendor acceptance;
//! * **env-gated** real-model tests. `skpwright`'s own evidence corpus is not
//!   redistributable here (its embedded textures are third-party content), so
//!   the samples stay outside the repository exactly like `YACR_TEST_DWG`: an
//!   unset variable returns early, and that skip is **not** evidence.
//!
//! ```text
//! YACR_TEST_SKP=/path/to/model.skp \
//! YACR_TEST_SKP_2026=/path/to/same-model-2026.skp \
//!   cargo test -p cad-connector-skp --locked -- --nocapture
//! ```

#![allow(unused_imports, unused_macros)]
use cad_connector_core::{ImportLimits, MeshImport};
use cad_domain::{Completeness, DatabaseId, DocumentId, SemanticGeometry, SupportStatus, Unit};

use crate::convert::read_scene;
use crate::{
    ceiling_for, major_release, style_of, Importer, SkpImporter, DIAG_BACK_TEXTURE_NOT_IMPORTED,
    DIAG_DOCUMENT, DIAG_TEXTURES_NOT_SAMPLED, DIAG_TEXTURE_UNAVAILABLE, DIAG_UNITS_METRES,
    DIAG_UV_UNAVAILABLE,
};
use std::sync::Arc;

mod a_textured_front_face_carries_uvs_and_its_embedd;
mod edges;
mod request;
mod sources;
mod the_same_written_model_without_a_texture_reports;
pub(crate) use a_textured_front_face_carries_uvs_and_its_embedd::{
    a_textured_back_material_is_counted_not_imported,
    a_textured_front_face_carries_uvs_and_its_embedded_image,
    a_textured_material_without_an_applied_size_keeps_no_uvs,
    a_written_textured_model_imports_with_uvs_and_its_image,
    an_external_texture_stays_untextured_and_is_counted, codes_of, encode_png,
    identity_face_texture, preview_mesh, textured_written_model, write_and_reread, written_model,
    written_quad, QUAD_SIDE_M,
};
pub(crate) use request::{
    a_file_that_is_not_a_sketchup_model_is_refused_by_name, a_missing_material_is_by_layer,
    a_real_sketchup_model_imports_when_supplied, a_solid_material_carries_its_colour_and_opacity,
    a_textured_material_falls_back_to_its_average_colour,
    a_version_string_is_parsed_inside_its_braces, an_unplaceable_header_is_unsupported, count,
    face, mesh_with, observed_releases_may_claim_verified, png_bytes, request, textured_model,
    the_same_model_in_two_containers_imports_alike, triangle_area,
    unobserved_releases_are_unverified_not_verified, Counted,
};
pub(crate) use the_same_written_model_without_a_texture_reports::the_same_written_model_without_a_texture_reports_nothing_texture_related;
