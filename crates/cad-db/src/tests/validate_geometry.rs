//! `validate_geometry` contract tests.
//!
//! Moved out of `validate.rs` when the source file reached the 1000-line gate.

#![allow(unused_imports, unused_macros)]
use crate::validate::{
    validate_geometry, REASON_BODY_BREP_TOLERANCE, REASON_BODY_EDGE_POLYLINE,
    REASON_BODY_SOLID_WITHOUT_EXACT, REASON_BODY_SOLID_WITH_EMPTY_BREP, REASON_BODY_TOLERANCE,
    REASON_POLYLINE_WIDTH, REASON_TEXT_LINE_SPACING, REASON_TEXT_WIDTH_FACTOR,
};
use cad_domain::*;

mod body_brep_tolerance_must_be_a_usable_length_when;
mod p;
pub(crate) use body_brep_tolerance_must_be_a_usable_length_when::{
    body_bounds_include_edges_when_the_mesh_is_empty,
    body_brep_tolerance_must_be_a_usable_length_when_stated,
    body_brep_tolerance_stays_a_model_length_under_a_similarity,
    body_face_sources_must_be_parallel_to_its_triangles,
    body_non_uniform_scale_keeps_display_and_demotes_exact_and_solid_kind,
    body_uniform_scale_transforms_display_and_keeps_exact,
};
pub(crate) use p::{
    accepts_well_formed_image_and_mask, body_display_edges_and_tolerance_are_validated,
    body_geometry, body_sheet_with_exact_face_and_display_passes,
    body_solid_requires_an_exact_brep, body_solid_with_an_empty_brep_is_rejected, p, plane_brep,
    polyline_width_defaults_to_hairline_and_rejects_bad_values, rejects_malformed_image_and_mask,
    rejects_non_finite_and_degenerate_geometry,
    rejects_out_of_range_image_adjustment_and_accepts_the_edges, sheet_body, square_loop,
    text_line_spacing_factor_must_be_positive_and_finite,
    text_width_factor_must_be_positive_and_finite, triangle_mesh,
};
