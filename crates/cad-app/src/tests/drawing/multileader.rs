//! P7b-1 MULTILEADER contract tests: explicit match-point arms.
//!
//! Covers ADR 0019 decision G — EXPLODE decomposes a top-level MULTILEADER into
//! its display children and refuses an in-block one by type key, STRETCH refuses
//! the whole command, pick/bounds/snap match the pre-P7b `Compound`, and the
//! stored `class_name` is `AcDbMultiLeader`.

#![allow(unused_imports, unused_macros)]
use super::*;
use cad_measure::snap::SnapTarget;

mod multileader_geometry;
mod rotate_multileader_moves_geometry_and_rebuilds_t;
pub(crate) use multileader_geometry::{
    app_with, ent_with, entity_count, equivalent_compound,
    explode_decomposes_a_top_level_multileader_into_its_display_children,
    explode_refuses_an_in_block_multileader_by_type_key_and_writes_nothing, multileader,
    multileader_class_name_is_acdb_multileader, multileader_geometry,
    multileader_pick_and_bounds_match_the_equivalent_compound,
    multileader_snap_candidates_match_the_equivalent_compound, near, select_one,
    stretch_refuses_a_partially_enclosed_multileader_as_a_whole_command, undo_depth, window,
};
pub(crate) use rotate_multileader_moves_geometry_and_rebuilds_t::{
    mirror_multileader_is_refused_and_adds_no_copy,
    rotate_multileader_moves_geometry_and_rebuilds_the_display,
    scale_multileader_is_refused_without_change,
};
