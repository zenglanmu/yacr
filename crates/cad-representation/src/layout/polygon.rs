//! The clip **boundary**: a simple polygon, its fill rule and a triangulation.
//!
//! A clip is not restricted to an axis-aligned rectangle. A stored ring is
//! validated here as one **simple** (non self-intersecting) polygon and carried
//! as [`PaperClip`]; the clippers in [`super::clip_polygon`] then limit every
//! primitive to that region. Two consumers share this module:
//!
//! * the **paper-space viewport** boundary (`MVIEW`/`VPCLIP`), built by
//!   [`super::build`] from a stored `Vec<Point3>`;
//! * the **world-space block-reference** boundary (`XCLIP`), built by
//!   [`crate::provider::block_clip_boundary`] by mapping the stored block-local
//!   ring through the composed INSERT transform. It is carried as
//!   [`WorldRectBoundary`], the rectangle-or-simple-polygon region a block clip
//!   keeps (nested references can intersect into several disjoint pieces).
//!
//! Two shapes are distinguished, and the distinction is behavioural, not
//! cosmetic:
//!
//! * an **axis-aligned rectangle** keeps the dedicated half-plane clippers
//!   (`super::clip`), so a rectangular clip produces exactly the geometry and
//!   diagnostics it produced before polygons were supported;
//! * anything else is clipped with a general even-odd / crossing algorithm.
//!
//! A boundary that cannot be used is refused with a stable
//! [`super::viewport_reason`] code — never squared off, boxed or dropped.

#![allow(unused_imports, unused_macros)]
use cad_domain::Point3;

use super::selection::ViewportUnsupported;
use super::viewport_reason;

mod properly_crosses;
mod relative_tolerance;
pub use properly_crosses::WorldRectBoundary;
pub(crate) use properly_crosses::{
    intersect_pieces, point_in_triangle, properly_crosses, rect_of_boundary, triangulate,
};
pub(crate) use relative_tolerance::{
    envelope, is_convex, point_on_segment, signed_area, turn, validate_paper_polygon,
    RELATIVE_TOLERANCE,
};
pub use relative_tolerance::{validate_simple_polygon, PaperClip};
