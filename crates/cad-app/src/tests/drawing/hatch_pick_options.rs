//! HATCH **Pick points** creation-time boundary options contract tests.
//!
//! Pins the P0 boundary set, Remove boundaries (`excluded`) and Add boundaries
//! (`additions`) behaviour on the one `HatchPoints` resolve/create pipeline:
//! discovered candidates carry source entity ids, a boundary set filters the
//! pick-point sources (never Select Objects, never a whole-drawing fallback),
//! removal excludes sources **before** re-discovery (source entities retained),
//! additions merge whole closed loops, and invalid refs/conflicts refuse by name
//! with no transaction.

#![allow(unused_imports, unused_macros)]
use super::*;

use crate::command_id::hatch::HatchPickOption;
use cad_domain::InstancePath;

use super::hatch::{circle, entity_count, filled_area, square, the_hatch, undo_depth};
use super::hatch_internal_point::{line_rectangle, point_app};
use crate::command_id::hatch::HatchPickOptions;
use crate::selection::model_ref;
include!("boundary_set.rs");
include!("hatch_pick_capture.rs");
