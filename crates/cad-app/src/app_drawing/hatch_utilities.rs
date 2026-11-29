//! `HATCHGENERATEBOUNDARY` and `HATCHTOBACK` (AutoCAD 2026 hatch utilities).
//!
//! Two Work-only commands that act on stored hatch entities without changing the
//! hatches' geometry:
//!
//! * [`crate::CommandId::HatchGenerateBoundary`] — create one **non-associative**
//!   closed polyline per hatch loop around the selected hatches, on each hatch's
//!   own layer and space, in one transaction / one undo step. The source hatches
//!   are retained.
//! * [`crate::CommandId::HatchToBack`] — move every hatch behind every non-hatch
//!   object **of its own draw-order scope** (model space, one paper layout, or
//!   one block definition) by rewriting only the stored `draw_order`, in one
//!   transaction / one undo step.
//!
//! Both handlers validate their whole input before staging anything, so a refusal
//! leaves the database revision, the history depth and the ID allocator untouched.
//! The long-form contracts live in `crate::command_id::hatch_generate_boundary`
//! and `crate::command_id::hatch_to_back`.
//!
//! The AutoCAD `.pat` pattern library lives in [`super::hatch_pattern`].

#![allow(unused_imports, unused_macros)]
use super::*;

mod hatch_generate_boundary;
mod plan_scope_behind;
pub(crate) use hatch_generate_boundary::{describe, is_hatch, DrawOrderScope, ScopeReport};
pub(crate) use plan_scope_behind::{
    boundary_polyline, loop_world_ring, not_addressable, order_exhausted, plan_scope_behind,
    refusal, unchanged_outcome,
};
