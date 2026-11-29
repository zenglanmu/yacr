//! TRIM/EXTEND contract tests for **SPLINE boundaries**.
//!
//! A SPLINE is accepted as a *sampled* TRIM/EXTEND boundary: `cad_geometry` has no
//! analytic arm for it, so the cut comes from the engine's flatten-and-intersect
//! fallback and every command reports a `drawing.trim`/`drawing.extend` note saying
//! the cut point is approximate. As a **target** it is supported by both commands:
//! TRIM keeps an exact sub-curve (see `trim_spline_target`) and EXTEND grows the
//! picked end along its own end tangent (see `trim_spline_extend`).
//!
//! Sampled tolerance (documented in `app_drawing::trim_boundary`): the fallback
//! flattens each operand with chord tolerance
//! `extent × FALLBACK_CHORD_FRACTION (1e-4)`, capped at 256 segments, and the
//! refinement stops once the true parameter midpoint is within that chord of the
//! polyline. So a sampled cut point is within `extent × 1e-4` of the true curve —
//! `1e-3` world units for the 10-unit shapes below. The assertions use `2e-3`
//! (`SAMPLE_TOL`), i.e. twice the documented bound, never equality.
//!
//! The closed-spline case is deliberately **refused**: TRIM treats a SPLINE
//! boundary as an open sampled curve (its stored closed flag is not a region
//! model) and it has no boundary plane, so the wholly-inside delete rule cannot be
//! soundly evaluated for it.

#![allow(unused_imports, unused_macros)]
use super::*;

mod pi;
mod trim_refuses_closed_spline_containment_instead_o;
pub(crate) use pi::{
    a_spline_target_trims_and_extends_with_the_shared_boundary_machinery,
    a_spline_that_contributes_no_cut_does_not_add_an_approximation_note, app_of, arc,
    closed_ring_spline, expect_arc, expect_line, extend,
    extend_line_to_a_spline_boundary_stops_at_the_near_crossing_ahead, geometry_of, line, near,
    quadratic_spline, snapshot, trim,
    trim_arc_by_a_spline_boundary_reports_the_angular_remainder_within_the_sampling_bound,
    trim_line_by_a_spline_boundary_keeps_the_picked_piece_and_reports_the_sampling, undo_depth, PI,
    SAMPLE_TOL,
};
pub(crate) use trim_refuses_closed_spline_containment_instead_o::{
    spline_boundary_keeps_a_full_turn_arc_target_periodic_semantics,
    trim_refuses_closed_spline_containment_instead_of_deleting_the_target,
};
