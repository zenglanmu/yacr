//! Writing a face's boundary loops into the record: edges, vertices, pcurves.
//!
//! One use per oriented edge, in the record's canonical walk order (backwards
//! through a loop whose first side is reversed), with the edge and vertex records
//! created on first sight.
//!
//! The writer runs in two phases because a face's pcurves depend on what its
//! surface is:
//!
//! 1. [`write_loops`] writes the **geometry** — edges, vertices and the loop's
//!    oriented uses — and returns them as [`RawUse`]s. It needs no frame.
//! 2. the caller finishes the loops with [`plane_loops`] (the exact `(u, v)`
//!    image of a line segment, or the exact projection of an arc's own NURBS
//!    form) or [`surface_loops`] (every use's pcurve from
//!    `solidcore_ops::pcurve::pcurves_within`, which has exact closed forms only
//!    and fits nothing).
//!
//! A line use on a plane gets the exact degree-1 `(u, v)` spline of its segment;
//! an arc or a full circle gets the exact projection of its own NURBS form (see
//! [`super::arc`]). A curved face's uses get whatever the kernel's exact-pcurve
//! call proves; a miss is a named refusal ([`PCURVE_NOT_EXACT`]), never a fitted
//! or plane-assumed trim.

#![allow(unused_imports, unused_macros)]
use std::collections::HashMap;

use cad_domain::{BrepCurve, BrepFace, Point3};
use solidcore_ops::pcurve::EdgeUse;
use solidcore_record::brep::{
    Brep as Record, Curve, Curve2, Edge, EdgeUseRef, Loop, OrientedEdge, Surface, Vertex,
};

use super::arc::{arc_pcurve, authored_segment};
use super::units::{bits, record_point};
use super::{dot, sub};
use crate::error::{LiftRefusal, PCURVE_NOT_EXACT};

mod plane_frame;
mod uv_line;
pub(crate) use plane_frame::{
    edge_use, plane_loops, surface_loops, verify_pcurves, vertex, write_loops, ArcEdge, Authored,
    CircleEdge, PlaneFrame, RawUse, Segment, APEX_WITHOUT_CURVE,
};
pub(crate) use uv_line::{boundary_kind, domain, list_uses, uv_line};
