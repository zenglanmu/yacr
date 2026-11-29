//! ARRAYRECT / ARRAYPOLAR / ARRAYPATH edit commands (ADR 0016 decision D).
//!
//! All three commands insert **independent copies** of the current selection using
//! the existing N-copies-in-one-transaction shape (`copy_entities`/`mirror_selection`):
//! every copy is a fresh entity, the sources are **retained**, and the whole array
//! is one transaction with one undo step. There is **no** second insertion path and
//! no associativity (AutoCAD's associative array model is NOT IMPLEMENTED — the
//! project has no associative object/grip mechanism).
//!
//! ARRAYPATH v1 is the 2D **path** array: the first payload ref is the path and
//! every remaining ref is an item, copied to equal arc-length positions along
//! that path (see [`Application::array_path`]). `count` is the number of
//! **copies**; the N source objects stay, and position 0 can coincide with a
//! retained source whose anchor equals the path start. A periodic path (CIRCLE,
//! full-turn ARC/ELLIPSE, closed LWPOLYLINE) uses `i / count` so the seam is
//! never duplicated.
//!
//! The placement maths are our **declared** rules (AutoCAD's exact base-point
//! placement is unverified); they are documented here and pinned by the contract
//! tests. The one rule that deliberately follows AutoCAD's documented semantics is
//! ARRAYPOLAR's fill/items relationship (`fill / (items − 1)` over a partial fill,
//! `fill / items` over a full turn — see [`Application::array_polar`]).
//!
//! Every input is validated before any write, so a refusal changes nothing (the
//! database transaction is all-or-nothing and no history is recorded).

#![allow(unused_imports, unused_macros)]
use super::*;

use cad_db::BoundsAccumulator;

use crate::draw_tool::{rotation_transform, ToolParameter, ToolValue};

mod array_no_copies_diagnostic;
mod array_path;
mod max_array_entities;
pub(crate) use array_no_copies_diagnostic::{
    array_no_copies_diagnostic, array_path_anchor, array_path_diagnostic,
    array_path_no_plane_tangent,
};
pub(crate) use array_path::{
    array_copy, array_count, array_diagnostic, array_fill_angle, array_flag, array_spacing,
    array_transform_refusal, check_array_cap, next_draw_order, push_array_style_diagnostic,
    selection_lower_left,
};
pub use max_array_entities::MAX_ARRAY_ENTITIES;
pub(crate) use max_array_entities::{FULL_TURN_DEGREES, MIN_ARRAY_RADIUS};
