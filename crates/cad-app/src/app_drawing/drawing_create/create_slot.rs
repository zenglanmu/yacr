//! `SLOT <x1> <y1> <x2> <y2> <width>`: one model-space obround.
//!
//! The obround is four real entities on the active layer in model space, written
//! through the shared create funnel so the whole shape is one transaction / one
//! undo step. Contract: [`crate::command_id::draw2::SlotCommand`].

#![allow(unused_imports, unused_macros)]
use super::*;
use crate::app_drawing::draw2_batch::refusal;

impl Application {
    /// `SLOT`: two parallel LINEs plus one semicircular ARC at each endpoint.
    pub(crate) fn slot(
        &mut self,
        session: &SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let CommandPayload::Slot(input) = &command.payload else {
            return Err(refusal(
                "slot.payload",
                "SLOT needs a SlotInput { start, end, width } payload",
            ));
        };
        if !is_finite_point(input.start) || !is_finite_point(input.end) {
            return Err(refusal(
                "slot.invalid_point",
                "both SLOT endpoints must be finite",
            ));
        }
        if !input.width.is_finite() || input.width <= 0.0 {
            return Err(refusal(
                "slot.invalid_width",
                format!("SLOT width must be finite and > 0, got {}", input.width),
            ));
        }
        let dx = input.end.x - input.start.x;
        let dy = input.end.y - input.start.y;
        let length = dx.hypot(dy);
        if !length.is_finite() || length <= 1e-12 {
            return Err(refusal(
                "slot.degenerate",
                "SLOT endpoints must not coincide (the centreline has no XY direction)",
            ));
        }
        // Unit direction along the centreline and its +Z perpendicular.
        let (ux, uy) = (dx / length, dy / length);
        let (nx, ny) = (-uy, ux);
        let half = input.width * 0.5;
        let at = |base: Point3, sx: f64, sy: f64| Point3 {
            x: base.x + sx * half,
            y: base.y + sy * half,
            z: base.z,
        };
        let start_plus = at(input.start, nx, ny);
        let start_minus = at(input.start, -nx, -ny);
        let end_plus = at(input.end, nx, ny);
        let end_minus = at(input.end, -nx, -ny);
        let angle = dy.atan2(dx);
        let normal = Point3 {
            x: 0.0,
            y: 0.0,
            z: 1.0,
        };
        let geometries = vec![
            SemanticGeometry::Line {
                start: start_plus,
                end: end_plus,
            },
            SemanticGeometry::Line {
                start: start_minus,
                end: end_minus,
            },
            // Start cap: sweeps through -u, away from the other endpoint.
            SemanticGeometry::Arc {
                center: input.start,
                normal,
                radius: half,
                start: angle + std::f64::consts::FRAC_PI_2,
                sweep: std::f64::consts::PI,
            },
            // End cap: sweeps through +u, away from the start.
            SemanticGeometry::Arc {
                center: input.end,
                normal,
                radius: half,
                start: angle + std::f64::consts::FRAC_PI_2,
                sweep: -std::f64::consts::PI,
            },
        ];
        self.commit_new_entities(session, command, geometries, "create slot")
    }
}
