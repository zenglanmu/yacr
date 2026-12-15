//! Wire pointer input for the read-only viewer.
//!
//! The shared React chrome sends the same `ProbeInput` JSON it sends to every
//! native host. The viewer interprets only the navigation/selection subset:
//! middle-drag or touch-drag pans, wheel/pinch zooms, a primary click picks the
//! entity under the cursor, and every edit/tool gesture is intentionally absent.

use serde::Deserialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum InputKind {
    PointerDown,
    PointerMove,
    PointerUp,
    PointerCancel,
    Wheel,
    Resize,
    Blur,
    PointerLeave,
    PointerDouble,
    Pinch,
}

impl InputKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::PointerDown => "pointer_down",
            Self::PointerMove => "pointer_move",
            Self::PointerUp => "pointer_up",
            Self::PointerCancel => "pointer_cancel",
            Self::Wheel => "wheel",
            Self::Resize => "resize",
            Self::Blur => "blur",
            Self::PointerLeave => "pointer_leave",
            Self::PointerDouble => "pointer_double",
            Self::Pinch => "pinch",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProbeDevice {
    #[default]
    Mouse,
    Touch,
    Pen,
}

fn default_sequence() -> u64 {
    0
}

#[derive(Debug, Clone, Deserialize)]
pub struct ProbeInput {
    #[serde(default = "default_sequence")]
    pub sequence: u64,
    pub kind: InputKind,
    #[serde(default)]
    pub x: Option<f32>,
    #[serde(default)]
    pub y: Option<f32>,
    #[serde(default)]
    pub dx: Option<f32>,
    #[serde(default)]
    pub dy: Option<f32>,
    #[serde(default)]
    pub scale: Option<f32>,
    #[serde(default)]
    pub width: Option<f32>,
    #[serde(default)]
    pub height: Option<f32>,
    #[serde(default)]
    pub dpr: Option<f32>,
    #[serde(default)]
    pub button: Option<i32>,
    #[serde(default)]
    pub shift: Option<bool>,
    #[serde(default)]
    pub control: Option<bool>,
    #[serde(default)]
    pub device: Option<ProbeDevice>,
}

#[derive(Debug, Clone)]
pub struct Press {
    pub x: f64,
    pub y: f64,
    pub last_x: f64,
    pub last_y: f64,
    pub button: i32,
    pub device: ProbeDevice,
    pub moved: bool,
}

#[derive(Debug, Default)]
pub struct InputState {
    pub sequence: u64,
    pub press: Option<Press>,
    pub pan: Option<(f64, f64)>,
}

impl InputState {
    pub fn next_sequence(&mut self, incoming: u64) -> u64 {
        self.sequence = self.sequence.max(incoming).saturating_add(1);
        self.sequence
    }
}

pub const ZOOM_IN_FACTOR: f64 = 1.25;
pub const ZOOM_OUT_FACTOR: f64 = 1.0 / ZOOM_IN_FACTOR;
pub const WHEEL_FACTOR_PER_LOGICAL_PX: f64 = 0.0015;
pub const WHEEL_MIN_FACTOR: f64 = 0.2;
pub const WHEEL_MAX_FACTOR: f64 = 5.0;
pub const CLICK_SLOP_PX: f64 = 4.0;

/// The zoom factor for one coalesced DOM wheel delta (screen pixels).
///
/// Matches the native host's `1 + delta_logical * 0.0015` rule, with the DOM
/// sign inverted once (wheel up = negative `deltaY` = zoom in), clamped to the
/// host's accepted wheel range.
pub fn wheel_factor(delta_y: f64) -> f64 {
    if !delta_y.is_finite() {
        return 1.0;
    }
    (1.0 - delta_y * WHEEL_FACTOR_PER_LOGICAL_PX).clamp(WHEEL_MIN_FACTOR, WHEEL_MAX_FACTOR)
}

/// Map a canvas-local CSS point to world XY on the 2D plan plane.
pub fn screen_to_world(
    camera: &cad_app::Camera,
    logical: [f64; 2],
    point: [f64; 2],
) -> Option<[f64; 3]> {
    let params = camera.camera2d_params().ok()?;
    let world_per_px = params.world_per_px;
    if !(world_per_px.is_finite() && world_per_px > 0.0) {
        return None;
    }
    let x = params.center.x + (point[0] - logical[0] * 0.5) * world_per_px;
    let y = params.center.y - (point[1] - logical[1] * 0.5) * world_per_px;
    if !(x.is_finite() && y.is_finite()) {
        return None;
    }
    Some([x, y, 0.0])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wheel_up_zooms_in_and_wheel_down_zooms_out() {
        assert!(wheel_factor(-100.0) > 1.0);
        assert!(wheel_factor(100.0) < 1.0);
        assert_eq!(wheel_factor(f64::NAN), 1.0);
    }

    #[test]
    fn probe_input_decodes_the_shared_camel_wire() {
        let input: ProbeInput = serde_json::from_str(
            r#"{"sequence":4,"kind":"pointer_up","x":10,"y":20,"button":0,"device":"mouse"}"#,
        )
        .expect("wire input decodes");
        assert_eq!(input.kind, InputKind::PointerUp);
        assert_eq!(input.x, Some(10.0));
        assert_eq!(input.device, Some(ProbeDevice::Mouse));
    }
}
