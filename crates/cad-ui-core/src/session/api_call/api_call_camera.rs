//! The `EditorInput` camera and capture operations.
//!
//! Camera placement reuses the existing `cad_set_view` wire shape (eye/target/
//! up + projection + mode), so a plugin cannot drift from the typed camera
//! command the chrome uses. Capture is the same one-shot frame readback
//! `cad_capture` serves: a plugin asks for the current CAD-layer PNG instead of
//! taking a system screenshot.

use cad_app::{Camera, Projection, ProjectionKind};
use serde::Serialize;
use serde_json::{json, Value};

use super::{api_call_invalid_argument, CadApiOutcome, CadApiSnapshot, API_CALL_NO_DOCUMENT};
use crate::session::admission::parse_set_view;
use crate::session::set_view::SetViewCameraArgs;
use crate::session::CadSession;

/// The read-lane camera operation.
pub const API_CALL_CAMERA: &str = "editor.camera";
/// The submit-lane camera placement operation.
pub const API_CALL_SET_CAMERA: &str = "editor.setCamera";
/// The submit-lane frame capture operation.
pub const API_CALL_CAPTURE: &str = "editor.capture";

/// One camera, as the plugin contract reports and accepts it.
///
/// The JSON is exactly [`SetViewCameraArgs`]'s shape (camelCase, internally
/// tagged projection), so a read answer can be passed back to `setCamera`.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CadApiCamera {
    /// Eye point (world).
    pub eye: [f64; 3],
    /// Target point (world).
    pub target: [f64; 3],
    /// Up hint (world).
    pub up: [f64; 3],
    /// Projection; the tag is `kind`.
    pub projection: CadApiProjection,
    /// `"2d"` or `"3d"`, the session's own view mode.
    pub mode: String,
}

/// Projection half of [`CadApiCamera`].
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum CadApiProjection {
    /// World units per logical pixel.
    Orthographic {
        /// World units per logical pixel (strictly positive).
        scale: f64,
    },
    /// Full vertical field of view, radians.
    Perspective {
        /// Full vertical field of view, radians.
        #[serde(rename = "verticalFovRadians")]
        vertical_fov_radians: f64,
    },
}

impl CadApiCamera {
    /// Project the render session's camera into the plugin wire shape.
    pub fn from_camera(camera: Camera, mode: ProjectionKind) -> Self {
        let mode = match mode {
            ProjectionKind::TwoD => "2d",
            ProjectionKind::ThreeD => "3d",
        };
        let projection = match camera.projection {
            Projection::Orthographic { scale } => CadApiProjection::Orthographic { scale },
            Projection::Perspective {
                vertical_fov_radians,
            } => CadApiProjection::Perspective {
                vertical_fov_radians,
            },
        };
        Self {
            eye: [camera.eye.x, camera.eye.y, camera.eye.z],
            target: [camera.target.x, camera.target.y, camera.target.z],
            up: [camera.up.x, camera.up.y, camera.up.z],
            projection,
            mode: mode.to_string(),
        }
    }

    /// The exact answer object (`{"camera": {...}}`).
    pub fn wire_value(&self) -> Value {
        json!({ "camera": self })
    }
}

/// The `EditorInput.editor.camera` answer.
///
/// A snapshot with no document has no camera and refuses
/// [`API_CALL_NO_DOCUMENT`] (the same rule as the selection read).
pub fn api_call_camera(snapshot: &CadApiSnapshot) -> CadApiOutcome {
    if snapshot.document.is_none() {
        return CadApiOutcome::refusal(API_CALL_NO_DOCUMENT);
    }
    match &snapshot.camera {
        Some(camera) => CadApiOutcome::value(camera.wire_value()),
        None => CadApiOutcome::refusal(API_CALL_NO_DOCUMENT),
    }
}

impl CadSession {
    /// Apply `editor.setCamera` parameters through the shared typed-view parser.
    pub(crate) fn set_camera_outcome(&self, parameters: Option<&Value>) -> CadApiOutcome {
        let Some(parameters) = parameters else {
            return CadApiOutcome::refusal(api_call_invalid_argument("camera"));
        };
        let camera: SetViewCameraArgs = match serde_json::from_value(parameters.clone()) {
            Ok(camera) => camera,
            Err(_) => return CadApiOutcome::refusal(api_call_invalid_argument("camera")),
        };
        match parse_set_view(None, Some(camera)) {
            Ok(placement) => match self.set_view(placement) {
                Ok(()) => CadApiOutcome::value(json!({ "accepted": true })),
                Err(error) => CadApiOutcome::refusal(error),
            },
            Err(error) => CadApiOutcome::refusal(error),
        }
    }

    /// Serve `editor.capture`: the current CAD-layer frame as PNG bytes.
    pub(crate) fn capture_outcome(&self) -> CadApiOutcome {
        match self.capture_frame() {
            Ok(frame) => match serde_json::to_value(frame) {
                Ok(value) => CadApiOutcome::value(value),
                Err(error) => CadApiOutcome::refusal(format!("capture.encode_failed: {error}")),
            },
            Err(error) => CadApiOutcome::refusal(error),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use cad_domain::Point3;

    #[test]
    fn the_camera_wire_shape_is_the_set_view_shape() {
        let camera = Camera {
            eye: Point3 {
                x: 0.0,
                y: -10.0,
                z: 10.0,
            },
            target: Point3 {
                x: 0.0,
                y: 0.0,
                z: 0.0,
            },
            up: Point3 {
                x: 0.0,
                y: 0.0,
                z: 1.0,
            },
            projection: Projection::Perspective {
                vertical_fov_radians: 0.5,
            },
        };
        let wire = CadApiCamera::from_camera(camera, ProjectionKind::ThreeD).wire_value();
        assert_eq!(wire["camera"]["mode"], "3d");
        assert_eq!(wire["camera"]["projection"]["kind"], "perspective");
        assert_eq!(wire["camera"]["projection"]["verticalFovRadians"], 0.5);
        assert_eq!(wire["camera"]["eye"], json!([0.0, -10.0, 10.0]));
        // The exact object is accepted back by the typed-view parser.
        let parsed: SetViewCameraArgs =
            serde_json::from_value(wire["camera"].clone()).expect("the read answer is settable");
        assert_eq!(parsed.mode, "3d");
    }

    #[test]
    fn a_snapshot_without_a_document_refuses_the_camera_by_name() {
        let snapshot = CadApiSnapshot {
            document: None,
            symbol_tables: None,
            selection: Vec::new(),
            camera: Some(CadApiCamera::from_camera(
                Camera::top_view_2d(),
                ProjectionKind::TwoD,
            )),
        };
        let outcome = api_call_camera(&snapshot);
        assert!(!outcome.ok);
        assert_eq!(outcome.error.as_deref(), Some(API_CALL_NO_DOCUMENT));
    }
}
