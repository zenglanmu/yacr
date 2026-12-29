//! Exact extreme-fibre and plastic-modulus integration for HATCH boundary loops.
//!
//! Every boundary edge is a straight line, a circular arc, or an elliptical arc.
//! Splitting that boundary against the centroidal/equal-area line `q = split` and
//! integrating the kept halves analytically gives `A_above` and `∫ q dA` above the
//! line; the split segment itself contributes nothing because `q − split = 0` on
//! it. From those two quantities the plastic modulus is
//!
//! `Z = 2·M_above + split·(A_total − 2·A_above) − M_total`.
//!
//! The same boundary integrals give the exact area/first/second moments of the
//! loop (used when the source edges are analytic but the stored points were
//! sampled). Loops carry a `weight` (`+1` outer, `-1` hole, times the stored
//! winding sign) so a holed hatch subtracts its island exactly.

#![allow(unused_imports, unused_macros)]
use super::*;
use cad_domain::BoundaryEdge;
use cad_geometry::{bulged_ring_moments, PlanarMoments};
include!("arc_loop.rs");
include!("raw_signed.rs");
