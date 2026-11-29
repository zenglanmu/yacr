//! Typed-argument and vocabulary contracts for the dimension commands
//! (`DIMSPACE` plus the 2026-11-07 editing batch `DIMSTYLE`/`-DIMSTYLE`,
//! `DIMTEDIT`, `DIMEDIT`, `DIMOVERRIDE`, `DIMJOGLINE`, and the argument-free
//! `DIMREGEN`/`DIMDISASSOCIATE`/`QDIM`/`DIMBREAK`).

#![allow(unused_imports, unused_macros)]
use super::super::super::*;
use super::super::test_support::*;
use cad_app::{DimEditCommand, DimJogLineCommand, DimStyleCommand, DimTextEditCommand};
use cad_db::{DbEntity, DbObject, DrawingDatabaseBuilder, Layer, Layout};
use cad_domain::{
    DatabaseId, DimStyleId, DimensionDefinition, DimensionGeometry, DimensionKind, DimensionPoints,
    LayerId, LayoutId, ObjectId, Revision, SpaceId, StyleId,
};

use cad_app::{QDimMode, QDimSnap};
use cad_domain::Point3;

use crate::session::commands::{
    ARGUMENT_SELECTORS, DIMEDIT_SELECTOR, DIMJOGLINE_SELECTOR, DIMOVERRIDE_SELECTOR,
    DIMSPACE_SELECTOR, DIMSTYLE_SELECTOR, DIMTEDIT_SELECTOR, QDIM_SELECTOR,
};
use crate::session::dim_arguments::{
    invalid_dimspace_argument_reason, parse_dimedit_argument, parse_dimjogline_argument,
    parse_dimoverride_argument, parse_dimspace_argument, parse_dimstyle_argument,
    parse_dimtedit_argument, parse_qdim_argument,
};

mod every_argument_selector_is_admitted;
mod select;
pub(crate) use every_argument_selector_is_admitted::{
    dash_dimstyle_is_the_same_command_path, dimedit_grammar_is_text_reset_home_rotate_or_oblique,
    dimension_batch_selectors_normalize, dimension_entity, dimension_session,
    dimjogline_grammar_is_add_point_or_remove, dimoverride_grammar_is_variable_plus_verbatim_value,
    dimspace_grammar_is_one_positive_spacing,
    dimstyle_grammar_covers_the_reports_and_every_write_form,
    dimtedit_grammar_is_move_justify_home_or_angle, every_argument_selector_is_admitted,
    only_the_four_writing_edits_require_work_mode, point,
    qdim_grammar_covers_every_documented_mode_and_option,
};
pub(crate) use select::{
    dash_dimstyle_shares_every_option_with_the_canonical_selector, dim_style_names,
    dim_style_text_height, dimension_line, dimension_text_rotation, near_point, select,
    typed_dimedit_rotates_and_homes_the_text_of_the_selection,
    typed_dimspace_dispatches_the_explicit_spacing_and_bare_stays_auto,
    typed_dimspace_refuses_bad_spacing_by_name_and_changes_nothing,
    typed_dimspace_zero_aligns_the_targets_on_the_base_line,
    typed_dimtedit_oblique_reaches_the_named_refusal_and_writes_nothing,
};
