//! BLOCK definitions, real `INSERT` records and the `XCLIP` object chain.
//!
//! The v1 exporter used to explode every block reference into its members,
//! which lost the block's identity, name and base point
//! (`export.converted.insert`) and left a stored `XCLIP` boundary with no block
//! reference to own its `ACAD_FILTER`/`SPATIAL`/`SPATIAL_FILTER` chain. This
//! module writes the real records instead:
//!
//! * **BLOCKS** — one `BLOCK_RECORD` (with its `BLOCK`/`ENDBLK` markers and its
//!   members, in block-local coordinates) for every definition a written
//!   reference reaches, recursively, each exactly once. A definition no written
//!   reference reaches is not written and is reported by `mod.rs`.
//! * **INSERT** — one record per representable reference, carrying the block
//!   name, insertion point, rotation, the three scale factors and the
//!   reference's own render attributes (layer, colour, linetype, lineweight,
//!   transparency, linetype scale). Non-uniform scale **is** representable
//!   (groups 41/42/43 are independent) and is written as such.
//! * **XCLIP** — the `INSERT → ACAD_XDICTIONARY → ACAD_FILTER → SPATIAL →
//!   SPATIAL_FILTER` chain, with the boundary in the reference's block-local
//!   space and the inverse block transform, so an imported clip round-trips.
//!
//! # Which references still explode (each declared, never silent)
//!
//! A reference cannot be expressed as one `INSERT` record when
//!
//! * the referenced definition has no registered table name/base point, so no
//!   `BLOCK_RECORD` can name it;
//! * the definition itself cannot be written (a name the output document
//!   already owns, or an xref block whose host xref record was not written —
//!   an xref INSERT is reported and never exploded by the entity pass);
//! * the placement is **mirrored** (`det < 0`) — a DXF `INSERT` carries scale
//!   and in-plane rotation only, and a mirror needs a negative scale factor
//!   this build refuses to emit;
//! * the placement **tilts** the block plane off the container's XY plane (a
//!   full 3D rotation: only an extrusion normal plus an in-plane rotation
//!   exists);
//! * the linear part has **shear**, or a zero/negative/non-finite scale factor;
//! * the reference closes a **block-definition cycle** (a DXF block definition
//!   cannot contain itself);
//! * the block nest is deeper than [`ExportLimits::max_explode_depth`].
//!
//! [`ExportLimits::max_explode_depth`]: super::report::ExportLimits::max_explode_depth
//!
//! Every such reference keeps the `export.converted.insert` entry with the
//! reason, and its members are still written (exploded), exactly as before.
//!
//! # Declared boundaries of the clip chain
//!
//! The written `SPATIAL_FILTER` carries the boundary ring, the boundary plane
//! normal (`+Z`), the display-enabled flag (`71`), the inverse block transform
//! and the front/back **clip distances** with their enabled flags (`40`/`72`,
//! `41`/`73`). Everything [`cad_domain::BlockClip`] stores round-trips; what the
//! object does not carry is declared rather than invented:
//!
//! * the boundary's local `origin` and `clip_bound_transform` are written as the
//!   neutral values (the boundary points are already in container space, which
//!   is what the reader maps back through the inverse block transform);
//! * a stored depth band is written as the WCS distance along `+Z` (the stored
//!   block-local value times the reference's `z` scale), and each `Some` side
//!   writes **its own flag plus distance** — a one-sided band cannot become a
//!   distance without a flag. A reference with no positive finite `z` scale has
//!   no such length: the boundary is still written and the depth-only loss is
//!   reported (`export.xclip_depth_dropped`), never invented;
//! * an **inverted** clip (`inside == false`) is written as a plain
//!   `SPATIAL_FILTER` whose boundary is the kept frame-with-hole polygon plus
//!   the `ACAD_XREC_ROUNDTRIP` record naming the drawn boundary
//!   (`CadDocument::set_inverted_clip`); a binary DWG request is refused by
//!   name because acadrust 0.7.0's DWG writer does not write the filter's
//!   extension-dictionary link, and a drawn shape with no faithful polygon
//!   (degenerate or self-intersecting) is refused by name with zero writes;
//! * a reference that is exploded (any reason above) has nowhere to attach the
//!   chain, so its clip is reported with `export.xclip_clip_dropped`.

#![allow(unused_imports, unused_macros)]
use acadrust::entities::Insert as DxfInsert;
use acadrust::objects::{Dictionary, ObjectType, SpatialFilter};
use acadrust::tables::BlockRecord;
use acadrust::types::{Handle, Matrix4, Vector2, Vector3};
use acadrust::{CadDocument, EntityType};
use cad_db::DbEntity;
use cad_domain::*;

use super::accumulator::{ExportAccumulator, WrittenBlock};
use super::common::{common_for, v3};
use super::entity::{emit, EntityContext};
use super::report::MappingOutcome;

mod insert_emission;
mod write_clip;
pub(crate) use insert_emission::{
    decompose, emit_insert, ensure_block_written, refuse, BlockWriteError, InsertEmission,
    Reference,
};
pub(crate) use write_clip::{depth_world, write_clip};
