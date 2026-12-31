//! HATCHPOINT: create a HATCH from one **internal point** (project-specific
//! selector, like SELECTINBOX/GRIPSTRETCH).
//!
//! The command picks the **smallest visible closed boundary** containing the
//! picked point, includes every nested closed boundary as an island, and fills
//! with the existing HATCH parameters. Discovery runs over the drawing's
//! model-space entities; the current selection is **not** its input.
//!
//! # Boundary discovery (v1)
//!
//! Two kinds of boundary are discovered in the seed's `+Z` plane:
//!
//! * **whole visible closed entities** — `Circle`, full `Ellipse`, closed
//!   `Polyline`;
//! * **`LINE`/`ARC` edge faces** — the visible `Line`/`Arc` entities in that
//!   plane are chained into a planar half-edge graph at the absolute
//!   [`super::hatch_stitch::STITCH_TOLERANCE`] of `1e-6` world units, every face
//!   of the graph is walked, and the face holding the seed plus every face nested
//!   inside it becomes exact bulge loops (an `ARC` is `tan(sweep / 4)`, signed by
//!   the traversal; nothing is sampled). Dangling edges bound no face and are
//!   pruned, so an unrelated open chain never fails the pick. Branch nodes are
//!   handled by the face walk, never refused.
//!
//! The discovered loops are combined with the existing rule: the **smallest-area
//! containing** loop is the outer boundary and every loop inside it (all nesting
//! depths) is an island. The whole set goes through `HatchGeometry::new` as the
//! single creation-path validator; the even-odd fill/style rules decide holes.
//!
//! # Declared v1 limits (do not read more into this command)
//!
//! * edge faces cover only **`LINE`/`ARC`** boundaries: `SPLINE` and ellipse-arc
//!   edges are not stitched, and an `ARC` with `|sweep| > 2π` (or a degenerate
//!   sweep) is refused as an edge (skipped, never sampled or approximated);
//! * only boundaries in the seed's `+Z` plane (same elevation) are considered —
//!   other planes, hidden layers, model-space violations and unresolved refs are
//!   skipped, never projected or invented; block-instance edges are not followed;
//! * a seed on any candidate boundary, with no containing boundary, or with two
//!   equal-area containing boundaries is an explicit refusal, never a guess;
//! * a self-intersecting face is refused by the `HatchGeometry::new` validator
//!   (never repaired); the walk itself only refuses an inconsistent fan
//!   (`hatch.boundary_face_degenerate`), which no valid input can trigger;
//! * boundary entities are retained with a recorded boundary association
//!   (record only: boundary edits do not update the hatch automatically), one
//!   transaction / one undo step on the active layer;
//! * the existing `HatchGeometry::new` creation-path validator measures the
//!   loop's **chords**, so its chord/bulge blind spot still applies here.
//! * when the session `HPGAPTOL` is positive, free endpoints (degree one) of
//!   the `LINE`/`ARC` graph within that distance are bridged by straight
//!   segments before dangling chains are pruned (`gap_bridge`; greedy nearest
//!   gap, one bridge per endpoint, no source entity). The bridged face flows
//!   through the same discovery/creation pipeline; a tolerance that yields a
//!   self-intersecting or degenerate face is refused by `HatchGeometry::new`,
//!   never repaired. `HPGAPTOL 0` changes nothing.
//!
//! The final pipeline is the same one [`super::hatch::create_hatch`] uses
//! (`HatchGeometry::new` → `commit_new_entity`), and the loops are built in the
//! seed's own plane frame, so both creation paths accept exactly the same loop
//! construction.

#![allow(unused_imports, unused_macros)]
use std::cmp::Ordering;

use super::*;

use super::hatch_boundary::{
    boundary_loops, boundary_shapes, plane_projection, plane_tolerance, resolve_plane,
    stitch_boundary,
};
use super::hatch_parameters::{
    hatch_creation_refusal, hatch_diagnostic, hatch_parameters, hatch_style,
};
use super::hatch_stitch::{
    angle_within, walk_faces, EdgeCurve, FaceLoop, PlanarEdge, DEGENERATE_SWEEP, STITCH_TOLERANCE,
};

use crate::picking::ref_visibility;

mod boundary_set;
mod edge_from_geometry;
mod seed_edge_tolerance;
pub(crate) use boundary_set::{discovery_source, whole_closed_candidate, SourceFilter};
pub(crate) use edge_from_geometry::{
    choose_boundary, distance_to_arc, distance_to_segment, edge_from_geometry, hatch_pick_refusal,
    loop_distance, ring_area, seed_plane,
};
pub(crate) use seed_edge_tolerance::{
    boundary_candidate, closed_entity_loop, discover_candidates, discover_closed_candidates,
    face_boundary, is_closed_candidate_geometry, selection_ref, BoundaryPickError,
    CandidateBoundary, AREA_TIE_TOLERANCE, SEED_EDGE_TOLERANCE, UPWARD_NORMAL_TOLERANCE,
};
