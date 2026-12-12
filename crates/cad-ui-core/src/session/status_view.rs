//! The status `view` orientation and `navigation` switch blocks.
//!
//! Split out of `status.rs` for the code-size gate; re-exported from there so
//! every existing path is unchanged.

use serde::Serialize;

/// The current view's orientation, projected from the host's **authoritative
/// camera** (host truth, never a UI approximation).
///
/// `mode` is the host's real observation mode (`"2d"` for a plan view, `"3d"`
/// for an orbit view) and `projection` the camera's real projection
/// (`"orthographic"` / `"perspective"`). `eye`/`target`/`up` are the camera's
/// world-space basis, so a renderer or a ViewCube can orient itself without
/// re-deriving the view. The block is `None` when there is no authoritative
/// camera or when any component is non-finite — never a fabricated basis.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CadViewOrientation {
    /// `"2d"` (plan) or `"3d"` (orbit).
    pub mode: String,
    /// `"orthographic"` or `"perspective"`.
    pub projection: String,
    /// Camera eye point in world coordinates.
    pub eye: [f64; 3],
    /// Camera target point in world coordinates.
    pub target: [f64; 3],
    /// Camera up hint in world coordinates.
    pub up: [f64; 3],
}

/// The active 2D plan view's cut plane, or absent when no cut is set.
///
/// This is **view state**, not drawing data: `cut` is the horizontal section
/// elevation in world units, and the host uses it to clip the display and draw
/// the cut contour. It never appears in `.ymodel` as geometry.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CadViewRange {
    pub top: f64,
    pub cut: f64,
    pub bottom: f64,
    pub depth: f64,
    /// The optional rectangular crop in world XY.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub crop: Option<CadViewCrop>,
}

/// A plan view's rectangular crop in world XY.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CadViewCrop {
    pub min_x: f64,
    pub min_y: f64,
    pub max_x: f64,
    pub max_y: f64,
}

/// The host's real navigation/ViewCube switches (host truth for the chrome).
///
/// These are the same values the Options surface persists, projected without a
/// second derivation: `navbar_visible` is the navigation-bar switch,
/// `view_cube_display` the two-bit ViewCube class mask (bit 1 = 3D, bit 2 = 2D),
/// the two `view_cube_in_*` flags the per-class visibility and
/// `orbit_sensitivity_percent` the 3D orbit rate as a percentage of the host's
/// base rate (`100` = the base rate, the same value `cad_settings` reports under
/// `orbitSensitivityPercent`).
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CadNavigation {
    pub navbar_visible: bool,
    pub view_cube_display: u32,
    pub view_cube_in_2d: bool,
    pub view_cube_in_3d: bool,
    /// 3D orbit sensitivity as a percentage of the base rate (`100` = base).
    pub orbit_sensitivity_percent: f64,
    /// Two-finger pan commit threshold in CSS pixels (the same value
    /// `cad_settings` reports under `pinchPanDeadzonePx`).
    pub pinch_pan_deadzone_px: u32,
    /// Two-finger zoom commit threshold in CSS pixels.
    pub pinch_zoom_deadzone_px: u32,
    /// Whether a committed two-finger gesture may switch pan/zoom mid-gesture.
    pub pinch_switch_channel: bool,
}

impl Default for CadNavigation {
    /// The documented host defaults (no user choice yet): navigation bar on,
    /// both ViewCube view classes on, orbit at the base rate (`100` %).
    fn default() -> Self {
        Self {
            navbar_visible: true,
            view_cube_display: 3,
            view_cube_in_2d: true,
            view_cube_in_3d: true,
            orbit_sensitivity_percent: cad_host::DEFAULT_ORBIT_SENSITIVITY_PERCENT,
            pinch_pan_deadzone_px: 8,
            pinch_zoom_deadzone_px: 8,
            pinch_switch_channel: false,
        }
    }
}
