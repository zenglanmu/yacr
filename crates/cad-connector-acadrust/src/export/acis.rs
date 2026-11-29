//! Exact ACIS writer for the planar subset of a neutral B-rep.
//!
//! This is the **only** place the exporter builds an ACIS document. It is
//! deliberately narrow and refuses everything it cannot represent exactly:
//!
//! * exactly **one** shell of faces (a void would be a second shell);
//! * every face supported by a plane (`BrepSurface::Plane` only);
//! * every loop segment a straight line (`BrepCurve::Line` only);
//! * a **proper** similarity placement (no shear, no mirror), baked into the
//!   points and surface frames rather than written as a `transform` record.
//!
//! Anything else is an [`AcisWriteRefusal`] with a stable code, so the caller
//! falls back to the POLYFACE display cache and names the reason instead of
//! inventing a payload.
//!
//! A **reflection** (`det < 0`) is refused rather than written: mirroring the
//! points alone would invert the shell (its outward normals would point into the
//! material), and negating the plane normals instead is a second convention the
//! reader would have to agree with. A negative scale is a `Placement` refusal,
//! like shear.
//!
//! ## Topology built here
//!
//! `body → lump → shell → face → loop → coedge → edge → vertex → point`, with
//! one plane surface per face, one straight curve per geometric edge, and one
//! vertex per geometric point. Geometric edges are welded across the two faces
//! that share them (each edge has exactly two coedges, one partner each) and a
//! closed two-manifold shell is required: an edge used once (an open sheet) or
//! more than twice (non-manifold) is refused, never written half-linked.
//!
//! The face sense is the B-rep's own `reversed` flag, the coedge sense is the
//! loop's direction relative to its (canonical, first-use) edge direction, and
//! sidedness is `single` because only a closed shell is written.
//!
//! Every loop is also checked against its face's **baked natural normal**: the
//! loop's Newell vector must lie along the plane normal, with the sign the face
//! sense requires (a `forward` face winds counter-clockwise about the normal, a
//! `reversed` one about its negative). A single inverted face — one lone loop
//! wound the wrong way — is refused here instead of being written as an
//! inside-out shell.
//!
//! **Evidence boundary**: the payload is read back by this crate's own SAT/SAB
//! reader only. No third-party CAD application was used to verify it.
//!
//! The result is a [`SatDocument`] carrying the caller's ACIS version. A R2010
//! DXF serialises it as ACIS 7.0 SAT text and carries it inline; a R2013/R2018
//! DXF and a DWG serialise the *same* document with `SabWriter` (SAB, or ASM for
//! version 21800) and attach it as a binary blob. Every encoding comes from this
//! one document, so the reachable subset is identical for every combination.

#![allow(unused_imports, unused_macros)]
use std::collections::HashMap;

use acadrust::entities::acis::{
    SatDocument, SatHeader, SatPointer, SatRecord, SatToken, Sense, Sidedness,
};
use cad_domain::{BrepCurve, BrepData, BrepFace, BrepPlacement, BrepSurface, Point3};

use super::AcisVersion;

mod acis_write_refusal;
mod brep_to_sat;
mod edge_record;
pub(crate) use acis_write_refusal::AcisWriteRefusal;
pub(crate) use brep_to_sat::brep_to_sat;
pub(crate) use edge_record::{
    check_face_orientation, check_placement, dot, finite, invalid, length, loop_signed_area,
    newell, normalized, sub, unit, BuiltFace, BuiltLoop, EdgeRecord, PointWelder, SurfaceRecord,
};
