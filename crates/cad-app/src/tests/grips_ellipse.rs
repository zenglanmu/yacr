//! Grip model contract tests for `ELLIPSE` (`crates/cad-app/src/grips/`).
//!
//! Pins the whole implemented ellipse surface: the handle list and its order, the
//! exact handle positions in the ellipse's **stored** plane frame, the two
//! quadrant drag rules (major and minor), the centre's rigidity, the refusals and
//! the partial-ellipse (elliptical arc) decision.
//!
//! The model is pure, so "nothing else moved" is a **bit** comparison; tolerances
//! appear only where a position or a radius is recomputed independently from the
//! stored values.
//!
//! Documented choices pinned here (ours, **not AutoCAD claims**):
//!
//! * quadrant order within the ellipse's own frame is `0` = `+major`,
//!   `1` = `+minor`, `2` = `-major`, `3` = `-minor`, i.e. the circle's
//!   `+, +, -, -` ordering applied to the stored axes;
//! * a quadrant drag sets **that** radius from the target's **in-plane** distance
//!   to the centre and **never rotates** the axes (a major drag scales the stored
//!   vector; a minor drag leaves `major_axis` bit-identical);
//! * there is **no** `minor <= major` invariant in the domain model, so a drag may
//!   cross the two radii and is neither refused nor silently re-normalised;
//! * a **partial** ellipse (stored `|sweep|` not a full turn) exposes the centre
//!   grip only; quadrant ids are refused as `grip.partial_ellipse`.

#![allow(unused_imports, unused_macros)]
use super::*;

use super::grips::{assert_bits_eq, assert_reason, ent, grip_id, p3};
use crate::grips::{
    apply_grip, grip_hit, grip_hit_planar, grips_for_entity, Grip, GripKind,
    REASON_DEGENERATE_RADIUS, REASON_NON_FINITE_TARGET, REASON_PARTIAL_ELLIPSE,
    REASON_STALE_HANDLE, REASON_ZERO_DISPLACEMENT,
};
use cad_db::DbEntity;

mod an_ellipse_drag_may_cross_the_two_radii_without;
mod ellipse;
pub(crate) use an_ellipse_drag_may_cross_the_two_radii_without::{
    a_non_finite_target_is_refused_before_the_radius_rule,
    a_partial_ellipse_centre_drag_is_rigid_and_keeps_the_parameter_range,
    a_partial_ellipse_exposes_the_centre_grip_only, a_partial_ellipse_has_no_quadrant_hit,
    a_partial_ellipse_refuses_quadrant_drags_by_name,
    a_quadrant_drag_on_a_geometry_with_no_derivable_frame_is_refused_by_name,
    a_quadrant_drag_that_would_not_change_a_radius_writes_nothing,
    a_quadrant_drag_that_would_zero_a_radius_is_refused_by_name,
    an_ellipse_drag_may_cross_the_two_radii_without_being_clamped,
    an_ellipse_id_is_stale_even_when_the_target_is_the_handle,
    an_exact_tie_between_the_ellipse_centre_and_a_quadrant_goes_to_the_centre,
    ellipse_refuses_a_kind_or_index_it_has_no_handle_for,
    grip_hit_finds_the_ellipse_centre_and_axis_points,
};
pub(crate) use ellipse::{
    a_full_ellipse_exposes_a_centre_then_four_axis_quadrants,
    a_quadrant_drag_measures_the_radius_in_the_ellipse_plane_not_in_3d, assert_close, close, dot3,
    dragging_the_ellipse_centre_moves_it_rigidly,
    each_major_quadrant_drag_sets_the_major_radius_and_keeps_the_minor_one,
    each_minor_quadrant_drag_sets_the_ratio_and_keeps_the_major_axis, ellipse,
    ellipse_quadrants_lie_in_the_stored_plane_frame_and_on_the_curve, flat, len3, parts, rotated,
    sub3,
};
