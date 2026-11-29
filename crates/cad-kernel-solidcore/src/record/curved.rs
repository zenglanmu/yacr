//! The curved half of `BrepData → record`: a labelled analytic face's loop
//! geometry, its seam, and the resolution of a full circle's traversal.
//!
//! The reader normalises two shapes the record cannot express as they are:
//!
//! - a cylinder's or a cone's lateral face comes back as **one loop per full
//!   circle** (the seam lines dropped), which is what the display tessellator
//!   understands;
//! - a full sphere or torus comes back **loop-less** (its seam dropped).
//!
//! The record needs the opposite: every edge used exactly twice by chained
//! loops. So the seam is reconstructed here from the surface and its boundary —
//! the band `[lower circle, seam, upper circle, seam]` for a cylinder/cone, the
//! meridian for a sphere, the tube circle plus the outer equator for a torus.
//! Nothing is invented about the *geometry*: the seam points are the circles' own
//! reference points, and the seam of a band must be a straight generator of the
//! surface or the face is refused by name.
//!
//! A closed circle edge has one vertex, so its two uses cannot be told apart by
//! their ends; [`resolve_closed_circles`] settles them from the planar face on
//! the other side (whose loop runs counter-clockwise about its own normal) and
//! refuses a circle shared by two non-planar faces instead of guessing.
//!
//! # Two invariants of the reconstructed loops (read before touching the order)
//!
//! **The torus seam is an oriented square.** `tube(−), equator(+), tube(+),
//! equator(−)` traces the `(u, v)` square counter-clockwise, with area exactly
//! `4π²` — it is what makes the torus's outward orientation the shell's. Flip one
//! `forward` and the signed area flips with it: the kernel then reports a
//! disagreeing topology, and the failure looks like a kernel bug rather than an
//! ordering mistake. The four flags are not interchangeable.
//!
//! **The sphere seam is a zero-area bigon.** Both uses are the same meridian, so
//! the loop encloses nothing; what makes it valid is the **pole jump**: the two
//! uses' `u` values differ by exactly one period. That period is only placeable
//! because `super::surfaces::label_box` gives a sphere the full turn `[0, 2π]` —
//! `pcurves_within` places the jump by the box, so a "tightened" box would put
//! both uses in the same place and the kernel would refuse the face. Never narrow
//! that box; it is a **bounding** box (wider than the patch by construction), not
//! a tight one.

#![allow(unused_imports, unused_macros)]
use std::collections::HashMap;

use cad_domain::{BrepCurve, BrepData, BrepFace, BrepSurface, Point3};
use solidcore_record::brep::{Brep as Record, Curve, Frame, Surface};

use super::arc::{authored_segment, authored_with_seam};
use super::loops::{
    domain, write_loops, ArcEdge, CircleEdge, PlaneFrame, RawUse, Segment, APEX_WITHOUT_CURVE,
};
use super::surfaces::{self, CurvedKind, Written};
use super::units::point;
use super::{add, cross, dot, is_axis, length, mul, normalize, sub};
use crate::error::LiftRefusal;

mod apex_point;
mod pending;
mod resolve_closed_circles;
pub(crate) use apex_point::{
    align_curve, align_curved_frames, apex_point, frame_fields, seam_point, sphere_seam,
    torus_seam, Axis,
};
pub(crate) use pending::{
    apex_band, band_loops, labelled_loops, ring_loops, write_face_geometry, Pending,
};
pub(crate) use resolve_closed_circles::resolve_closed_circles;
