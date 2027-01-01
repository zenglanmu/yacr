//! ALIGN interactive capture, wiring and production-save export contracts.
//!
//! ADR 0016 decision F: ALIGN captures two point pairs (`Exact(4)`, no entity
//! picks), applies the composed transform **in place**, and the result must
//! survive the real production save path (`HostController::export_dxf`).

#![allow(unused_imports, unused_macros)]
use super::*;
use crate::{AlignPairSet, CommandPayload, DrawIntent, ToolParameter, ToolValue};

mod align3d;
mod align_three_pair_capture_takes_six_picks_and_bui;
mod entity;
pub(crate) use align3d::{
    align3d_capture_takes_six_picks_and_builds_the_grouped_points_payload,
    align3d_is_work_only_and_refused_in_viewer,
};
pub(crate) use align_three_pair_capture_takes_six_picks_and_bui::{
    align_pair_count_changes_replan_the_live_capture_only_when_they_fit,
    align_three_pair_capture_takes_six_picks_and_builds_the_grouped_payload,
    align_two_pair_default_does_not_capture_a_third_pair,
};
pub(crate) use entity::{
    align_capture_maps_the_four_points_to_the_payload, align_confirm_at_three_points_is_refused,
    align_is_work_only_and_refused_in_viewer,
    align_one_pair_capture_is_a_pure_move_about_the_pair_delta,
    align_result_survives_the_production_save_path, capture_four, dxf_entities, dxf_line_is,
    dxf_pairs, entity, fixture, group, reference, set_pairs, undo_depth,
};
