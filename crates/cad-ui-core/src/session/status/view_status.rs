//! The `views` projection of the frozen status wire.
//!
//! `cad_status.views[]` lists the drawing's own named views
//! (`tables/views.json`). Each persisted row already stores its camera, plan
//! work plane and optional plan view range, so this projection copies those
//! real values verbatim (owning the additive `camera`, `workPlane` and
//! `viewRange` keys). A row written before the projection, or by an older host,
//! simply omits the key; no camera, work plane or range is ever invented.

use cad_domain::view::{NamedView, ViewCamera, ViewProjection};
use cad_domain::{Point3, SpaceId};
use serde::Serialize;

use super::{CadViewCrop, CadViewRange};

/// One saved view's camera (`cad_status.views[].camera`).
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CadViewCameraStatus {
    /// Camera eye point in world coordinates.
    pub eye: [f64; 3],
    /// Camera target point in world coordinates.
    pub target: [f64; 3],
    /// Camera up hint in world coordinates.
    pub up: [f64; 3],
    /// The stored projection kind: `"orthographic"` or `"perspective"`.
    pub projection: String,
    /// Orthographic world units per logical pixel; present only for an
    /// orthographic camera.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ortho_scale: Option<f64>,
    /// Perspective full vertical field of view in radians; present only for a
    /// perspective camera.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub perspective_fov_radians: Option<f64>,
}

/// One saved view's plan work plane (`cad_status.views[].workPlane`).
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CadViewWorkPlaneStatus {
    /// The plane origin in world coordinates.
    pub origin: [f64; 3],
    /// The plane U axis in world coordinates.
    pub u: [f64; 3],
    /// The plane V axis in world coordinates.
    pub v: [f64; 3],
}

/// One document named view (`cad_status.views[]`).
///
/// The rows come from the document's own `tables/views.json` table, in table
/// order. `is3d` is the stored 3D flag (an elevation view is a 3D observation
/// camera), and `space` names the drawing space the view was saved in (`model`
/// or `paper`). `camera`, `workPlane` and `viewRange` are additive read-back
/// fields of the same stored row; each is omitted when the host has no value
/// to project (an older host's row carries only `name`/`is3d`/`space`, and a
/// stored view without a plan range omits `viewRange`). The project browser
/// restores a row through the ordinary `VIEW RESTORE <name>` command; nothing
/// here invents a view.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CadViewStatus {
    pub name: String,
    #[serde(rename = "is3d")]
    pub is_3d: bool,
    pub space: String,
    /// The stored camera, or omitted when no camera is projected.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub camera: Option<CadViewCameraStatus>,
    /// The stored plan work plane, or omitted when none is projected.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub work_plane: Option<CadViewWorkPlaneStatus>,
    /// The stored plan view range, or omitted for a 3D view, a view written
    /// before range capture, or an older host.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub view_range: Option<CadViewRange>,
}

impl CadViewStatus {
    /// Project one authoritative stored named-view row verbatim.
    ///
    /// Every field comes from the persisted [`NamedView`]; a missing
    /// `view_range` stays omitted rather than becoming a default range. The
    /// camera and work plane are always stored on a current row, so they are
    /// always projected here.
    pub(crate) fn from_named_view(view: &NamedView) -> Self {
        Self {
            name: view.name.clone(),
            is_3d: view.is_3d,
            space: match view.space {
                SpaceId::Model => "model".to_string(),
                SpaceId::Paper(_) => "paper".to_string(),
                SpaceId::Block(_) => "block".to_string(),
            },
            camera: Some(camera_status(&view.camera)),
            work_plane: Some(CadViewWorkPlaneStatus {
                origin: point3(view.work_plane.origin),
                u: point3(view.work_plane.u),
                v: point3(view.work_plane.v),
            }),
            view_range: view.view_range.map(|range| CadViewRange {
                top: range.top,
                cut: range.cut,
                bottom: range.bottom,
                depth: range.depth,
                crop: range.crop.map(|crop| CadViewCrop {
                    min_x: crop.min_x,
                    min_y: crop.min_y,
                    max_x: crop.max_x,
                    max_y: crop.max_y,
                }),
            }),
        }
    }
}

fn camera_status(camera: &ViewCamera) -> CadViewCameraStatus {
    let (projection, ortho_scale, perspective_fov_radians) = match camera.projection {
        ViewProjection::Orthographic { scale } => ("orthographic".to_string(), Some(scale), None),
        ViewProjection::Perspective {
            vertical_fov_radians,
        } => ("perspective".to_string(), None, Some(vertical_fov_radians)),
    };
    CadViewCameraStatus {
        eye: point3(camera.eye),
        target: point3(camera.target),
        up: point3(camera.up),
        projection,
        ortho_scale,
        perspective_fov_radians,
    }
}

fn point3(point: Point3) -> [f64; 3] {
    [point.x, point.y, point.z]
}

#[cfg(test)]
mod tests {
    use super::*;
    use cad_domain::view::{NamedView, ViewCamera, ViewProjection};
    use cad_domain::{Point3, SpaceId, ViewCrop, ViewRange, WorkPlane};

    fn point(x: f64, y: f64, z: f64) -> Point3 {
        Point3 { x, y, z }
    }

    fn view(projection: ViewProjection, view_range: Option<ViewRange>) -> NamedView {
        let camera = ViewCamera {
            eye: point(1.0, 2.0, 3.0),
            target: point(4.0, 5.0, 6.0),
            up: point(0.0, 1.0, 0.0),
            projection,
        };
        NamedView {
            name: "Saved".to_string(),
            camera,
            is_3d: matches!(projection, ViewProjection::Perspective { .. }),
            saved_2d_camera: camera,
            work_plane: WorkPlane {
                origin: point(0.0, 0.0, 0.5),
                u: point(1.0, 0.0, 0.0),
                v: point(0.0, 1.0, 0.0),
            },
            space: SpaceId::Model,
            view_range,
            hidden: None,
        }
    }

    #[test]
    fn an_orthographic_row_projects_scale_and_omits_perspective_fov() {
        let stored = view(ViewProjection::Orthographic { scale: 2.5 }, None);
        let status = CadViewStatus::from_named_view(&stored);
        let camera = status
            .camera
            .clone()
            .expect("the stored camera is projected");
        assert_eq!(camera.eye, [1.0, 2.0, 3.0]);
        assert_eq!(camera.target, [4.0, 5.0, 6.0]);
        assert_eq!(camera.up, [0.0, 1.0, 0.0]);
        assert_eq!(camera.projection, "orthographic");
        assert_eq!(camera.ortho_scale, Some(2.5));
        assert_eq!(camera.perspective_fov_radians, None);
        assert_eq!(
            status.work_plane,
            Some(CadViewWorkPlaneStatus {
                origin: [0.0, 0.0, 0.5],
                u: [1.0, 0.0, 0.0],
                v: [0.0, 1.0, 0.0],
            })
        );
        assert_eq!(status.view_range, None, "an absent range stays None");

        let wire = serde_json::to_value(&status).expect("the row serializes");
        assert_eq!(wire["camera"]["projection"], "orthographic");
        assert_eq!(wire["camera"]["orthoScale"], 2.5);
        assert!(
            wire["camera"].get("perspectiveFovRadians").is_none(),
            "an orthographic camera omits the perspective FOV key: {wire}"
        );
        assert!(
            wire.get("viewRange").is_none(),
            "a view without a range omits the key: {wire}"
        );
        assert_eq!(
            wire["workPlane"]["origin"],
            serde_json::json!([0.0, 0.0, 0.5])
        );
    }

    #[test]
    fn a_perspective_row_projects_fov_and_the_plan_range_verbatim() {
        let stored = view(
            ViewProjection::Perspective {
                vertical_fov_radians: 0.75,
            },
            Some(ViewRange {
                top: 3.0,
                cut: 1.5,
                bottom: 0.0,
                depth: -1.5,
                crop: Some(ViewCrop {
                    min_x: -10.0,
                    min_y: -5.0,
                    max_x: 10.0,
                    max_y: 5.0,
                }),
            }),
        );
        let status = CadViewStatus::from_named_view(&stored);
        let camera = status
            .camera
            .clone()
            .expect("the stored camera is projected");
        assert_eq!(camera.projection, "perspective");
        assert_eq!(camera.ortho_scale, None);
        assert_eq!(camera.perspective_fov_radians, Some(0.75));
        assert_eq!(
            status.view_range,
            Some(CadViewRange {
                top: 3.0,
                cut: 1.5,
                bottom: 0.0,
                depth: -1.5,
                crop: Some(CadViewCrop {
                    min_x: -10.0,
                    min_y: -5.0,
                    max_x: 10.0,
                    max_y: 5.0,
                }),
            })
        );

        let wire = serde_json::to_value(&status).expect("the row serializes");
        assert_eq!(wire["camera"]["projection"], "perspective");
        assert_eq!(wire["camera"]["perspectiveFovRadians"], 0.75);
        assert!(
            wire["camera"].get("orthoScale").is_none(),
            "a perspective camera omits the orthographic scale key: {wire}"
        );
        assert_eq!(wire["viewRange"]["top"], 3.0);
        assert_eq!(wire["viewRange"]["cut"], 1.5);
        assert_eq!(wire["viewRange"]["bottom"], 0.0);
        assert_eq!(wire["viewRange"]["depth"], -1.5);
        assert_eq!(wire["viewRange"]["crop"]["minX"], -10.0);
        assert_eq!(wire["viewRange"]["crop"]["maxY"], 5.0);
    }
}
