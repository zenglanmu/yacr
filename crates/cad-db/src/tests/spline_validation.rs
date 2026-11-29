//! Spline definition invariants on the validated write path.
//!
//! A NURBS definition is internally consistent only when the knot vector has
//! `control_points.len() + degree + 1` entries (one per span end plus the
//! `degree + 1` end multiplicity on either side) and the weight vector has one
//! weight per control point. Before these checks existed, only the degree, the
//! minimum control-point count, finiteness and weight positivity were enforced,
//! so an inconsistent definition could be stored. `cad-app`'s control-point grip
//! model refuses to invent handles for such a definition; these tests pin the
//! database side of the same contract: refuse before any mutation with a stable
//! reason code that names the actual and expected counts.
//!
//! Nothing here repairs, pads or uniformises a vector — a refusal is the whole
//! answer.

#![allow(unused_imports, unused_macros)]
use super::*;

mod cubic;
mod pre_existing_degree_and_control_point_rules_stil;
pub(crate) use cubic::{
    a_multileader_whose_display_is_the_clamped_uniform_spline_is_writable,
    accepts_a_consistent_cubic_spline,
    accepts_an_empty_knot_vector_as_the_documented_clamped_uniform_convention,
    accepts_an_empty_weight_vector_as_the_documented_all_ones_convention, cubic, refusal,
    refuses_a_knot_vector_one_entry_too_long, refuses_a_knot_vector_one_entry_too_short,
    refuses_a_knot_vector_that_decreases,
    refuses_a_non_empty_weight_vector_that_does_not_match_the_control_points, spline_entity,
    the_two_empty_vector_exemptions_do_not_mask_each_other, typed_entity,
};
pub(crate) use pre_existing_degree_and_control_point_rules_stil::{
    a_valid_spline_round_trips_through_an_update,
    pre_existing_degree_and_control_point_rules_still_refuse,
    refusal_leaves_the_revision_the_entity_table_and_the_stored_spline_untouched,
};
