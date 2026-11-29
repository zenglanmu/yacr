//! FILLET `R = 0`: the sharp corner, for every planar pair this build can intersect.
//!
//! Declared from [`super`] with an explicit `#[path]`. Pure: no database, no
//! session, no history — the command layer resolves the two picks, calls
//! [`plan_zero_radius`] and commits the returned plan in one transaction.
//!
//! ## The contract
//!
//! `R = 0` has no arc: the picked pair is trimmed to the intersection **nearest the
//! two picks** and nothing is inserted. Each participant is then cut by its own
//! documented trim rule on the pick side (the `R > 0` rule, unchanged):
//!
//! * LINE — trimmed **or extended** to the corner (the line/line form's rule);
//! * ARC — trimmed at the corner on the pick side;
//! * ELLIPSE / elliptical arc — `start`/`sweep` rewritten, never re-approximated;
//! * SPLINE — the exact B-spline sub-curve (`cad_geometry::sub_curve`);
//! * CIRCLE — **never trimmed**. See "Circles" below.
//!
//! Nearest-pick score is `|corner − pick₁| + |corner − pick₂|`, the same rule the
//! curve↔curve and ellipse forms use for their candidates. An exact tie keeps the
//! first intersection in a deterministic order.
//!
//! ## Where the intersections come from
//!
//! Two sources, both already used by other commands:
//!
//! * **LINE/CIRCLE/ARC pairs** — [`cad_geometry::DefaultGeometryEngine`]'s
//!   `intersect_local`, the same call TRIM/EXTEND make: analytic conic/conic and
//!   conic/segment solutions (`cad_geometry::intersect`), so the corner is exact
//!   and an ARC/ARC or LINE/ARC pair only reports crossings inside both stored
//!   spans. The LINE side is first widened to a probe on its own infinite line
//!   (the reach rule of `trim_cuts::line_probe`, restated in [`line_probe`] because
//!   FILLET has one other object instead of a boundary set), because the `R = 0`
//!   contract is "trimmed **or extended** until they intersect".
//! * **Pairs containing an ELLIPSE or SPLINE** — the same one-parameter residual
//!   scan the `R > 0` numeric forms use ([`super::corner_roots`] + the shared
//!   participant's `signed` carrier function), driven by the ellipse/spline's own
//!   parameter. This is deliberate: `cad_geometry`'s analytic conic intersection has
//!   no ellipse↔(circle/arc/ellipse) arm, so the engine would answer those pairs
//!   with its documented **sampled** fallback (chord-height accurate), while the
//!   residual scan bisects to the parameter tolerance on the driver curve. A
//!   SPLINE↔SPLINE pair has no signed carrier on either side, so its crossings are
//!   the minima of the point-to-curve distance, refined by a golden-section search
//!   and accepted within [`NUMERIC_RELATIVE`] of the point scale (declared numeric,
//!   not exact — the same statement the spline form makes).
//!
//! ## Circles
//!
//! A CIRCLE is a **closed** curve: it has no ends, so cutting it at **one** point is
//! the identity (the pick-side piece is the whole circle, `sweep = 2π`) — the same
//! reason TRIM refuses to leave an arc when a closed target has fewer than two cuts.
//! An `R > 0` fillet therefore meets a circle tangentially and leaves it whole, and
//! a circle paired with a line/arc/ellipse/spline at `R = 0` is likewise untouched:
//! the corner is written on the other object.
//!
//! A pair of **two circles** is the one case that gives a circle *two* crossings, and
//! then the pick-side piece between them is a genuine arc. That case goes through
//! TRIM's own two-cut plan — `TargetCurve`'s CIRCLE → full-turn-ARC target,
//! `plan_trim` with its `periodic_piece` pick-side rule and `with_span` rewrite —
//! and **both** circles are replaced by arcs in place
//! ([`GeometryUpdate::CircleToArc`]): the entity keeps its centre/normal/radius, id,
//! layer, space, draw order and source `type_key`, exactly the in-place CIRCLE→ARC
//! change TRIM already makes. Tangent circles (one crossing) and disjoint circles
//! have no pick-side piece and keep named refusals
//! (`FILLET.tangent_circles` / `FILLET.no_corner_intersection`).
//!
//! ## Refusals (all named, all before the first write)
//!
//! `FILLET.trim_off_no_arc` (with trim off the sharp corner creates nothing),
//! `FILLET.not_coplanar`, `FILLET.no_corner_intersection` (the picked objects do not
//! meet; a SPLINE is never extended past its knot domain and an ARC/ELLIPSE is
//! never extended either), `FILLET.tangent_circles` (one crossing: a single cut
//! leaves a closed circle whole), `FILLET.circle_arc_conversion` (the CIRCLE→ARC
//! rewrite itself refused), `FILLET.pick_at_tangent` (the pick selects no side of
//! the corner), `FILLET.tangent_outside_arc` / `FILLET.pick_outside_arc` /
//! `FILLET.pick_outside_ellipse` (a picked span that cannot host the corner),
//! `FILLET.degenerate_spline`, `FILLET.no_trim_at_zero_radius`.

#![allow(unused_imports, unused_macros)]
use super::super::helpers::distance;
use super::super::*;
use super::corner_ellipse::{trim_ellipse, EllipseCurve};
use super::corner_geometry::{
    pt, retarget_pick_side, trim_arc_to, Curve, GeometryUpdate, TwoLinePlan,
};
use super::corner_participant::Other;
use super::corner_roots::{minimise_scalar, scan_roots};
use super::corner_spline::SplineCurve;
use cad_geometry::{add, length, scale, sub, DefaultGeometryEngine, GeometryEngine};

mod corner_sharp_carrier;
mod corner_sharp_samples;
pub(crate) use corner_sharp_carrier::{
    carrier, conic_trim, conic_z_extent, distance_corner_minima, line_probe, numeric_acceptance,
    push_corner, score_order,
};
pub(crate) use corner_sharp_samples::{
    circle_pair_corner, conic_corner, cut_circle, plan_zero_radius, profile_corner, Corner,
    Profile, CORNER_ITERATIONS, NUMERIC_RELATIVE, SAMPLES,
};
