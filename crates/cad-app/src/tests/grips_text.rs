//! `TEXT`/`MTEXT` insertion-point grip contract tests (`crate::grips`).
//!
//! TEXT and MTEXT are the **same** `SemanticGeometry::Text` variant — only
//! `DbEntity.object.type_key` tells the DXF classes apart — so both expose the
//! same single handle: [`GripKind::Insertion`] `index` 0 at the **stored** insertion
//! point. These tests pin the three claims that make the handle unambiguous:
//!
//! * it is exactly one grip, at the stored `position` bit for bit, and it is
//!   **not** offset by `h_align`/`v_align` and **not** rotated about by `rotation`
//!   (an attachment or a rotation therefore never moves the handle);
//! * a drag writes `position` only: every other field (including
//!   `wrap_width: Some(w)`) is returned bit-identically;
//! * the refusals keep the module's fixed order (handle identity → target
//!   finiteness → geometric rule) and use the documented codes.
//!
//! The kind is deliberately `Insertion` and not `Point`: `Point` is the `POINT`
//! entity's own handle, and sharing it would make `grip.stale_handle` unable to
//! tell a text from a point entity.

#![allow(unused_imports, unused_macros)]
use super::*;

use super::grips::{assert_bits_eq, assert_reason, ent, grip_id, multi_leader, p3};
use crate::grips::{
    apply_grip, grip_hit, grip_hit_planar, grips_for_entity, Grip, GripId, GripKind,
    REASON_NON_FINITE_TARGET, REASON_STALE_HANDLE, REASON_ZERO_DISPLACEMENT,
};

mod plain;
mod the_plan_view_rule_hits_a_text_insertion_point_a;
pub(crate) use plain::{
    a_non_finite_text_target_is_refused, a_non_insertion_kind_on_a_text_is_stale,
    a_query_at_the_insertion_point_hits_the_insertion_grip,
    a_text_drag_keeps_wrap_width_none_and_some_apart,
    a_text_id_is_stale_even_when_the_target_is_the_insertion_point,
    a_zero_displacement_text_drag_is_refused, an_out_of_range_insertion_index_is_stale,
    assert_untouched, dragging_a_plain_text_moves_only_the_position,
    dragging_an_mtext_ish_text_keeps_wrap_width_and_every_other_field,
    mtext_ish_text_exposes_the_same_single_insertion_grip, mtext_like, plain,
    text_exposes_exactly_one_insertion_grip_at_the_stored_position, MTEXT_POSITION, MTEXT_ROTATION,
    MTEXT_WRAP,
};
pub(crate) use the_plan_view_rule_hits_a_text_insertion_point_a::{
    a_grip_less_entity_still_exposes_nothing_while_the_text_is_hittable,
    an_exact_tie_at_a_shared_point_goes_to_the_first_candidate,
    the_plan_view_rule_hits_a_text_insertion_point_at_another_elevation,
};
