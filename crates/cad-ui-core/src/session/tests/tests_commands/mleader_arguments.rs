//! `MLEDIT` / `-MLEDIT` / `MLEADER` / `MLEADERALIGN` / `MLEADEREDIT` /
//! `TOLERANCE` typed-argument grammars.
//!
//! The parsers are pure and strict; the command layer is the authority for every
//! semantic refusal (`mledit.*`, `mleader.*`, `mleaderalign.*`, `mleaderedit.*`,
//! `tolerance.*`). These tests pin the admitted token shapes and prove every
//! selector is an argument selector (`MLEADERCOLLECT` deliberately is not). The
//! `MLEADER` angle constraint takes one of the three stored modes; a numeric
//! rotation and an unknown mode are pinned as *named* refusals, never silent
//! drops.

#![allow(unused_imports, unused_macros)]
use crate::session::commands::{
    parse_mleader_argument, parse_mleaderalign_argument, parse_mleaderedit_argument,
    parse_mledit_argument, parse_tolerance_argument, MLeaderCreateInput, MLeaderParseError,
    MLeaderTextAngleError, ARGUMENT_SELECTORS, DASH_MLEDIT_SELECTOR, MLEADERALIGN_SELECTOR,
    MLEADEREDIT_SELECTOR, MLEADER_SELECTOR, MLEDIT_SELECTOR, TOLERANCE_SELECTOR,
};
use cad_app::{
    MLeaderAlignCommand, MLeaderAlignMode, MLeaderAttachment, MLeaderContentSpec,
    MLeaderEditAction, MLeaderEditCommand, MLeaderLineOverrideField, MlEditCommand, MlEditMode,
    ToleranceCommand,
};
use cad_domain::{MLeaderContent, MLeaderPathType, MLeaderTextAngle, Point3};

use super::super::super::*;
use super::super::test_support::*;

mod fresh_session;
mod typed_tolerance_dispatches_a_real_frame;
pub(crate) use fresh_session::{
    every_typed_selector_is_an_argument_selector_and_the_bare_forms_are_not, fresh_session,
    mleader_argument_is_the_creation_line_with_an_optional_option_prefix,
    mleader_argument_path_takes_a_bounded_multi_vertex_point_list,
    mleaderalign_argument_distributes_or_builds_a_column_grid,
    mleaderalign_argument_is_a_mode_and_an_optional_positive_spacing,
    mleaderedit_argument_adds_and_removes_single_vertices,
    mleaderedit_argument_adds_at_a_point_or_removes_a_zero_based_index,
    mleaderedit_argument_sets_and_clears_one_lines_own_overrides,
    mleaderedit_argument_text_takes_the_annotation_remainder,
    mledit_argument_is_an_option_plus_the_pick_or_the_band, point,
    tolerance_argument_is_a_corner_and_the_text_remainder,
};
pub(crate) use typed_tolerance_dispatches_a_real_frame::{
    typed_mleader_content_selects_the_tolerance_kind_and_refuses_an_unknown_block,
    typed_mleader_creates_a_leader_and_refuses_an_unstorable_angle,
    typed_mleader_path_creates_multi_vertex_line_and_spline_leaders,
    typed_mleaderedit_text_replaces_the_annotation_in_one_undo_step,
    typed_selectors_reach_the_command_layer_with_named_refusals,
    typed_tolerance_dispatches_a_real_frame,
};
