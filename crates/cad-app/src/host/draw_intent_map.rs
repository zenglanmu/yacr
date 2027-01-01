//! The confirmed-draw intent -> command mapping for [`HostController`].
//!
//! Split out of `host/mod.rs` to keep that module inside the code-size limit.
//! [`HostController::command_for_draw_intent`] is the one place a captured
//! [`crate::DrawIntent`] becomes exactly one [`crate::Command`]; it stays an
//! inherent method on [`HostController`] so the call sites in `host/mod.rs` are
//! unchanged.

use cad_domain::{CadError, CadResult, Point3, SelectionRef};

use crate::command_payload::{
    MirrorOptions, OffsetGapType, OffsetLayer, OffsetMode, OffsetOptions,
};
use crate::{Command, DrawIntent};

use super::HostController;

impl HostController {
    pub(super) fn command_for_draw_intent(
        &self,
        intent: DrawIntent,
        selection: &[SelectionRef],
    ) -> CadResult<Command> {
        let group = intent_group(&intent);
        let (id, payload) = match group {
            IntentGroup::Create => self.create_intent_payload(intent, selection)?,
            IntentGroup::Edit => self.edit_intent_payload(intent, selection)?,
            IntentGroup::Annotate => self.annotate_intent_payload(intent, selection)?,
        };
        Ok(Command {
            schema_version: 1,
            id,
            document: self.document_id,
            viewport: self.viewport_id,
            payload,
        })
    }

    /// Map the two captured STRETCH window corners from world coordinates back to
    /// canvas logical pixels (the convention [`crate::CommandPayload::Stretch`]
    /// uses, matching `BoxSelect`/`ZoomAt`).
    ///
    /// The captured corners are world points, so they must be projected through
    /// the active viewport. A perspective/3D view has no plan mapping and is an
    /// explicit `Unsupported` (3D STRETCH is NOT IMPLEMENTED); a missing viewport
    /// is an explicit `InvalidInput`. This is a pure projection: no database
    /// write, no history.
    fn world_rect_to_logical(&self, rect: [Point3; 2]) -> CadResult<[[f64; 2]; 2]> {
        let viewport = self
            .application
            .workspace
            .viewports
            .get(&self.viewport_id)
            .ok_or_else(|| CadError::InvalidInput("unknown viewport".into()))?;
        let size = viewport.logical_size;
        let mut out = [[0.0; 2]; 2];
        for (slot, world) in out.iter_mut().zip(rect) {
            *slot = viewport
                .camera
                .world_to_screen(world, size)
                .ok_or_else(|| {
                    CadError::Unsupported("STRETCH requires the orthographic plan view".into())
                })?;
        }
        Ok(out)
    }

    /// Map a captured crossing-polygon/lasso ring from world coordinates back to
    /// canvas logical pixels (the [`crate::StretchPolygonCommand`] convention, the
    /// same one [`Self::world_rect_to_logical`] uses for the two-corner window).
    ///
    /// One projection path only: a perspective/3D view has no plan mapping and is
    /// an explicit `Unsupported` (3D STRETCH is NOT IMPLEMENTED), and a missing
    /// viewport is an explicit `InvalidInput`. The ring is never resampled,
    /// simplified or closed here — the capture already closed it, and the command
    /// layer owns every degeneracy refusal.
    fn world_polygon_to_logical(&self, ring: &[Point3]) -> CadResult<Vec<[f64; 2]>> {
        let viewport = self
            .application
            .workspace
            .viewports
            .get(&self.viewport_id)
            .ok_or_else(|| CadError::InvalidInput("unknown viewport".into()))?;
        let size = viewport.logical_size;
        ring.iter()
            .map(|world| {
                viewport
                    .camera
                    .world_to_screen(*world, size)
                    .ok_or_else(|| {
                        CadError::Unsupported("STRETCH requires the orthographic plan view".into())
                    })
            })
            .collect()
    }
}

/// The MTEXT wrap width derived from the two captured opposite corners.
///
/// `|Δx|` is the only span the payload's two-corner model stores: the rectangle's
/// vertical span is a capture-time validity check, not a stored value. The rules
/// mirror RECTANG's command-layer refusals — finite corners, one shared `+Z`
/// plane, a non-degenerate rectangle — so an unusable pair is named and opens no
/// transaction instead of producing a fabricated width (a missing wrap width
/// would silently mean "no wrap", a different layout).
///
/// * `tool.mtext_zero_rect` — a zero width or height (the corners do not define
///   a rectangle), or a non-finite corner;
/// * `CreateMText corners must lie in one +Z plane` — an off-plane pair (the flat
///   `+Z` work-plane subset, exactly like RECTANG/ELLIPSE/POLYGON).
fn mtext_wrap_width(first: Point3, opposite: Point3) -> CadResult<f64> {
    if !first.x.is_finite()
        || !first.y.is_finite()
        || !first.z.is_finite()
        || !opposite.x.is_finite()
        || !opposite.y.is_finite()
        || !opposite.z.is_finite()
    {
        return Err(CadError::InvalidInput(
            "tool.mtext_zero_rect: CreateMText corners must be finite".into(),
        ));
    }
    let z_tolerance = 1e-9 * (1.0 + first.z.abs() + opposite.z.abs());
    if (opposite.z - first.z).abs() > z_tolerance {
        return Err(CadError::InvalidInput(
            "CreateMText corners must lie in one +Z plane".into(),
        ));
    }
    let width = (opposite.x - first.x).abs();
    let height = (opposite.y - first.y).abs();
    if width <= 0.0 || height <= 0.0 {
        return Err(CadError::InvalidInput(
            "tool.mtext_zero_rect: MTEXT needs two corners with distinct X (zero width) and \
             distinct Y (zero height)"
                .into(),
        ));
    }
    Ok(width)
}

#[path = "draw_intent_annotate.rs"]
mod annotate;
#[path = "draw_intent_create.rs"]
mod create;
#[path = "draw_intent_edit.rs"]
mod edit;

/// Which family mapper owns this intent.
#[derive(Clone, Copy)]
enum IntentGroup {
    Create,
    Edit,
    Annotate,
}

fn intent_group(intent: &DrawIntent) -> IntentGroup {
    use DrawIntent::*;
    match intent {
        Line { .. }
        | LineChain { .. }
        | Wall { .. }
        | XLine { .. }
        | Ray { .. }
        | Circle { .. }
        | Circle2P { .. }
        | Circle3P { .. }
        | CircleDiameter { .. }
        | CircleTtr { .. }
        | Arc { .. }
        | Polyline { .. }
        | Freehand { .. }
        | PositionCamera { .. }
        | Walk { .. }
        | LookAround { .. }
        | Wipeout { .. }
        | Rect { .. }
        | Ellipse { .. }
        | Polygon { .. }
        | PolygonCircumscribed { .. }
        | Point { .. }
        | Spline { .. }
        | InsertBlock { .. }
        | Text { .. }
        | MText { .. }
        | TextEdit { .. }
        | MLeader { .. }
        | RectangRotated { .. }
        | Pie { .. }
        | Slice { .. }
        | SlicePlane { .. }
        | SlicePick { .. }
        | ArrayRect
        | ArrayPolar { .. }
        | Hatch
        | HatchPoint { .. }
        | HatchPoints { .. }
        | Boundary { .. }
        | Extrude
        | Revolve
        | FollowMe => IntentGroup::Create,
        Move { .. }
        | Copy { .. }
        | Trim { .. }
        | Extend { .. }
        | Break { .. }
        | BreakAtPoint { .. }
        | Rotate { .. }
        | Scale { .. }
        | Mirror { .. }
        | Offset { .. }
        | CopyBase { .. }
        | PasteClip { .. }
        | PasteBlock { .. }
        | Chamfer { .. }
        | Fillet { .. }
        | ChamferEdge { .. }
        | FilletEdge { .. }
        | PressPull { .. }
        | Align(..)
        | Align3D { .. }
        | Stretch { .. }
        | StretchPolygon { .. } => IntentGroup::Edit,
        _ => IntentGroup::Annotate,
    }
}
