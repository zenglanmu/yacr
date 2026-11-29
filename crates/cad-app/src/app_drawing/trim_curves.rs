//! Parametric cut resolution shared by TRIM and EXTEND.
//!
//! One abstraction over the parameter domains: a LINE uses its own `t ∈ [0, 1]`
//! span, an ARC uses `u ∈ [0, 1]` across its own **signed** sweep (a CIRCLE is an
//! arc with `|sweep| == TAU`, whose parameter space is periodic), and an ELLIPSE
//! uses `u ∈ [0, 1]` across its own eccentric-angle sweep (a full ELLIPSE is
//! periodic in exactly the same sense). TRIM and EXTEND both convert every
//! boundary intersection into that parameter, so there is exactly one cut
//! algorithm per domain instead of one per geometry pair.
//!
//! Cut points come from [`cad_geometry::GeometryEngine::intersect_local`], the
//! same analytic conic intersection object-snap uses; a bulged LWPOLYLINE
//! boundary is exploded into straight LINE pieces and ARC pieces (via
//! [`cad_geometry::bulge_arc_geometry`]) so an LWPOLYLINE cut is analytic too. A
//! SPLINE boundary is kept whole: it is not a conic, so its cuts come from the
//! engine's **sampled** fallback (chord tolerance `extent × 1e-4` of each operand,
//! capped at 256 segments) and are always reported in
//! [`TrimResolution::notes`]/[`ExtendResolution::notes`] rather than presented as
//! exact (see `trim_boundary::note_approximation`).
//!
//! A POLYLINE **target** is the one supported kind that is not a single
//! [`TargetCurve`]: it is a chain of LINE/ARC segments, so TRIM resolves it with
//! the shared polyline parameter model (`super::trim_polyline`, the same one
//! BREAK/DIVIDE use) and keeps the one window containing the pick, like every
//! other target here. EXTEND still refuses a POLYLINE by name
//! (`extend.target_polyline`): no polyline continuation policy exists.
//!
//! A SPLINE boundary does not take part in the closed-boundary delete rule: TRIM
//! treats the spline as an open sampled curve (its closed flag is not turned into
//! a region model) and it has no boundary plane, so no sound inside test exists.
//! That combination is an explicit `Unsupported` refusal ([`PlanRefusal`]), never a
//! fabricated containment.
//!
//! Two bounds keep the result predictable: a periodic target needs two distinct
//! cuts to leave an arc, and an ARC/ELLIPSE extends at most (but not including) a
//! **full turn** — the far end follows the target's own signed sweep, so a result
//! that reached a whole turn would be the closed curve, which has no ends.
//!
//! The pick itself is **projected** onto the target ([`TargetCurve::project_param`]):
//! the desktop host resolves the target with its own pickbox and passes the raw
//! click (snap-resolved only when object snap is on), so a click a few pixels off
//! the curve is still a pick *of* that entity by construction. Requiring the click
//! to lie on the curve would refuse the very pick the host already resolved. The
//! only pick refusals left are the genuinely ambiguous ones: a projection that
//! falls **outside** the target's own span (never silently clamped — that would
//! decide which piece to keep for the user) and a pick with no in-plane direction
//! at all on an ARC/CIRCLE/ELLIPSE (it lies on the target's own axis or centre).
//!
//! Everything here resolves to plain data: the command mutates only after a plan
//! succeeds, and a plan-level refusal changes nothing.

#![allow(unused_imports, unused_macros)]
use super::helpers::normalize_signed;
use super::trim_boundary::{note_approximation, BoundarySet};
// The cut-resolution helpers live in the sibling `trim_cuts` module (same
// behaviour); `norm_tau` is re-exported because BREAK imports it from here.
pub(super) use super::trim_cuts::norm_tau;
use super::trim_cuts::{
    collect_cuts, line_probe, pair_has_no_unique_crossing, periodic_piece, target_frame,
};
use super::trim_spline::SplineTarget;
use super::*;
use cad_geometry::{
    add, cross, dot, length, normalize, scale, sub, DefaultGeometryEngine, GeometryEngine,
};

pub(crate) mod new;
mod plan_extend;
mod project_param;
mod spline_extend_is_planned_elsewhere;
pub(crate) use plan_extend::{ellipse_frame, ellipse_minor, plan_extend};
pub(crate) use project_param::plan_trim;
pub(crate) use spline_extend_is_planned_elsewhere::{
    cut_tolerance, ExtendResolution, PlanRefusal, TargetCurve, TrimPlan, TrimResolution,
    SPLINE_EXTEND_IS_PLANNED_ELSEWHERE, TAU,
};
