//! Host-side UCS helpers shared by typed input, pointer projection and point-cloud
//! placement.
//!
//! The active UCS is `Viewport::work_plane`. These methods are the single
//! bridge between the UI/session input channels (which speak UCS coordinates)
//! and the drawing database (which is always world coordinates).

use super::*;
use cad_domain::{ray_work_plane, CadError, CadResult};

impl HostController {
    /// The active viewport's work plane (world XY when no viewport exists).
    pub fn current_work_plane(&self) -> WorkPlane {
        self.application
            .workspace
            .viewports
            .get(&self.viewport_id)
            .map(|viewport| viewport.work_plane)
            .unwrap_or_else(|| WorkPlane::world_xy(0.0))
    }

    /// Interpret a typed tool point in the active UCS and capture it exactly.
    ///
    /// `relative` adds `(x,y,z)` as a UCS-space offset from the active tool's
    /// last captured point (which is stored in world space), so `@2,0,0` always
    /// means two drawing units along the current UCS X axis. Absolute input maps
    /// through the UCS origin/basis. Non-finite input and relative input without
    /// a base are refused by name, matching the old world-only channel.
    pub fn capture_typed_tool_point(
        &mut self,
        x: f64,
        y: f64,
        z: f64,
        relative: bool,
    ) -> CadResult<bool> {
        if !x.is_finite() || !y.is_finite() || !z.is_finite() {
            return Err(CadError::InvalidInput(
                "tool.point_not_finite: a typed coordinate must be finite".into(),
            ));
        }
        let plane = self.current_work_plane();
        let local = if relative {
            let base = self.session.last_draw_point().ok_or_else(|| {
                CadError::InvalidInput(
                    "tool.point_relative_without_base: a relative coordinate needs a previous point"
                        .into(),
                )
            })?;
            let base_local = plane.local_point(base);
            Point3 {
                x: base_local.x + x,
                y: base_local.y + y,
                z: base_local.z + z,
            }
        } else {
            Point3 { x, y, z }
        };
        let world = plane.world_point(local);
        self.session.capture_exact_point(world)
    }

    /// Intersect the active viewport camera ray at `logical` with the active UCS
    /// plane. Used by pointer-driven point capture when the camera is a 3D camera.
    pub fn screen_point_on_work_plane(&self, logical: [f64; 2]) -> Option<Point3> {
        let viewport = self
            .application
            .workspace
            .viewports
            .get(&self.viewport_id)?;
        if viewport.work_plane.is_world_xy() {
            return viewport.screen_to_world(logical, viewport.logical_size);
        }
        let ray = viewport
            .camera
            .screen_to_ray(logical, viewport.logical_size)?;
        ray_work_plane(ray, &viewport.work_plane)
    }
}
