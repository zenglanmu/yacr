//! Wave 9 real-edit contracts: `BLEND`, `BREAKLINE` and `ARCTEXT`, plus the
//! `ARRAY` router report and the stable named refusals.
//!
//! A real edit must create exactly the declared entity and commit exactly one
//! transaction / one undo step. A refusal must write nothing, bump no revision
//! and record no history.

#![allow(unused_imports, unused_macros)]
use super::*;
use cad_db::{DbEntity, DbObject, DrawingDatabaseBuilder, Layer};

mod arctext_refusals_are_named_and_write_nothing;
mod p3;
pub(crate) use arctext_refusals_are_named_and_write_nothing::{
    arctext_is_work_only, arctext_refusals_are_named_and_write_nothing,
};
pub(crate) use p3::{
    app_with, approx, approx_point, arc,
    arctext_places_one_text_per_character_at_equal_angular_steps,
    array_without_a_payload_reports_the_two_planners_and_writes_nothing,
    blend_and_breakline_are_work_only, blend_bridges_two_lines_with_one_cubic_spline,
    blend_requires_exactly_two_open_curves,
    breakline_creates_one_open_polyline_with_the_declared_symbol,
    breakline_refuses_coincident_points_without_change, execute, line, model_entities, p3,
    revision, select, text_at, undo_depth,
    wave9_draw_refusals_answer_with_their_exact_stable_reason, REFUSALS,
};
