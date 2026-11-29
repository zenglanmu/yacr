//! Pure geometry for FILLET with an ELLIPSE participant.
//!
//! Declared with an explicit `#[path]` beside the analytic curve↔curve and
//! line↔circle planners so no file outgrows the 1000-line ceiling. Everything
//! here is pure: the command layer resolves the picks, calls
//! [`plan_fillet_with_ellipse`] and commits the returned plan in one transaction.
//!
//! ## Construction (declared v1)
//!
//! The fillet centre is the one-parameter family `P(θ) ± R·n(θ)` of the picked
//! ellipse. A root of `distance(centre, other) − R` is a circle of radius `R`
//! tangent to both participants. Roots are bracketed by a dense parameter scan:
//! a sign change is bisected, and a **tangential** solution (where the residual
//! only touches zero) is located by Newton on `residual′ = 0`, which is
//! transverse and therefore accurate to machine precision. An alternating
//! projection then polishes both tangency points exactly. The candidate nearest
//! the two picks wins; an exact score tie keeps the first candidate, so the
//! winner is deterministic.
//!
//! Only the `+Z` work plane is implemented (the ellipse frame is built from the
//! stored normal). The elliptical arc is trimmed by rewriting its parametric
//! `start`/`sweep`; a CIRCLE is never trimmed, a LINE is retargeted on the pick
//! side and an ARC is trimmed at the tangent point. `R = 0` is not this form's job:
//! it is the sharp corner, planned by [`super::corner_sharp`].
//!
//! **Declared rule**: a LINE participant's tangent must lie on the picked finite
//! segment (in both trim modes), and an ARC/elliptical-arc participant's tangent
//! must lie on its picked span. A candidate that would touch a carrier outside
//! the picked object is never committed (`FILLET.tangent_outside_arc`), matching
//! the analytic curve↔curve rule.
//!
//! The parameter scan itself lives in [`super::corner_roots`]: the SPLINE form
//! ([`super::corner_spline`]) has the same structure with a different driver
//! curve, so bracketing and refinement are shared instead of duplicated.

#![allow(unused_imports, unused_macros)]
use super::super::helpers::{distance, is_finite_point, normalize_signed};
use super::super::*;
use super::corner_geometry::{
    arc, arc_position, retarget_pick_side, trim_arc_to, Curve, GeometryUpdate, TwoLinePlan,
};
use super::corner_roots::scan_roots;
use cad_geometry::{add, dot, length, scale, sub};

mod corner_ellipse_ellipse_candidate;
mod corner_ellipse_refine_closest_parameter;
pub(crate) use corner_ellipse_ellipse_candidate::{
    closest_on_ellipse, ellipse_accepts, trim_ellipse, ClosestPoint, EllipseCandidate,
    EllipseCurve, Participant,
};
pub(crate) use corner_ellipse_refine_closest_parameter::{
    ellipse_candidate, ellipse_residual, plan_fillet_with_ellipse, refine_closest_parameter,
};
