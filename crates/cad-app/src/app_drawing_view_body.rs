//! Exact `Body3d` sources for `DRAWVIEW`.
//!
//! A body has no flat curve of its own to copy, but an exact body carries a
//! neutral B-rep whose boundary loops are `Line`/`Circle`/`Arc` curves. This
//! module turns those edges into ordinary model entities (temporary
//! `AcDbLine`/`AcDbCircle`/`AcDbArc` rows on the body's own layer and with the
//! body's draw order) so the existing exact projection in
//! `app_drawing_view_curves` can copy them into a view. Only
//! `BodyExact::Exact` is a source:
//!
//! * `BodyExact::Unavailable` yields no edges — the display mesh and display
//!   `edges` polylines are never used as a fallback;
//! * `BrepCurve::Unsupported` edges are skipped (no sampling);
//! * there is no hidden-line removal: every exact edge is projected, visible or
//!   not, and the copies are static (no associativity to the source body).
//!
//! Both skips are reported to the caller: [`expand_source_with_stats`] and
//! [`view_source_entities_with_stats`] count unavailable bodies (one count per
//! body) and edges that failed conversion (one count per edge occurrence,
//! deduplicated shared edges excluded). [`push_source_expansion_diagnostics`]
//! turns non-zero counts into `drawing.view_body_unavailable` /
//! `drawing.view_body_edges_skipped` diagnostics; `DRAWVIEW` passes them once
//! per command (including `STANDARD`), `DETAILVIEW` after its own diagnostics.
//!
//! The B-rep placement, when present, maps shell coordinates to world first:
//! points through [`BrepPlacement::apply`], directions through
//! [`BrepPlacement::apply_direction`], and radii/lengths scale by
//! `placement.scale` (the placement is a similarity: orthogonal matrix and
//! uniform scale). A placement whose linear part is a reflection reverses the
//! arc orientation: the world normal is negated so the domain's positive sweep
//! (`SemanticGeometry::Arc` is always counter-clockwise about `normal`) still
//! traces the reflected arc from its mapped `start` to its mapped `end`.
//!
//! Conversion follows the domain conventions:
//!
//! * `Line { start, end }` → `SemanticGeometry::Line` (edges shorter than
//!   `1e-9` are skipped);
//! * `Circle { center, normal, .., radius }` → `SemanticGeometry::Circle` with
//!   world centre, placed normal and `radius * placement.scale` (non-positive,
//!   non-finite or `<= 1e-12` radii are skipped);
//! * `Arc { center, normal, radius, start, end, .. }` → `SemanticGeometry::Arc`
//!   with `start` = the start point's angle in `arbitrary_axis(normal)`'s
//!   `(u, v)` frame and `sweep` = the counter-clockwise turn from the mapped
//!   start to the mapped end about that normal in `(0, 2π)` (a zero turn or a
//!   sweep `<= 1e-12` is skipped). `u_dir` only fixes the source frame; the
//!   authoritative endpoints determine the world sweep.
//!
//! A shared B-rep edge appears in the boundary loop of each adjacent face,
//! usually with the opposite traversal. Edges are deduplicated in world space
//! with an absolute tolerance of `1e-6` by their point set:
//!
//! * `Line`: unordered endpoints;
//! * `Circle`: centre, radius and axis line (normal `±n` is the same circle);
//! * `Arc`: centre, radius, unordered endpoints and the arc midpoint (computed
//!   at half the sweep from `start`, so the complementary arc with the same
//!   endpoints is a different key while a reversed traversal of the same arc
//!   is the same key).
//!
//! Source order is shell → face → loop → edge with the first occurrence kept.

use cad_db::{DbEntity, DbObject, DrawingDatabase};
use cad_domain::{
    Body3d, BodyExact, BrepCurve, BrepPlacement, Diagnostic, EntityId, ObjectId, Point3, Revision,
    SemanticGeometry, SpaceId,
};

use crate::app_drawing_detail_curves::is_model_source_layer;
include!("min_line.rs");
