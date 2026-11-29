//! `MIRROR` of the curved kinds (`Arc`/`Ellipse`) contract tests.
//!
//! MIRROR reflects Arc/Ellipse **explicitly** in `cad-app`
//! (`app_drawing::mirror_curves`) instead of loosening `cad_db`'s proper-similarity
//! transform surface. These tests pin the declared rule: the plane normal is
//! negated, the arc's start angle is re-derived from its **mirrored start point**
//! with the sweep preserved, and an ellipse (full turn **and** elliptical arc)
//! reflects centre/axis with its parameter preserved. The assertions are
//! point-based (start / mid / end equal the reflections of the source points), so
//! they hold for the geometry, not for one hand-computed angle table.
//!
//! Split out of `transform.rs` (which keeps ROTATE/SCALE and the general MIRROR
//! contracts) so both files stay well inside the 1000-line code-file cap.

#![allow(unused_imports, unused_macros)]
use super::*;

use crate::command_payload::MirrorOptions;

mod arc_point;
mod mirror_mirrortext_governs_a_dimensions_measureme;
mod mirror_still_refuses_kinds_it_cannot_reflect_hon;
pub(crate) use arc_point::{
    arc_point, assert_point_eq, ellipse_point,
    mirror_of_a_mixed_line_and_arc_selection_is_one_undo_step, mirror_one,
    mirror_reflects_a_full_ellipse_without_reversing_its_axis,
    mirror_reflects_a_semicircle_and_a_major_arc,
    mirror_reflects_an_arc_across_the_x_y_and_diagonal_axes,
    mirror_reflects_an_elliptical_arc_end_to_end_and_at_mid_parameter, MirrorAxis,
};
pub(crate) use mirror_mirrortext_governs_a_dimensions_measureme::{
    mirror_mirrortext_governs_a_dimensions_measurement_text,
    mirror_mtext_uses_the_same_mirrortext_rule_as_text,
};
pub(crate) use mirror_still_refuses_kinds_it_cannot_reflect_hon::{
    linear_dimension_geometry, mirror_erase_source_deletes_the_original_in_the_same_undo_step,
    mirror_mirrortext_glyphs_write_the_true_reflection_and_undo_removes_it,
    mirror_options_payload_reaches_the_option_entry_point_through_dispatch,
    mirror_reflects_a_dimension_definition_and_rebuilds_its_display,
    mirror_still_refuses_kinds_it_cannot_reflect_honestly,
    mirror_text_position_mirrors_and_the_run_stays_readable_by_default, mirror_with_options,
    text_child_mirrored, text_geometry,
};
