//! Record → neutral B-rep.
//!
//! The record stores one entry per logical use (a face can appear twice, each
//! side once) and an edge can be used by one or two loops. This direction picks
//! the **bounded, non-void regions' shells** and maps their oriented faces; the
//! infinite region and any void region are not body geometry here.
//!
//! Two normalisations are needed because the neutral model is coarser than the
//! record:
//!
//! - a cylindrical/cone lateral face is stored with its seam edges as ordinary
//!   loop uses, while [`cad_domain::BrepSurface::Cylinder`] is bounded by one
//!   full circle per loop, so the seam lines are verified (they must lie on the
//!   surface) and dropped, and the circles become one loop each. That shape is
//!   what the display tessellator draws a strip from, so it is preserved — but a
//!   **trimmed** side face (bounded by arcs) is not that shape and is mapped
//!   **literally** instead of refused, which lifts and measures it while leaving
//!   its display partial;
//! - a sphere or a torus is stored as one face with seam-only boundary, while
//!   the neutral model expects a **loop-less** face covering the whole surface,
//!   so the boundary is verified to be seam-only (a trimmed face is refused, not
//!   drawn as a full primitive) and dropped.
//!
//! A planar face maps literally, one curve per oriented edge; an **open** circle
//! edge (whose two vertices differ) becomes a [`cad_domain::BrepCurve::Arc`] when
//! both vertices lie on the circle, oriented so its sweep runs counter-clockwise
//! about its own normal. The body's tolerance is the record's (`Some` only when
//! the record states a positive finite one); the record has no per-face
//! tolerance, so faces stay `None`.
//!
//! A **form** surface (the record's `Spline`/`RationalSpline` label) maps to
//! [`cad_domain::BrepSurface::Nurbs`], copied bit-for-bit, and its loops map
//! literally like a plane's — but the curves still have to be ones this build
//! carries, so a spline/ellipse boundary is refused at the **curve**, with the
//! existing named code, not given a new curve variant. The face's `(u, v)` box
//! comes from `Face.domain` alone; it is the only source of it, and every mapped
//! face carries it.
//!
//! Everything not mapped is a typed refusal with
//! [`LIFT_UNSUPPORTED`](crate::LIFT_UNSUPPORTED) — never a guessed surface.

#![allow(unused_imports, unused_macros)]
use std::collections::BTreeSet;

use cad_domain::{BrepCurve, BrepData, BrepFace, BrepLoop, BrepShell, BrepSurface, Point3};
use solidcore_record::brep::{Brep as Record, Edge, Face, Loop, OrientedFace, Shell};

use super::curve;
use super::surface;
use super::units::point;
use super::{add, dot, length, mul, normalize, sub};
use crate::error::LiftRefusal;

mod edge_uses;
mod sphere_loops;
#[cfg(test)]
mod tests;
pub(crate) use edge_uses::{
    cone_loops, cylinder_loops, face_of, from_record, literal_loops, shell_of, tolerance, EdgeUses,
};
pub(crate) use sphere_loops::{sphere_loops, torus_loops};
