//! Interactive drawing/editing tool: point capture, preview and commit intent.
//!
//! Spec v2.0 §4.3/§4.6/§4.7 and `docs/drawing-edit.md` §2/§4. This is the
//! drawing counterpart of [`crate::measure_tool`]:
//! a pure, host-agnostic state machine that captures exactly the points a given
//! edit needs, reports the remaining steps through a preview, and describes the
//! commit as a [`DrawIntent`].
//!
//! The module deliberately does **not** build a [`crate::Command`] itself. The
//! application commands (`CommandId::CreateLine`, `CreateCircle`,
//! `MoveEntities`, `TrimEntity`) are owned by the command layer (workstream B),
//! and `Move`/`Trim` additionally need the session's `SelectionRef`s, which a
//! pure point-capture tool must not invent. [`DrawIntent`] is the stable,
//! transaction-free description the UI/host turns into exactly one command; the
//! command layer maps it as documented in `docs/drawing-edit.md` §2.
//!
//! Cancelling never opens a transaction (the tool holds no database handle), so
//! a cancelled draw always leaves the drawing and history untouched. Confirming
//! yields exactly one intent, which the caller commits through one transaction.

use cad_domain::{CadError, CadResult, Point3, SelectionRef};

use crate::command_id::hatch::{HatchPickOption, HatchPickOptions};

mod capture;
mod intent;
mod intent_points;
mod intent_validate;
mod intent_zero_point;
mod kind;
mod preview;
mod status;
mod text;
mod window;

use self::capture::AngularForm;
pub use self::intent::{AlignPairSet, AngularPicks, DrawIntent};
pub use self::kind::{
    slice_plane_pick_points, slice_plane_points, CaptureStep, DrawToolKind, PointArity, SlicePlane,
};
pub use self::preview::DrawPreview;
include!("draw_tool.rs");
mod geometry;
mod parameter;
// The general typed tool-parameter model (ADR 0016 decision A); re-exported so
// `crate::draw_tool::<name>` and the public `cad_app::<name>` paths resolve.
pub use parameter::{
    ToolParameter, ToolParameterStore, ToolValue, ToolValueKind, HATCH_GRADIENT_DEFAULT_ACI_A,
    HATCH_GRADIENT_DEFAULT_ACI_B, HATCH_GRADIENT_LINEAR, HATCH_GRADIENT_SPHERICAL,
    HATCH_PATTERN_TYPE_GRADIENT, HATCH_PATTERN_TYPE_PREDEFINED, HATCH_PATTERN_TYPE_SOLID,
    HATCH_PATTERN_TYPE_USER_DEFINED, HATCH_STYLE_IGNORE, HATCH_STYLE_NORMAL, HATCH_STYLE_OUTER,
    LENGTHEN_MODE_DELTA, LENGTHEN_MODE_DYNAMIC, LENGTHEN_MODE_PERCENT, LENGTHEN_MODE_TOTAL,
    MTEXT_ATTACHMENT_MAX, MTEXT_ATTACHMENT_MIN, MTEXT_ATTACHMENT_TOP_LEFT, STRETCH_WINDOW_LASSO,
    STRETCH_WINDOW_POLYGON, STRETCH_WINDOW_RECT, SWEEP_TWIST_LAW_EASED, SWEEP_TWIST_LAW_LINEAR,
    SWEEP_TWIST_LAW_PER_SEGMENT, SWEEP_TWIST_MAX_DEGREES, TEXT_DEFAULT_HEIGHT,
    TEXT_DEFAULT_ROTATION_DEGREES,
};
// Re-exported so the historical `crate::draw_tool::<name>` paths and the public
// `cad_app::circle_radius` (via `lib.rs`) stay valid for the callers that used the
// pre-split module layout.
pub use geometry::{
    arc_parameters, circle_radius, circumscribed_polygon_vertices, ellipse_parameters,
    polygon_vertices, spline_control_points, ArcParameters, EllipseParameters,
    DEFAULT_POLYGON_SIDES, MAX_POLYGON_SIDES, MIN_POLYGON_SIDES,
};
pub(crate) use geometry::{
    mirror_transform, polygon_radius_floor, rotation_transform, scale_transform,
};

#[cfg(test)]
mod tests;
