//! Area centroid and face-region containment for `HOLE FACE`.
//!
//! The selected planar face is bounded by one outer loop and zero or more inner
//! (hole) loops. Every loop is sampled into a closed world-space polyline
//! (`Line` contributes its start point, a full `Circle` is sampled in 64
//! chords, a proper `Arc` in `ceil(64 * sweep / 2π)` chords, and `Unsupported`
//! curves are refused unless they are the only content of the face), projected
//! into an orthonormal frame of the face plane and treated as a polygon for
//! topology and point containment. The hole-circle fit's distance check
//! measures `Line`/`Circle`/`Arc` loops against the true curves
//! (`face_distance`).
//!
//! The **area and area centroid** of each loop are integrated exactly in
//! closed form by Green's theorem for every supported curve (`Line`, `Circle`,
//! `Arc`) in the same face-plane frame (`face_area`). A loop with a curve that
//! cannot be integrated exactly falls back to the shoelace area and centroid
//! of its sampled polygon. `Unsupported` curves are still refused by
//! `sample_loop` before this point when the loop also contains sampled curves
//! (the fallback is only reachable through the helper directly).
//!
//! Ring topology is validated before the region centroid formula (the
//! degenerate-ring area checks below run first):
//!
//! * every ring must sample at least three distinct points, be finite and
//!   enclose a non-zero area (exact Green integral for supported curves, the
//!   shoelace polygon only as the fallback); otherwise `hole.face_bounds` (the
//!   pre-existing degenerate-ring code);
//! * every ring must be simple: for a ring of `Line`/`Circle`/`Arc` edges the
//!   true curves are tested (`face_intersect::exact_ring_self_intersects`) —
//!   non-adjacent edges may not intersect (proper crossings, endpoint touches,
//!   T-junctions, collinear overlaps and near-touches within `1e-9` all count),
//!   and adjacent edges may only meet at their common endpoint(s) (no second
//!   crossing, collinear overlap or fold-back). A ring with an edge without an
//!   exact 2D description falls back to the sampled polygon `ring_is_simple`
//!   (the same rules with `TOPOLOGY_EPSILON`). A self-intersecting outer loop
//!   is `hole.face_loops` with `the outer loop self-intersects`; any other
//!   self-intersecting ring is `hole.face_loops` with `an inner loop
//!   self-intersects`;
//! * exactly one ring must **strictly contain** every vertex of every other
//!   ring: against the candidate ring's true curves
//!   (`face_inside::exact_point_strictly_inside_loop`) when the candidate loop
//!   is made of `Line`/`Circle`/`Arc`, per vertex, with the sampled
//!   `point_strictly_inside` fallback; a vertex on the boundary does not count
//!   as strictly inside. That ring is the outer boundary. With zero or several
//!   such candidates the face is refused with the stable code
//!   `hole.face_loops: the face rings are not one outer loop with holes`,
//!   before any kernel work or transaction;
//! * every inner ring must have all vertices strictly inside the outer ring
//!   (same exact-or-sampled vertex test) and no edge that intersects any outer
//!   edge; two inner rings must have no intersecting edges. The edge test is
//!   exact on the true curves (`face_intersect::exact_rings_intersect`) when
//!   both loops are made of `Line`/`Circle`/`Arc`, and falls back to the
//!   sampled `rings_intersect` when either loop has an edge without an exact 2D
//!   description. Touching, shared endpoints, T-junctions, collinear overlaps,
//!   tangency and coincident circle arcs are intersections. Inner rings must
//!   not nest: a sampled vertex of one ring inside the other ring's true curves
//!   (same exact-or-sampled vertex test) is refused. Violations are also
//!   `hole.face_loops` with a reason attached.
//!
//! The degenerate-ring area check runs before the per-ring simplicity check,
//! so a symmetric bowtie whose shoelace area is zero (for example
//! `(0,0)-(10,0)-(0,8)-(10,8)`) is still `hole.face_bounds`; a self-intersecting
//! polygon with non-zero shoelace area is `hole.face_loops`. Cross-ring
//! topology is checked after the per-ring simplicity check.
//!
//! Once the outer/inner classification is proven, every non-outer ring is
//! subtracted:
//!
//! ```text
//! A_out = |A(outer)|,  A_in_i = |A(inner_i)|
//! C = (A_out · C_outer − Σ A_in_i · C_inner_i) / (A_out − Σ A_in_i)
//! ```
//!
//! where each loop's `A` and `C` are the exact Green-theorem area and centroid
//! for `Line`/`Circle`/`Arc` loops (the shoelace polygon formula only as the
//! helper fallback for a loop that cannot be integrated exactly). A loop's
//! area is orientation-independent (`|A|`), so reversed loop directions (as
//! produced by a neighbouring face) do not change the result.
//!
//! **Exact curves, sampled vertices**: ring simplicity
//! (`face_intersect::exact_ring_self_intersects`), inner-loop nesting (the
//! sampled vertices of one ring tested against the other ring's true curves),
//! outer/inner classification (the true candidate ring against the **sampled
//! vertices** of every other ring, not every point of the other ring's true
//! curve) and cross-ring edge intersection all test the true curves when the
//! loops are made of `Line`/`Circle`/`Arc`. A loop with an `Unsupported` (or
//! otherwise unprojectable) edge falls back to the sampled polygon for
//! simplicity, vertex containment and edge intersection; this is the same
//! fallback contract as the exact area, membership and distance.
//!
//! The hole centre's material membership is exact for loops made of
//! `Line`/`Circle`/`Arc` edges (`face_inside`): the centre is in the material
//! when it is strictly inside the outer loop and strictly outside every inner
//! loop (a boundary point is not strictly inside), and the sampled polygon
//! decides only a loop whose edges cannot be projected to 2D lines, circles
//! and arcs (`Unsupported`, a tilted circular edge, ...). The hole-circle
//! fit's distance check uses the exact point-to-curve distance for the same
//! supported loops (`face_distance`); the chord-sampled polygon only
//! approximates that distance (it understates the clearance to a circle from
//! its centre and overstates the clearance from outside an inner circle). A
//! loop with an `Unsupported` edge, or a curve whose projection is not a
//! circle in the face plane, falls back to its sampled polygon edge distance
//! and membership, matching the area/centroid fallback. The exact
//! area/centroid can differ from the sampled polygon's value, which is the
//! intended change for the `HOLE FACE` centre.
//!
//! The area arithmetic itself is `hole.face_bounds`: a non-finite or zero area,
//! an inner area within `1e-9` of the outer area, or material area
//! `A_out − Σ A_in <= 1e-9` is refused. Topology is `hole.face_loops`; a
//! geometrically valid region that cannot hold the hole circle is
//! `hole.face_bounds` (see below).
//!
//! After the centroid is computed, [`FaceRegion::ensure_radius_fits`] requires
//! the whole hole circle to lie in the face region: the centroid must be
//! strictly inside the outer loop and strictly outside every inner loop (the
//! exact curve membership for `Line`/`Circle`/`Arc` loops, the sampled polygon
//! for a fallback loop), and its distance to every loop boundary must be at
//! least `radius - DISTANCE_EPSILON` away (the exact curve distance for
//! `Line`/`Circle`/`Arc` loops, the sampled polygon edge distance for a
//! fallback loop). Failure is always `hole.face_bounds`, before any kernel work
//! or transaction.

use super::*;
use cad_domain::BrepLoop;

#[path = "face_area.rs"]
pub(crate) mod face_area;

#[path = "face_distance.rs"]
pub(crate) mod face_distance;

#[path = "face_inside.rs"]
pub(crate) mod face_inside;

#[path = "face_intersect.rs"]
pub(crate) mod face_intersect;
include!("circle_segments.rs");
include!("vertex_strictly.rs");
