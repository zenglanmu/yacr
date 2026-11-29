//! `HATCHSETBOUNDARY` (rebuild the hatch loops from selected closed entities) and
//! `HATCHSETORIGIN` (place the pattern's absolute origin).
//!
//! Boundary loops use the same OCS projection and the same closed shapes as the
//! existing HATCH/BOUNDARY path; the rebuild goes through
//! [`cad_domain::HatchGeometry::new`] so the fill display is derived, never hand
//! edited.
//!
//! `HATCHSETORIGIN <x> <y>` writes the same stored field `HATCHEDIT ORIGIN` writes
//! (`HatchGeometry::pattern_origin`, the phase displacement of the definition
//! rows) but resolves the point differently: its argument is the pattern's
//! **absolute** origin, so the displacement is derived from the rows instead of
//! being taken verbatim. See [`Application::hatch_set_origin`].

#![allow(unused_imports, unused_macros)]
use super::super::hatch_boundary::plane_projection;
use super::super::hatch_edit::fill_kind;
use super::*;

mod boundary_loop;
mod ellipse_segments;
pub(crate) use boundary_loop::{
    add, boundary_loop, cross, dot, length, require_on_plane, require_parallel_normal, scale, sub,
    unit,
};
pub(crate) use ellipse_segments::{ELLIPSE_SEGMENTS, PLANE_TOLERANCE};
