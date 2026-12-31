#![allow(unused_imports, unused_macros)]
use crate::*;

/// Stable diagnostic codes for an image clip this build cannot honour.
///
/// Every refusal keeps the frame drawn and marks the entity `Partial`; none of
/// them draws a guessed or widened region.
pub(super) mod image_clip_reason {
    /// A well-formed clip that leaves no visible area inside the image
    /// rectangle (a fully clipped-away inside clip, or an outside boundary
    /// covering the whole image), so no texture piece is drawn.
    pub const UNSUPPORTED: &str = "image.clip_unsupported";
    /// Fewer than two vertices, or two "corners" that do not span a rectangle, or
    /// a stored polygon that does not leave three distinct points.
    pub const ARITY: &str = "image.clip_arity";
    /// A non-finite coordinate, a non-finite world position, or zero area.
    pub const DEGENERATE: &str = "image.clip_degenerate";
    /// The ring crosses or touches itself, so it has no well-defined interior.
    pub const SELF_INTERSECTING: &str = "image.clip_self_intersecting";
}

mod image_frame_corners;
#[cfg(test)]
mod tests;
mod triangulate_ring;
pub(crate) use image_frame_corners::{
    clip_ring, image_basis_is_degenerate, image_clip_pieces, image_concave_pieces,
    image_frame_corners, point_in_triangle, point_on_segment, resolve_image_texture, ring_extent,
    ring_is_simple, segments_cross, turn, ImageClipRefusal, RING_RELATIVE_TOLERANCE,
};
pub(crate) use triangulate_ring::{
    clip_half_plane, clip_polygon_to_image, edge_intersection, polygon_area, polygon_is_convex,
    triangulate_ring,
};
