#![allow(unused_imports, unused_macros)]
use super::*;

impl Camera {
    /// Orbit the eye about the target by yaw/pitch deltas (radians).
    ///
    /// Uses [`OrbitPoleMode::Clamp`]; see [`Self::orbit_with_mode`].
    pub fn orbit(&mut self, yaw: f64, pitch: f64) -> CadResult<()> {
        self.orbit_with_min_distance(yaw, pitch, MIN_3D_DISTANCE)
    }

    /// [`Self::orbit`] with an explicit minimum eye-to-target distance.
    ///
    /// The orbit preserves the current distance; the floor only matters for a
    /// camera that was already collapsed (an older session, a hand-built
    /// camera), pushing it back out to the model-relative floor instead of
    /// leaving the view stuck inside the geometry. A non-finite/non-positive
    /// floor falls back to [`MIN_3D_DISTANCE`].
    pub fn orbit_with_min_distance(
        &mut self,
        yaw: f64,
        pitch: f64,
        min_distance: f64,
    ) -> CadResult<()> {
        self.orbit_with_mode(yaw, pitch, OrbitPoleMode::Clamp, min_distance)
    }

    /// Orbit with an explicit pole policy (see [`OrbitPoleMode`]).
    ///
    /// The increment is a quaternion composed onto the **whole** view frame:
    /// yaw rotates about world `+Z` (or about the view direction near a pole in
    /// [`OrbitPoleMode::Roll`]), then pitch rotates about the post-yaw screen
    /// right. `up` is carried by the same rotation; it is never re-derived from
    /// the world axes, so leaving an exact top-down view can no longer flip the
    /// screen 180°. The eye-target distance is preserved (with the near-plane
    /// floor applied), and the pole mode decides whether an over-the-pole pitch
    /// is clamped ([`OrbitPoleMode::Clamp`]/[`OrbitPoleMode::Roll`]) or allowed
    /// ([`OrbitPoleMode::Free`]).
    pub fn orbit_with_mode(
        &mut self,
        yaw: f64,
        pitch: f64,
        pole: OrbitPoleMode,
        min_distance: f64,
    ) -> CadResult<()> {
        if !yaw.is_finite() || !pitch.is_finite() {
            return Err(CadError::InvalidInput("orbit angles must be finite".into()));
        }
        let min_distance = if min_distance.is_finite() && min_distance > 0.0 {
            min_distance.max(MIN_3D_DISTANCE)
        } else {
            MIN_3D_DISTANCE
        };
        let distance = self.distance();
        if distance < 1e-9 {
            return Err(CadError::InvalidInput(
                "camera eye and target coincide".into(),
            ));
        }
        // The current orientation (screen basis). `up` is the exact screen up
        // after a previous orbit, or a hint from a standard view; either way the
        // basis below is orthonormal and `Quat` composes from it.
        let orientation = Quat::from_basis(self.view_basis()?);
        let forward = orientation.forward();
        // Mode 3 turns a horizontal drag near a pole into a screen roll instead
        // of an azimuth change. The band is measured from the pole (the view
        // direction within `POLE_ROLL_BAND_RADIANS` of world ±Z).
        let near_pole = forward.z.abs() >= POLE_ROLL_BAND_RADIANS.cos();
        let yaw_axis = match pole {
            OrbitPoleMode::Roll if near_pole => forward,
            _ => Point3 {
                x: 0.0,
                y: 0.0,
                z: 1.0,
            },
        };
        let after_yaw = Quat::from_axis_angle(yaw_axis, yaw).mul(orientation);
        // Pitch about the post-yaw screen right. Because that axis is horizontal
        // (world-Z yaw and a roll about the view axis both keep it so), rotating
        // by an angle changes the elevation by exactly that angle, which is what
        // makes the clamp exact instead of a search.
        let right = after_yaw.right();
        let elevation = after_yaw.forward().z.clamp(-1.0, 1.0).asin();
        let applied_pitch = match pole {
            OrbitPoleMode::Free => pitch,
            OrbitPoleMode::Clamp | OrbitPoleMode::Roll => {
                // An exact-pole camera (a preset or a fresh 2D↔3D switch) can
                // start outside the upright range; clamping against the current
                // elevation keeps the first drag continuous and only lets it
                // move back into range. For an in-range camera this is exactly
                // `[−MAX, MAX]`.
                let lower = -MAX_ELEVATION;
                let upper = MAX_ELEVATION;
                let target = (elevation + pitch).clamp(elevation.min(lower), elevation.max(upper));
                target - elevation
            }
        };
        let rotated = Quat::from_axis_angle(right, applied_pitch).mul(after_yaw);
        // Re-orthonormalise once: the quaternion is unit by construction, but the
        // renderer's look-at contract wants an up vector perpendicular to the
        // view direction (and f64 drift over thousands of drags is real).
        let framed = ViewBasis::from_forward_up(rotated.forward(), rotated.up())?;
        let view_distance = distance.max(min_distance);
        self.eye = add(self.target, scale3(framed.forward, -view_distance));
        self.up = framed.up;
        self.validate()
    }

    /// The world point under the cursor on the plane through the target that is
    /// perpendicular to the view direction. Used internally by zoom-to-cursor.
    pub(crate) fn cursor_on_target_plane(
        &self,
        cursor: [f64; 2],
        size: [f64; 2],
    ) -> Option<Point3> {
        let ray = self.screen_to_ray(cursor, size)?;
        let basis = self.view_basis().ok()?;
        let denom = dot3(ray.direction, basis.forward);
        if denom.abs() < 1e-12 {
            return None;
        }
        // Plane through target with normal = forward.
        let t = dot3(sub(self.target, ray.origin), basis.forward) / denom;
        if !t.is_finite() {
            return None;
        }
        Some(add(ray.origin, scale3(ray.direction, t)))
    }
}
/// World↔screen mapping helpers that are projection-specific 2D conventions.
///
/// Kept separate from [`Camera`] so existing 2D callers (measurement picking)
/// keep working while the same camera object also serves 3D.
impl Camera {
    /// The world point on the horizontal target plane (constant `target.z`) under
    /// a screen cursor in the **top-down 2D** convention.
    ///
    /// This is the legacy 2D mapping used by measurement: it assumes the camera
    /// looks down `-Z`, so it ignores `up` and only uses the projection scale.
    /// For a general view use [`Camera::screen_to_ray`].
    pub fn screen_to_plan_world(
        &self,
        logical: [f64; 2],
        canvas_logical_size: [f64; 2],
    ) -> Option<Point3> {
        if !finite2(logical)
            || !finite2(canvas_logical_size)
            || canvas_logical_size[0] <= 0.0
            || canvas_logical_size[1] <= 0.0
        {
            return None;
        }
        if !self.projection.is_orthographic() {
            // The plan mapping is only defined for the orthographic top view.
            return None;
        }
        let scale = match self.projection {
            Projection::Orthographic { scale } => scale.max(MIN_ORTHO_SCALE),
            Projection::Perspective { .. } => return None,
        };
        let dx = (logical[0] - canvas_logical_size[0] * 0.5) * scale;
        let dy = (logical[1] - canvas_logical_size[1] * 0.5) * scale;
        Some(Point3 {
            x: self.target.x + dx,
            y: self.target.y - dy,
            z: self.target.z,
        })
    }
}
