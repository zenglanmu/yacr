//! `CLIP` / `CLIPIT` contract tests: the two boundary commands over the existing
//! image/block clip models.
//!
//! The commands do not own a clip model: `CLIP`/`CLIPIT` resolve the target from
//! the selection, build the boundary in the space that target stores it in and
//! write through `IMAGECLIP`'s / `XCLIP`'s own validated path. So every assertion
//! reads the clip back where the specific command stores it — the image's
//! `SemanticGeometry::Image` `clip` field, or the INSERT's display attribute
//! (`entity_render_attributes(id).clip`) — never from a third place.
//!
//! Each write is one transaction / one undo step; a refusal writes nothing, bumps
//! no revision and records no history. `CLIPIT` additionally proves the boundary
//! is built from the **other** selected entities (`LINE` / `ARC` / polyline), that
//! arcs are chord-approximated, and that an open / degenerate / self-intersecting
//! ring is refused by name before any write.

#![allow(unused_imports, unused_macros)]
use super::*;

use crate::command_payload::ClipCommand;
use cad_domain::{BlockClip, ImageAdjust, ImageClip};

mod clip_poly_on_an_image_refuses_a_non_convex_ring;
mod every_clipit_refusal_names_its_reason_and_writes;
mod stored_image_clip;
pub(crate) use clip_poly_on_an_image_refuses_a_non_convex_ring::{
    clip_on_a_block_reference_wires_rect_on_off_and_delete,
    clip_poly_on_an_image_refuses_a_non_convex_ring_by_name,
    clip_poly_on_an_image_refuses_a_self_intersecting_ring_by_name,
    clipit_builds_the_boundary_from_the_other_selected_entities,
    clipit_chord_approximates_a_bulged_boundary_and_says_so,
    clipit_refuses_a_block_reference_target_by_name,
    clipit_refuses_a_non_convex_image_boundary_by_name,
    every_clip_refusal_names_its_reason_and_writes_nothing,
};
pub(crate) use every_clipit_refusal_names_its_reason_and_writes::{
    clipit_refuses_a_payload_it_does_not_take,
    every_clipit_refusal_names_its_reason_and_writes_nothing,
    viewer_mode_refuses_both_commands_without_a_write,
};
pub(crate) use stored_image_clip::{
    clip_app, clip_command, clip_id, clip_poly_on_an_image_maps_the_world_ring_into_pixels,
    clip_rect_on_an_image_writes_the_pixel_clip_in_one_undo_step, clipit_id, closed_polyline, edge,
    image_entity, polygon, rect, rotation_z, select, stored_block_clip, stored_image_clip,
    tilt_out_of_plane, undo_depth, SQUARE_EDGES,
};
