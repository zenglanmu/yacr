//! Exact cross-ring intersection for `HOLE FACE` ring topology.
//!
//! The cross-ring topology tests used to compare the sampled polygon edges of
//! two rings. Sampling a full circle into 64 chords understates its boundary by
//! the sagitta `r·(1 − cos(π/64))`: an inner circle that lies inside the thin
//! sliver between an outer circle and its inscribed 64-gon can therefore touch
//! the sampled outer polygon although the true curves are `0.005` apart.
//! [`exact_rings_intersect`] answers the same question on the true curves for
//! loops made of `Line`/`Circle`/`Arc` edges.
//!
//! Every edge is projected into the same 2D face frame the sampler, the exact
//! area/centroid (`face_area`), the exact membership (`face_inside`) and the
//! exact boundary distance (`face_distance`) use:
//!
//! * `Line { start, end }` → the two 2D endpoints;
//! * `Circle { center, normal, radius, .. }` → the 2D centre and the scaled
//!   radius (`radius × placement.scale`); the mapped normal must be aligned
//!   with the face normal (otherwise the projection is not a circle);
//! * `Arc { center, normal, u_dir, radius, start, end }` → the 2D centre,
//!   radius, start angle and the signed sweep in the 2D traversal direction,
//!   built from [`super::arc_angles`] and
//!   [`super::face_area::curve_direction_sign`] exactly like `face_inside`,
//!   `face_area` and `face_distance`.
//!
//! Edge pair rules (all distances and parameters are measured with the
//! absolute tolerance [`INTERSECT_EPSILON`] = `1e-9`; an angular span compares
//! with the equivalent `1e-9 / radius` radians, and a segment parameter with
//! `1e-9 / length`):
//!
//! * **Line–Line**: the closed segments intersect when they cross properly
//!   (parameters within `[0, 1]` expanded by the tolerance), when they are
//!   collinear and their projected intervals overlap, or when an endpoint lies
//!   on the other segment (endpoint touch, T-junction).
//! * **Line–Circle/Arc**: the distance from the circle centre to the line is
//!   compared with the radius (within tolerance); the two foot-relative
//!   parameters `t = t0 ± sqrt(r² − d²)/length` are kept when they fall in the
//!   segment `[0, 1]`. A tangent line (`d ≈ r`) yields the single tangent
//!   point. For an arc the candidate point must also lie in the arc's closed
//!   angular span (or within tolerance of an endpoint).
//! * **Circle/Arc–Circle/Arc**: with centres `d` apart, `d > r1 + r2 + ε` or
//!   `d < |r1 − r2| − ε` is empty (separate or nested); `d ≈ 0` with equal
//!   radii is the same circle (a full circle overlaps anything on it, two arcs
//!   overlap when either arc has an endpoint in the other's closed span) and
//!   `d ≈ 0` with different radii is empty; otherwise the standard two-point
//!   formula applies, each point filtered by the arcs' closed spans. A
//!   near-tangent circle pair (within the tolerance of external or internal
//!   tangency) counts as intersecting when the tangency point lies in both
//!   spans.
//! * **Endpoint cover**: besides the analytic solutions, for each pair the two
//!   endpoints of a `Line` or `Arc` (a full circle has none) are tested against
//!   the other curve as "distance ≤ ε and, for an arc, in its closed span or
//!   within ε of an endpoint". This makes endpoint touches and T-junctions
//!   robust regardless of the analytic branch's rounding.
//!
//! Any edge pair intersecting is `Some(true)`; if every pair is disjoint the
//! result is `Some(false)`. A loop that is empty, or contains an edge without an
//! exact 2D line/circle/arc description (`Unsupported`, a mapped circular
//! normal not aligned with the face normal, a degenerate frame/radius/arc, a
//! non-finite coordinate), has no exact answer: the helper returns `None` and
//! the caller falls back to the sampled polygon `rings_intersect`.
//!
//! [`exact_ring_self_intersects`] applies the same edge-pair predicates to one
//! loop on its true curves. A ring of `Line`/`Circle`/`Arc` edges is simple
//! when no two non-adjacent edges intersect (the same closed-curve predicate:
//! crossings, endpoint touches, T-junctions, collinear overlaps, tangency and
//! coincident circle arcs) and two adjacent edges meet only at their shared
//! endpoint(s). Adjacent-edge contacts are decided point by point against the
//! true curves: any intersection point farther than `INTERSECT_EPSILON` from
//! every common endpoint of the pair is a self-intersection (a second
//! line–arc crossing, two arcs meeting again away from the shared vertex, or
//! collinear overlap/fold-back). A single-edge full circle or proper arc is
//! simple; `arc_angles` always yields a sweep in `(0, 2π)` and rejects a
//! full-turn arc as `NotProper`, so `edge_to_2d` never produces a sweep above
//! `2π` and the oversized-sweep branch is defensive. The same `None` rule
//! applies when any edge has no exact 2D description.

use cad_domain::{BrepCurve, BrepLoop};

use super::face_area::curve_direction_sign;
use super::face_distance::{map_point, map_radius, FaceFrame};
use super::{arc_angles, frame_from, point_to_segment};
include!("intersect_epsilon.rs");
include!("line_circle.rs");
