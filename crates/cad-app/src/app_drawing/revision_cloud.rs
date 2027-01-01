//! `REVCLOUD` — AutoCAD 2026's revision-cloud command.
//!
//! ## Implemented options
//!
//! * **Object** — converts the one selected `CIRCLE`, `ELLIPSE`, `LWPOLYLINE`
//!   or `SPLINE` into a cloud. The source is rewritten in place (same id) for a
//!   polyline; an analytic curve is tessellated, resampled and stored as the
//!   cloud polyline.
//! * **Rectangular** — two opposite corners, optionally reversing the arc side.
//! * **Polygonal** — a vertex run; `closed` closes the ring.
//! * **Freehand** — a point run; `closed` closes the ring.
//! * **Arc Length** — the approximate **chord** length of every arc. The value
//!   is resolved in AutoCAD's order: the command's own `Arc Length` value (the
//!   payload field) wins; otherwise the session arc-length token
//!   (`DraftingExtras::revcloud_arc_length`, the same token
//!   `REVCLOUDPROPERTIES` reports, default 15); only when that token is unusable
//!   (non-finite or `<= 0`) does the declared surrogate apply.
//! * **Style** — `Normal` is the stored style (a named no-op); `Calligraphy` is
//!   a named refusal because the model has no style field.
//! * **Modify** — inserts the supplied points on the cloud path and opens the
//!   ring at the arc nearest the pick side.
//!
//! ## Arc rule (declared)
//!
//! The source path is resampled at a constant distance and every resulting
//! segment carries one arc of fixed **bulge magnitude** [`REVCLOUD_BULGE`]
//! (`0.5`, sweep `4·atan(0.5) ≈ 106.26°`). The sampled segment length is the
//! approximate chord length, so `Arc Length` is honoured at the chord level, not
//! at an exact arc-length integral. The sign follows the ring winding (positive
//! on a counter-clockwise closed ring = bows outward) and is negated by the
//! documented `reverse` flag.
//!
//! When neither the payload nor the session token supplies a usable length,
//! [`DEFAULT_ARC_LENGTH_FRACTION`] (5 %) of the source path's bounding-box
//! diagonal is the declared fallback. This build has no viewport in the command
//! layer, so the path diagonal is the deterministic surrogate for AutoCAD's
//! view-diagonal rule. Every diagnostic names which of the three sources was
//! used, so a cloud never silently mixes conventions.
//!
//! ## Result and write discipline
//!
//! A closed input produces a closed cloud; a freehand/polygonal path that is not
//! closed produces a closed ring only when `closed` is set, otherwise an open
//! cloud. Every refusal happens before a transaction. A successful conversion is
//! **one** transaction / **one** undo step; Object/Modify update the source id,
//! while the three point-run modes insert one entity on the active layer.
//!
//! Refusals are stable ASCII codes: `revcloud.payload`, `revcloud.selection`,
//! `revcloud.not_addressable`, `revcloud.target_missing`,
//! `revcloud.not_polyline`, `revcloud.not_convertible`, `revcloud.open_polyline`,
//! `revcloud.too_few_vertices`, `revcloud.bulged_segment`,
//! `revcloud.invalid_arc_length`, `revcloud.degenerate`, `revcloud.not_planar`,
//! `revcloud.too_many_vertices`, `revcloud.modify_open` and
//! `revcloud.style_unsupported`.
//!
//! ## Calligraphy (declared capability gap)
//!
//! AutoCAD's `Calligraphy` style is a **brush-stroke rendering** of the cloud
//! arcs: the stroke width/shape varies along each arc. This build's cloud is a
//! `SemanticGeometry::Polyline` whose only per-segment shape parameter is the
//! bulge (one circular arc), so there is no field that could carry a
//! calligraphic stroke. Rather than fake the style (e.g. by alternating bulge
//! magnitudes, which would be a different geometry, not the vendor style),
//! `REVCLOUD STYLE CALLIGRAPHY` stays an `Unsupported` refusal under
//! `revcloud.style_unsupported` and writes nothing.

#![allow(unused_imports, unused_macros)]
use super::*;
use crate::command_payload::{
    RevCloudStyle, RevisionCloudMode, RevisionCloudOptions, UtilityPayload,
};
use cad_geometry::{is_xy_parallel, signed_area, tessellate_geometry, TessellationParams};

mod project_on_segment;
mod revcloud_bulge;
#[allow(clippy::module_inception)]
mod revision_cloud;
pub(crate) use project_on_segment::{
    commit_updated_cloud, erase_nearest_segment, insert_add_points, project_on_segment,
};
pub(crate) use revcloud_bulge::{
    bounding_diagonal, chord_length, dedup_consecutive, drop_closing_duplicate, flatten_source,
    invalid, options, refusal, resample_cloud, sample_at, source_diagonal, source_params,
    unsupported, validate_build_points, validate_explicit_chord, ChordSource,
    REVCLOUD_MAX_VERTICES, REVCLOUD_MIN_AREA, REVCLOUD_STRAIGHT_TOLERANCE,
};
pub use revcloud_bulge::{DEFAULT_ARC_LENGTH_FRACTION, REVCLOUD_BULGE};
