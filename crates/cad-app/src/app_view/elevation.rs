//! `ELEVATION <name> <FRONT|BACK|LEFT|RIGHT|TOP>`: define one named elevation
//! view of the model.
//!
//! The command **defines and stores** a view; it does not move the current
//! viewport (the same contract `NEWVIEW WINDOW` has). The camera frames the
//! model-space bounds from the named direction, so restoring the saved view
//! shows the whole model. `TOP` is the 2D plan view (orthographic, the plan
//! path). The four elevations are 3D observation views, and this renderer's 3D
//! path refuses an orthographic 3D frame, so they use a perspective camera
//! fitted to the extents (the documented limitation, not a silent fallback).
//!
//! `TOP` stores the plan view (2D mode); `FRONT`/`BACK`/`LEFT`/`RIGHT` store a
//! 3D observation camera whose saved 2D camera is the viewport's current plan
//! camera, exactly like an ordinary orbit excursion.

use super::*;

use crate::camera::{Camera, Projection, MIN_ORTHO_SCALE};

impl Application {
    /// `ELEVATION`: define one named elevation view from the model bounds.
    pub(crate) fn elevation_view(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let input = match &command.payload {
            CommandPayload::Architecture(ArchCommand::ElevationView(input)) => input.clone(),
            // The bare form (the View ribbon's Elevation row) stores a front
            // elevation under the next free name; the typed form names both.
            CommandPayload::None => ElevationInput {
                name: format!(
                    "Elevation {}",
                    self.drawing(command.document)?.named_views().len() + 1
                ),
                direction: "FRONT".to_string(),
            },
            _ => {
                return Err(CadError::InvalidInput(
                    "elevation.payload: ELEVATION takes <name> <FRONT|BACK|LEFT|RIGHT|TOP>".into(),
                ))
            }
        };
        let direction = match input.direction.trim().to_ascii_uppercase().as_str() {
            "FRONT" => ElevationDirection::Front,
            "BACK" => ElevationDirection::Back,
            "LEFT" => ElevationDirection::Left,
            "RIGHT" => ElevationDirection::Right,
            "TOP" | "PLAN" => ElevationDirection::Top,
            other => {
                return Err(CadError::InvalidInput(format!(
                    "elevation.direction: expected FRONT, BACK, LEFT, RIGHT or TOP, got {other:?}"
                )))
            }
        };
        // Copy the viewport values this command reads before the later
        // `&mut self` named-view write (the stored `Viewport` is not `Clone`).
        let (logical_size, work_plane, saved_2d) = {
            let viewport = self
                .workspace
                .viewports
                .get(&command.viewport)
                .ok_or_else(|| CadError::InvalidInput("unknown viewport".into()))?;
            (
                viewport.logical_size,
                viewport.work_plane,
                viewport.view_mode.saved_2d_camera(),
            )
        };
        let (min, max) = self.drawing(command.document)?.bounds().ok_or_else(|| {
            CadError::InvalidInput(
                "elevation.empty_model: the drawing has no model-space geometry to frame".into(),
            )
        })?;
        let centre = Point3 {
            x: (min.x + max.x) * 0.5,
            y: (min.y + max.y) * 0.5,
            z: (min.z + max.z) * 0.5,
        };
        let extent = Point3 {
            x: (max.x - min.x).max(1e-6),
            y: (max.y - min.y).max(1e-6),
            z: (max.z - min.z).max(1e-6),
        };
        let width = logical_size[0].max(1.0);
        let height = logical_size[1].max(1.0);
        // The in-plane extents of the requested view, as (horizontal, vertical).
        let (horizontal, vertical) = match direction {
            ElevationDirection::Top => (extent.x, extent.y),
            ElevationDirection::Front | ElevationDirection::Back => (extent.x, extent.z),
            ElevationDirection::Left | ElevationDirection::Right => (extent.y, extent.z),
        };
        let scale =
            ((horizontal / width).max(vertical / height) * ELEVATION_MARGIN).max(MIN_ORTHO_SCALE);
        // A 3D observation view must use a perspective camera (the renderer's 3D
        // path refuses an orthographic 3D frame). Fit the requested extents into
        // one vertical field of view and place the eye far enough back for both
        // the horizontal and the vertical span.
        let half_vertical = (vertical * 0.5 * ELEVATION_MARGIN).max(1e-6);
        let half_horizontal = (horizontal * 0.5 * ELEVATION_MARGIN).max(1e-6);
        let half_fov_tan = (ELEVATION_FOV_RADIANS * 0.5).tan();
        let distance = (half_vertical / half_fov_tan)
            .max(half_horizontal / (half_fov_tan * (width / height).max(1e-6)))
            + extent.y.max(extent.z) * 0.5;
        let reach = distance.max(1.0);
        let (camera, view_mode) = match direction {
            ElevationDirection::Top => {
                let camera = Camera {
                    eye: Point3 {
                        x: centre.x,
                        y: centre.y,
                        z: max.z + reach,
                    },
                    target: Point3 {
                        x: centre.x,
                        y: centre.y,
                        z: centre.z,
                    },
                    up: Point3 {
                        x: 0.0,
                        y: 1.0,
                        z: 0.0,
                    },
                    projection: Projection::Orthographic { scale },
                };
                (camera, ViewMode2d3d::TwoD { saved: camera })
            }
            _ => {
                let dir = match direction {
                    ElevationDirection::Front => [0.0, -1.0, 0.0],
                    ElevationDirection::Back => [0.0, 1.0, 0.0],
                    ElevationDirection::Left => [-1.0, 0.0, 0.0],
                    ElevationDirection::Right => [1.0, 0.0, 0.0],
                    ElevationDirection::Top => unreachable!(),
                };
                let camera = Camera {
                    eye: Point3 {
                        x: centre.x + dir[0] * reach,
                        y: centre.y + dir[1] * reach,
                        z: centre.z + dir[2] * reach,
                    },
                    target: centre,
                    up: Point3 {
                        x: 0.0,
                        y: 0.0,
                        z: 1.0,
                    },
                    projection: Projection::Perspective {
                        vertical_fov_radians: ELEVATION_FOV_RADIANS,
                    },
                };
                (camera, ViewMode2d3d::ThreeD { saved_2d })
            }
        };
        let snapshot = ViewSnapshot {
            camera,
            view_mode,
            work_plane,
        };
        self.persist_named_view(
            session,
            command,
            &input.name,
            snapshot,
            "view.elevation",
            &format!("ELEVATION {} {}", input.name, direction.as_str()),
        )
    }
}

/// The one margin an elevation frame uses beyond the model extents.
const ELEVATION_MARGIN: f64 = 1.1;
/// The vertical field of view of an elevation's perspective camera (radians).
const ELEVATION_FOV_RADIANS: f64 = 0.6;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ElevationDirection {
    Front,
    Back,
    Left,
    Right,
    Top,
}

impl ElevationDirection {
    fn as_str(self) -> &'static str {
        match self {
            ElevationDirection::Front => "FRONT",
            ElevationDirection::Back => "BACK",
            ElevationDirection::Left => "LEFT",
            ElevationDirection::Right => "RIGHT",
            ElevationDirection::Top => "TOP",
        }
    }
}
