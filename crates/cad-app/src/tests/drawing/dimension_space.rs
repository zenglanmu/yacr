//! DIMSPACE contract tests (AutoCAD 2026).
//!
//! v1 is the **selection-based** form: the first selected dimension is the base,
//! the rest are spaced in pick order at either twice the base **style text
//! height** (Auto), an explicit positive spacing, or explicit `0` (align).
//! The interactive value prompt is replaced by the payload. Pinned here:
//!
//! * target `i` moves to `base.location + n̂ · (i · spacing)`, with `n̂` pointing
//!   away from the base's measured geometry;
//! * every target keeps its own origins, subtype/rotation, style snapshot and
//!   text override, and its measurement is unchanged;
//! * an explicit spacing value produces exact offsets and all changed targets
//!   land in one transaction / one undo step;
//! * an explicit `0` aligns every target on the base dimension line;
//! * an aligned dimension is accepted as base (direction from its measured
//!   segment) and as a target (its `Aligned` subtype is preserved);
//! * angular dimensions are spaced concentrically by arc radius;
//! * every refusal is named, changes nothing and records no history;
//! * a run with no movement is a `dimspace.unchanged` no-op with no transaction;
//! * Viewer mode refuses the command.

#![allow(unused_imports, unused_macros)]
use super::*;

mod a_target_already_on_its_row_is_a_noop_with_no_tr;
mod base_id;
pub(crate) use a_target_already_on_its_row_is_a_noop_with_no_tr::{
    a_target_already_on_its_row_is_a_noop_with_no_transaction,
    angular_dimensions_are_spaced_concentrically,
    auto_refuses_a_base_style_without_a_positive_text_height,
    auto_uses_the_style_text_height_not_the_zero_measurement,
    bad_explicit_spacing_and_an_undecidable_normal_are_refused,
    dimspace_is_work_only_and_refused_in_viewer_mode,
    explicit_zero_aligns_every_target_on_the_base_dimension_line,
    refusals_are_named_and_change_nothing,
};
pub(crate) use base_id::{
    aligned_dimensions_work_as_base_and_keep_their_subtype_as_targets, approx, default_app,
    ent_in_space, explicit_spacing_produces_exact_offsets_in_one_undo_step, linear_entity,
    linear_points, one_transaction_one_undo_step_and_all_targets_restore, select, space_app,
    standard_style, stored, synthesized, synthesized_with_style,
    targets_are_spaced_at_repeated_base_measurement_away_from_the_measured_geometry, undo_depth,
    ALIGNED_ID, BASE_ID, LINE_ID, PAPER_ID, RADIAL_ID, TARGET_A, TARGET_B,
};
