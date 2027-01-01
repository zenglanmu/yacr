//! `CLIP` and `CLIPIT`: the generic boundary commands over the **existing** clip
//! models.
//!
//! This build already stores and renders two clips, and those two are the only
//! clip models it has:
//!
//! * [`cad_domain::ImageClip`], written by `IMAGECLIP`
//!   ([`super::image_edit`]) on one selected raster image;
//! * [`cad_domain::BlockClip`], written by `XCLIP` ([`super::xclip_edit`]) as a
//!   display attribute of one selected block reference.
//!
//! `CLIP`/`CLIPIT` therefore never define a second model: they resolve the
//! target from the current selection, build the boundary that target's model can
//! hold, and hand it to [`Application::write_image_clip`] /
//! [`Application::write_block_clip`] — the same validation, transaction and undo
//! patch the two specific commands use.
//!
//! # What each model can actually draw
//!
//! * An **image** clip is a pixel-space ring. The representation layer
//!   (`cad_representation::provider::image::image_clip_vertices`) fan-triangulates
//!   it, so only a **convex** `inside` ring is drawn. Both commands therefore
//!   check the convexity of the **pixel-space** ring [`super::image_edit::polygon_clip`]
//!   produced and refuse a non-convex one before the transaction
//!   (`clip.polygon_non_convex` / `clipit.polygon_non_convex`) instead of storing
//!   a boundary that would only be reported later. `IMAGECLIP` itself keeps
//!   storing and reporting (`image.clip_unsupported`, frame only) — unchanged.
//! * A **block reference** clip is drawn only through
//!   `cad_representation::block_clip_rect`, which accepts the two-corner
//!   rectangle form when the transformed corners stay an axis-aligned world-XY
//!   rectangle and **refuses a polygon** (`BlockClipRejection::Polygon`). A stored
//!   block polygon therefore never cuts anything, so this module refuses to store
//!   one: "accepted" and "drawn" stay the same statement.
//!
//! # `CLIP` (typed boundary)
//!
//! * `CLIP RECT <a> <b> <c> <d>` — the target's own clip space: **pixel** space
//!   for an image, **block-local** space for a block reference (exactly what
//!   `IMAGECLIP` / `XCLIP RECT` read). A block rectangle that does not map to an
//!   axis-aligned world-XY rectangle is refused with `XCLIP`'s own codes
//!   (`xclip.rotation_not_renderable` / `.non_xy_plane` / `.degenerate_transform`)
//!   before the transaction.
//! * `CLIP POLY <x1> <y1> <x2> <y2> <x3> <y3> …` — **world-space** points (what
//!   `IMAGECLIP POLY` reads), on **raster images only**: that is the model whose
//!   representation draws a polygon. On a block reference the word is refused by
//!   name (`clip.polygon_block_not_renderable`) and nothing is written; use
//!   `CLIP RECT` there. The mapped pixel-space ring must be convex
//!   (`clip.polygon_non_convex` otherwise) and simple (`imageclip.polygon_*`
//!   refusals), because that is what the renderer can fill.
//! * `CLIP ON|OFF` — only a block reference can express it (`BlockClip::visible`).
//!   An image clip has no enabled/disabled flag in this build, so the word is
//!   refused by name (`clip.on_unsupported` / `clip.off_unsupported`) instead of
//!   being reinterpreted as a delete;
//! * `CLIP DELETE` — removes the stored clip (both models can express that).
//!
//! # `CLIPIT` (boundary from the selection)
//!
//! The same selection must contain exactly one clippable target **plus** the
//! boundary entities: `LINE`, `ARC` and polyline edges. The edges are stitched by
//! the shared JOIN chainer ([`super::join::chain_pieces`] over
//! [`super::join::piece_from_geometry`]), the ring must close
//! (`clipit.open_boundary` otherwise) and be a simple, non-degenerate polygon
//! ([`crate::app_layout_geometry::validate_clip_polygon`], the same rule `VPCLIP`
//! uses). Arc/bulged segments are chord-approximated at the declared
//! [`CLIP_ARC_CHORDS`] resolution and the command says so in its
//! `clipit.boundary` diagnostic.
//!
//! `CLIPIT` always builds a **polygon**, so its target must be a raster image. A
//! block reference target is refused by name
//! (`clipit.polygon_block_not_renderable`) before the boundary is even built — a
//! block polygon would be stored data with no render path. The built ring must
//! also be convex in the image's pixel space (`clipit.polygon_non_convex`), the
//! same requirement `CLIP POLY` applies.
//!
//! # Stable refusal codes
//!
//! `clip.payload` / `.no_selection` / `.multiple` / `.not_clippable` /
//! `.on_unsupported` / `.off_unsupported` / `.polygon_block_not_renderable` /
//! `.polygon_non_convex`, and
//! `clipit.payload` / `.not_clippable` / `.multiple_targets` /
//! `.unsupported_boundary` / `.no_boundary` / `.open_boundary` /
//! `.boundary_closed` / `.degenerate_boundary` / `.degenerate_polygon` /
//! `.non_coplanar` / `.self_intersecting` /
//! `.polygon_block_not_renderable` / `.polygon_non_convex`. The target-specific
//! boundary and write refusals keep their existing `imageclip.*` / `xclip.*`
//! codes, because those are the models being written.
//!
//! Every refusal happens before a transaction, so a refused command writes
//! nothing, bumps no revision and records no history. Both commands are
//! **Work-only** (Viewer mode is refused before the handler runs) and touch no
//! session state beyond the document they write.

#![allow(unused_imports, unused_macros)]
use super::join::{arc_point, chain_pieces, piece_from_geometry};
use super::*;
use crate::app_utility::require_none_payload;
use crate::command_payload::{ClipCommand, ImageClipCommand, XClipCommand};
use cad_domain::SpaceId;
use cad_geometry::bulge_arc_geometry;

mod clip_arc_chords;
#[allow(clippy::module_inception)]
mod clip_edit;
mod clip_refusal;
pub(crate) use clip_arc_chords::CLIP_ARC_CHORDS;
pub(crate) use clip_refusal::{
    boundary_has_arcs, boundary_kinds, boundary_ring, chained_boundary_ring, clip_refusal,
    flatten_ring, not_clippable_detail, pixel_ring_is_convex, single_boundary_ring,
};
