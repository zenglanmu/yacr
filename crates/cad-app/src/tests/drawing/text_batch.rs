//! The 2026-11-07 2D text batch contract tests:
//! `JUSTIFYTEXT`/`TJUST`, `TSCALE`, `TEXTALIGN`, `TCOUNT`, `TCIRCLE`,
//! `TEXTMASK` and `TEXTUNMASK`.
//!
//! Pins the shared discipline — only the documented value changes, every refusal
//! writes nothing (no revision bump, no undo entry), a no-change result is a
//! `*.unchanged` diagnostic with no transaction, and a real change is exactly one
//! transaction / one undo step — plus the declared **estimated** extents and the
//! no-association mask boundary.

#![allow(unused_imports, unused_macros)]
use super::*;
use cad_db::{DbEntity, DbObject, DrawingDatabaseBuilder, Layer};

// TEXTALIGN's combined modes / DISTRIBUTE and the TEXTMASK/TEXTUNMASK mask
// contracts, split out so every file in this batch stays inside the code-size
// limit.
mod align;
mod mask;
mod p3;
mod tcircle;
mod textmask_offset_factor_and_mask_types_are_explic;
mod tscale_uses_the_scaletext_rule_and_is_one_undo_s;
pub(crate) use p3::{
    app_with, assert_invalid, assert_unsupported, entity, entity_count, execute, find_by_type,
    justifytext_changes_only_alignment_and_undo_restores_it,
    justifytext_skips_non_text_targets_and_an_empty_selection_is_refused, line_entity, near, p3,
    ref_of, revision, select, simple_text, text_entity, text_of,
    the_estimate_follows_the_stored_alignment_and_refuses_a_degenerate_height, undo_depth,
};
pub(crate) use textmask_offset_factor_and_mask_types_are_explic::{
    textmask_offset_factor_and_mask_types_are_explicit,
    textmask_rerun_replaces_the_previous_mask_and_does_not_duplicate_groups,
    the_batch_is_work_only_and_has_no_second_path,
};
pub(crate) use tscale_uses_the_scaletext_rule_and_is_one_undo_s::{
    tcount_numbers_in_reading_order_with_prefix_and_suffix, tcount_refuses_a_non_positive_step,
    textalign_moves_to_the_common_left_edge_and_undo_restores_the_positions,
    textalign_refuses_fewer_than_two_targets,
    textmask_inserts_an_independent_wipeout_behind_the_text, textmask_payload,
    textunmask_deletes_the_selected_mask_inside_the_text_bounds,
    textunmask_with_only_masks_selected_deletes_them,
    textunmask_with_only_text_selected_removes_its_grouped_mask,
    tscale_refuses_a_non_positive_factor_and_a_mixed_selection,
    tscale_uses_the_scaletext_rule_and_is_one_undo_step,
};
