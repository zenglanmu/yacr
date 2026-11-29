//! Visible POINT markers drawn through the transient overlay
//! (ADR 0015 decision E).
//!
//! A `SemanticGeometry::Point` has no base-scene geometry: the chord tessellator
//! would degenerate it to a zero-length `[p, p]` segment, which is invisible.
//! The base-scene provider therefore skips it (`representation.point_overlay`)
//! and it is drawn here instead, as a screen-relative glyph in overlay order —
//! the same transient pipeline the snap hints and tool previews use.
//!
//! The glyph is AutoCAD's drawing-global **point display style** (`$PDMODE` /
//! `$PDSIZE`, carried on [`cad_db::DrawingDatabase`] and surfaced as
//! [`PointDisplayStyle`]): `$PDMODE` chooses the base shape and `$PDSIZE` the
//! size. This is **display only** — it never touches
//! `SemanticGeometry::Point`, whose DXF group 50 axis angle stays unmodelled
//! because adding a field to the domain geometry for a display nicety would
//! ripple through every crate — and there is no `SETVAR` equivalent, so the
//! style can only arrive with the imported drawing.
//!
//! The topology is `Lines` (`cad_scene::RenderTopology` has no `Points`
//! variant), which is why a dot is an approximation. The `$PDMODE` surrounding
//! shapes (`32` circle, `64` square, `96` both) *are* drawn — as explicit
//! segments in the same batch, see [`super::point_surrounds`] — and a circle is
//! therefore a closed chord ring, not a conic. The dot approximation is reported,
//! never dropped silently: it is recorded as `Partial` on
//! `PreparedScene::highlight_diagnostics`, and the engine does **not** promote a
//! `Partial` overlay verdict to the host-visible error banner
//! (`cad-engine::render::host_error`), because a display approximation is not a
//! failure of the open.

#![allow(unused_imports, unused_macros)]
use super::point_surrounds::push_point_surrounds;
use super::preview::line_batch;
use super::*;
use crate::layers::LayerOverrideSet;
use cad_db::DrawingDatabase;
use cad_domain::SemanticGeometry;
use cad_representation::SpaceSelection;

mod point_marker_draw_order;
#[cfg(test)]
mod tests;
pub(crate) use point_marker_draw_order::{
    marker_half_extent, marker_plan, MarkerArm, MarkerPlan, CROSS_ARMS, NO_ARMS,
    PDMODE_SURROUNDING_SHAPE_BITS, PLUS_ARMS, POINT_MARKER_MAX_BASE_ARMS, TICK_ARMS,
};
pub use point_marker_draw_order::{
    point_marker_overlay, sanitize_point_display_size, visible_point_marker_positions,
    POINT_DISPLAY_SIZE_LIMIT, POINT_MARKER_COLOR, POINT_MARKER_DRAW_ORDER,
    POINT_MARKER_HALF_EXTENT_FRACTION, POINT_MARKER_LIMIT, POINT_MARKER_MAX_SEGMENTS_PER_MARKER,
    POINT_MARKER_MAX_VERTICES,
};
