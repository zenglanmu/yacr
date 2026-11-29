//! SPLINE create-command contract tests (ADR 0015 decision F, P3d).
//!
//! The captured fit points become **one `SemanticGeometry::Spline`** (degree 3,
//! clamped chord knots, unit weights) in one transaction and one undo step. The
//! interpolation itself is the pure geometry core
//! ([`cad_geometry::spline::fit_points_to_cubic_spline`]); these tests exercise it
//! **through the command** and pin the ADR-named contracts:
//! `spline_requires_at_least_four_fit_points_for_degree_three`,
//! `spline_knots_are_clamped_chord_and_match_n_plus_degree_plus_one`, the
//! interpolation actually passing through the fit points, and the geometry core's
//! own refusals propagating rather than being swallowed.

#![allow(unused_imports, unused_macros)]
use super::*;
use cad_geometry::NurbsCurve;

mod create_spline_cv_method_degree_three_respects_an;
mod spline_parts;
pub(crate) use create_spline_cv_method_degree_three_respects_an::{
    create_spline_cv_method_accepts_degree_two,
    create_spline_cv_method_degree_three_respects_an_explicit_knot_vector,
    create_spline_cv_method_refuses_unsupported_degrees_and_short_lists,
    create_spline_cv_method_surfaces_the_database_knot_relation_refusal,
};
pub(crate) use spline_parts::{
    create_spline_cv_method_stores_the_control_points_verbatim,
    create_spline_inserts_one_entity_and_one_undo_step,
    create_spline_on_a_missing_layer_is_refused_by_the_shared_funnel, execute_cv_spline,
    separation, spline_interpolates_the_captured_fit_points,
    spline_knots_are_clamped_chord_and_match_n_plus_degree_plus_one, spline_parts,
    spline_propagates_the_geometry_core_degenerate_chord_refusal,
    spline_refuses_non_finite_non_coplanar_and_wrong_payload_without_change,
    spline_requires_at_least_four_fit_points_for_degree_three, StoredSpline,
};
