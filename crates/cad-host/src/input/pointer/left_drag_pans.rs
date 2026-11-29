#![allow(unused_imports, unused_macros)]
use super::*;

impl HostCore {
    /// The persisted 2D input scheme: `true` means a primary-button drag pans
    /// instead of box-selecting (`interaction.leftDragPans`, default `false`).
    ///
    /// Read from the effective config per call — the same source the gesture
    /// arbitration uses — so a settings write takes effect on the next drag
    /// without reopening the document and there is no session state to seed. A
    /// missing preference is the documented `false` default, never an invented
    /// `true`.
    pub(crate) fn left_drag_pans(&self) -> bool {
        self.viewer_config
            .borrow()
            .effective()
            .interaction
            .left_drag_pans
    }

    /// Orbit the 3D view by a `(yaw, pitch)` radian delta.
    pub(crate) fn orbit(&self, yaw: f64, pitch: f64) -> CadResult<()> {
        if yaw == 0.0 && pitch == 0.0 {
            return Ok(());
        }
        self.immediate_command(
            CommandId::Orbit,
            CommandPayload::Orbit {
                yaw,
                pitch,
                pole: self.orbit_pole_mode(),
            },
        )
    }
}
/// Base rate of 3D orbit: radians per **logical** pixel at `100` % sensitivity.
///
/// This is only the base rate; the user's multiplier is
/// `interaction.orbitSensitivityPercent` (`100` = this rate), applied by
/// [`orbit_radians_per_pixel`]. The unit is deliberately **logical pixels**, not
/// physical pixels and not "per DPI": a surface already applies its scale factor
/// to the pointer positions, so a per-physical-pixel rate would make the same
/// hand movement rotate twice as fast on a HiDPI display.
pub(crate) const ORBIT_RADIANS_PER_PIXEL: f64 = 0.0035;
/// Defensive bounds on the user multiplier: `25` % and `200` %, the schema's own
/// accepted range. A preference that was hand-edited past validation can never
/// produce a runaway orbit angle.
pub(crate) const ORBIT_SENSITIVITY_MIN_MULTIPLIER: f64 = 0.25;
pub(crate) const ORBIT_SENSITIVITY_MAX_MULTIPLIER: f64 = 2.0;
/// Effective radians of orbit per logical pixel for a sensitivity `percent`.
///
/// `100` is [`ORBIT_RADIANS_PER_PIXEL`], `50` halves it and `200` doubles it. A
/// non-finite or non-positive percentage falls back to the base rate; a finite
/// percentage is clamped into the schema range (`25..=200`, as a multiplier
/// `0.25..=2.0`) rather than trusted, because the orbit path must not depend on
/// the durable document having been validated.
pub(crate) fn orbit_radians_per_pixel(percent: f64) -> f64 {
    let percent = if percent.is_finite() && percent > 0.0 {
        percent
    } else {
        crate::DEFAULT_ORBIT_SENSITIVITY_PERCENT
    };
    let multiplier = (percent / crate::DEFAULT_ORBIT_SENSITIVITY_PERCENT).clamp(
        ORBIT_SENSITIVITY_MIN_MULTIPLIER,
        ORBIT_SENSITIVITY_MAX_MULTIPLIER,
    );
    ORBIT_RADIANS_PER_PIXEL * multiplier
}
/// Convert a 3D orbit drag delta (logical pixels) into `(yaw, pitch)` radians.
///
/// Horizontal drag yaws about world `+Z`; vertical drag pitches about the view
/// right axis. `radians_per_pixel` is the effective rate
/// ([`orbit_radians_per_pixel`]). A non-finite input or rate yields `(0, 0)`
/// rather than poisoning a camera with a NaN angle — the same finite-only
/// contract the shared `OrbitDelta` wire type applies to `cad_orbit`.
pub(crate) fn orbit_delta(from: [f64; 2], to: [f64; 2], radians_per_pixel: f64) -> (f64, f64) {
    let dx = to[0] - from[0];
    let dy = to[1] - from[1];
    if !dx.is_finite() || !dy.is_finite() || !radians_per_pixel.is_finite() {
        return (0.0, 0.0);
    }
    (-dx * radians_per_pixel, dy * radians_per_pixel)
}
/// Euclidean distance between two logical positions.
pub(crate) fn logical_distance(a: [f64; 2], b: [f64; 2]) -> f64 {
    let dx = a[0] - b[0];
    let dy = a[1] - b[1];
    (dx * dx + dy * dy).sqrt()
}
