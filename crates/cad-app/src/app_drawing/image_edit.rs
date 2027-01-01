//! `IMAGEATTACH`, `IMAGECLIP` and `IMAGEADJUST`: real raster-image authoring on
//! the existing `SemanticGeometry::Image` pipeline.
//!
//! All three commands are **Work-only** and write through the normal drawing
//! transaction path: an attach inserts one entity through the shared
//! [`Application::commit_new_entity`] model-space funnel or the paper-layout
//! insert path ([`Application::commit_new_layout_entity`], active layout, its own
//! draw-order sequence), one transaction / one undo step, and a clip or
//! adjustment updates one selected image row in one transaction / one undo step.
//! Every refusal happens before a transaction, so a refused command writes
//! nothing, bumps no revision and records no history.
//!
//! `IMAGE` / `-IMAGE` are the read-only report and live in
//! `crate::app_extended_w16_reports`; the quality/editor names remain named
//! refusals in `crate::app_extended_w16_refusals`.
//!
//! Stable refusal codes:
//!
//! * `imageattach.payload` / `.unsafe_reference` / `.invalid_origin` /
//!   `.invalid_pixels` / `.invalid_units_per_pixel` / `.invalid_rotation` /
//!   `.invalid_extent` / `.unknown_layout` / `.block_space`;
//! * `imageclip.payload` / `.no_selection` / `.multiple` / `.not_image` /
//!   `.invalid_rect` / `.polygon_points` / `.polygon_non_coplanar` /
//!   `.polygon_self_intersection` / `.degenerate_plane`;
//! * `imageadjust.payload` / `.no_selection` / `.multiple` / `.not_image` /
//!   `.invalid_value`.
//!
//! Texture resolution stays host-side: the stored entity carries only the
//! normalised logical key. When that key is not under the drawing directory the
//! representation layer emits the honest frame plus the existing
//! `image.unresolved` diagnostic — this command never fabricates a texture.

#![allow(unused_imports, unused_macros)]
use super::helpers::offset_tolerance;
use super::*;
use crate::command_payload::{ImageAdjustCommand, ImageAttachCommand, ImageClipCommand};
use cad_domain::{DocumentId, ImageAdjust};

mod image_adjust;
#[allow(clippy::module_inception)]
mod image_edit;
mod polygon_self_intersects;
pub(crate) use image_adjust::{
    cross, dot, image_basis, image_refusal, length, polygon_clip, same_point,
};
pub(crate) use polygon_self_intersects::{
    on_segment, orientation, polygon_self_intersects, segments_cross,
};
