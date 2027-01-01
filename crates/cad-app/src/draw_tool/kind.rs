//! The drawing/editing kind catalogue: kinds, arities, keys, labels and the
//! per-kind metadata the capture state machine reads.
//!
//! Split out of [`super`] to keep the state-machine module inside the code-size
//! limit. Every item here is re-exported by [`super`] under its original name,
//! so `crate::draw_tool::DrawToolKind`, `crate::draw_tool::PointArity` and the
//! crate-root re-exports are unchanged.

#![allow(unused_imports, unused_macros)]
mod command;
mod definition;

/// The drawing/editing operation a tool captures for — see the
/// [`definition`] submodule for the variant catalogue and each kind's documented
/// subset.
pub use definition::DrawToolKind;

mod extended_point_count;
mod label;
mod point_arity;
mod slice_plane;
pub use point_arity::{CaptureStep, PointArity};
pub use slice_plane::{slice_plane_pick_points, slice_plane_points, SlicePlane};
