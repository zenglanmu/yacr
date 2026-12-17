//! UCS-aware planar creation support.
//!
//! The interactive click picker resolves a point on the active UCS plane in
//! **world** coordinates. The existing planar builders (RECTANG, CIRCLE, ARC,
//! ELLIPSE, POLYGON, SPLINE, WIPEOUT) validate `+Z` planarity, so a tilted UCS
//! would otherwise refuse every point. The command layer therefore converts the
//! clicked world points into the active UCS's local XY (`z = 0`), runs the
//! existing builder unchanged, and maps the resulting `+Z` geometry to world
//! through the UCS rigid transform. When the active plane is the canonical world
//! XY orientation this is a no-op, preserving every legacy result byte-for-byte.

use super::*;

impl Application {
    /// The active viewport's work plane (world XY when absent).
    pub(crate) fn command_work_plane(&self, command: &Command) -> WorkPlane {
        self.workspace
            .viewports
            .get(&command.viewport)
            .map(|viewport| viewport.work_plane)
            .unwrap_or_else(|| WorkPlane::world_xy(0.0))
    }

    /// True when creation must take the UCS local-plane path.
    pub(crate) fn uses_ucs_plane(plane: &WorkPlane) -> bool {
        plane.normal().is_some() && !plane.is_world_xy()
    }

    /// World points -> UCS local plan points (`z = 0`). On the canonical world
    /// plane the points are returned exactly as supplied.
    pub(crate) fn ucs_local_points(plane: &WorkPlane, points: &[Point3]) -> Vec<Point3> {
        if !Self::uses_ucs_plane(plane) {
            return points.to_vec();
        }
        points
            .iter()
            .map(|world| {
                let local = plane.local_point(*world);
                Point3 {
                    x: local.x,
                    y: local.y,
                    z: 0.0,
                }
            })
            .collect()
    }

    /// Map geometry built in the UCS local `+Z` plane to world space.
    pub(crate) fn ucs_world_geometry(
        plane: &WorkPlane,
        geometry: SemanticGeometry,
    ) -> CadResult<SemanticGeometry> {
        if !Self::uses_ucs_plane(plane) {
            return Ok(geometry);
        }
        cad_db::transform_geometry(&geometry, &plane.transform()).map_err(|error| {
            CadError::InvalidInput(format!(
                "ucs.transform_failed: cannot place the created {} on the active UCS: {error}",
                geometry_kind(&geometry)
            ))
        })
    }
}
