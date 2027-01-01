//! `XCLIP`: a real **display-only** block-reference clip boundary.
//!
//! The boundary is stored in the selected `INSERT`'s render attributes
//! (`cad_domain::BlockClip`), in the **block definition's local coordinate
//! space**. That is what makes it follow the reference through move/rotate/scale
//! — the representation layer maps the ring through the composed INSERT
//! transform at expansion time and cuts the expanded geometry there.
//!
//! # Typed grammar
//!
//! * `XCLIP RECT <minx> <miny> <maxx> <maxy>` — block-local rectangle
//!   (`minx < maxx`, `miny < maxy`). It is stored verbatim and rendered as the
//!   **quad its four corners span**: an axis-aligned world rectangle keeps the
//!   dedicated half-plane clippers (byte-identical output), and a reference
//!   rotated or sheared in world XY is cut by that rotated/sheared quad, never
//!   by its axis-aligned envelope. Only a boundary that maps off the world-XY
//!   plane or through a degenerate transform is refused (`xclip.non_xy_plane`,
//!   `xclip.degenerate_transform`), because a region needs a plane.
//! * `XCLIP POLY <x1> <y1> …` — at least three block-local points, validated as
//!   one **simple** ring (no repeated vertex, no self-intersection, non-zero
//!   area) and rendered as that polygon, concave included. A ring that fails
//!   validation is refused by name (`xclip.degenerate_polygon`,
//!   `xclip.self_intersecting`, `xclip.non_coplanar`) and nothing is written.
//! * `XCLIP CLIPDEPTH <front> <back>` — the **kept block-local z band** of the
//!   stored boundary (the DXF `SPATIAL_FILTER` front/back clip distances, groups
//!   `40`/`41` with flags `72`/`73`). The clip plane normal is the block's `+Z`,
//!   so the pair is a z range: geometry below `front` or above `back` is dropped.
//!   Both distances must be finite with `front <= back`; otherwise the command
//!   refuses (`xclip.depth_range`) and writes nothing. A reference with no stored
//!   boundary is `xclip.no_boundary`.
//! * `XCLIP CLIPDEPTH OFF` — clear both distances, keeping the 2D boundary.
//!   Redefining the ring (`RECT`/`POLY`) **keeps** a stored band: the band is a
//!   property of the reference's clip, not of its boundary, so re-cutting the
//!   ring never drops a value the file carries.
//! * `XCLIP ON|OFF` — switch the stored boundary on/off (the depth band is part
//!   of the boundary: `OFF` applies neither half).
//! * `XCLIP DELETE` — remove the boundary.
//! * `XCLIP INVERT` — refused (`xclip.invert_not_renderable`), never stored
//!   invisibly: the region an inverted clip keeps is the unbounded complement of
//!   its boundary, which has no region polygon here.
//! * `XCLIP ?` — read-only report of the selected INSERT's stored boundary.
//!
//! # Write contract
//!
//! One selected, directly addressable **model-space** `INSERT`. The write is a
//! single `update_entity_display` stage (the entity row is unchanged), so it
//! bumps exactly one revision, carries `ChangeMask::STYLE` (the representation
//! is rebuilt) and records exactly one undo step whose patch carries the
//! before/after **display state** — an undo restores the previous clip. Every
//! refusal happens before the transaction, so it writes nothing, bumps no
//! revision and records no history.
//!
//! # Stable refusal codes
//!
//! `xclip.payload` / `.no_selection` / `.multiple` / `.not_insert` /
//! `.no_boundary` / `.degenerate_rect` / `.degenerate_polygon` /
//! `.non_coplanar` / `.self_intersecting` / `.degenerate_transform` /
//! `.non_xy_plane` / `.depth_range` / `.invert_not_renderable`, and the no-op
//! `.unchanged`.
//!
//! # Boundaries (declared, not hidden)
//!
//! Picking, selection and bounds still see the unclipped geometry; the clip is a
//! **display** filter only.
//!
//! The depth band is a **z-extent filter, not a 3D cut**: the display layer drops
//! a primitive whose whole geometry lies outside `[front, back]`, and a primitive
//! that *straddles* a plane is kept whole and reported
//! (`representation.xclip_depth_straddle`) — it is never silently kept and never
//! cut at the depth plane. A primitive whose z extent cannot be derived (a
//! non-finite coordinate) is likewise kept and named
//! (`representation.xclip_depth_unsupported`). The stored pair is the block-local
//! z band `[front, back]`, read from and written to groups `40`/`41` in that
//! order: this build does not mirror AutoCAD's "back distance measured along the
//! other side of the plane normal" sign, so a source that stores the two
//! distances that way is read as written.
//!
//! Persistence: the importer reads an existing `XCLIP` from the INSERT's
//! `ACAD_FILTER`/`SPATIAL_FILTER` chain into the same `BlockClip` (in block-local
//! space, incl. the switched-off state and both depth distances), and SAVE writes
//! the chain back (boundary + depth flags/distances) for every reference the
//! exporter can express as one `INSERT`. A depth band the filter cannot carry is
//! reported by name (`export.xclip_depth_dropped`), and a reference the exporter
//! must explode reports the whole clip (`export.xclip_clip_dropped`).
//!
//! Text and `WIPEOUT` masks inside a clipped block have no exact region cut
//! (a mask is an erase region with its own fill rule), so they stay drawn and
//! are reported by the representation layer under
//! `representation.xclip_primitive_unsupported` — the clip is never claimed for
//! them. Their **depth** band is still honoured (their z extent is known).

#![allow(unused_imports, unused_macros)]
use super::*;

use crate::command_payload::XClipCommand;
use cad_domain::{BlockClip, SpaceId};
use cad_representation::layout::WorldRectBoundary;
use cad_representation::{block_clip_boundary, BlockClipRejection};

#[allow(clippy::module_inception)]
mod xclip_edit;
mod xclip_refusal;
pub(crate) use xclip_refusal::{
    current_depth, depth_note, xclip_boundary_refusal, xclip_no_boundary, xclip_plan_transform,
    xclip_polygon_refusal_code, xclip_refusal, xclip_region_note, xclip_rejection_note,
};
