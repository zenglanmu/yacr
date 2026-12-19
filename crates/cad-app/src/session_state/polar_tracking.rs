//! The polar-tracking session tokens (`AUTOSNAP`, `POLARANG`, `POLARADDANG`,
//! `POLARMODE`, `POLARDIST`, `SNAPTYPE`) as their own `impl SessionState` block.
//!
//! Every token is session/display state: a write touches no database row, no
//! revision, no history entry and no persisted preference (they are registry-style
//! variables, not drawing header values), so all of them are allowed in Viewer and
//! Work. The pure geometry lives in [`crate::polar`]; this file only stores the
//! validated tokens, owns the **`ORTHO` exclusion** and resolves the inputs one
//! constraint needs (base direction, additional angles, PolarSnap spacing).
//!
//! # The tokens
//!
//! | token | storage | initial | domain |
//! |---|---|---|---|
//! | `AUTOSNAP` | bitcode | `63` | `0..=63` (bits `1`, `2`, `4`, `8`, `16`, `32`) |
//! | `POLARANG` | real | `90` | finite, `0 < value < 360` |
//! | `POLARADDANG` | string list | `""` | at most 10 angles in `[0, 360)` |
//! | `POLARMODE` | bitcode | `0` | `0..=15` (bits `1`, `2`, `4`, `8`) |
//! | `POLARDIST` | real | `0` | finite, `>= 0` (`0` = use `SNAPUNIT`) |
//! | `SNAPTYPE` | integer | `0` | `0` (grid snap) or `1` (PolarSnap) |
//!
//! Only `AUTOSNAP` bit `8` (polar tracking) and `POLARMODE` bits `1`/`4` change
//! behaviour here; `AUTOSNAP` bit `16`, `POLARMODE` bits `2`/`8` and the
//! marker/tooltip/magnet bits belong to object snap tracking (OTRACK), which this
//! build does not implement — they are stored and preserved verbatim and are never
//! reported as a capability.
//!
//! # Mutual exclusion
//!
//! Polar tracking and `ORTHO` cannot be on at the same time. Enabling polar
//! tracking clears `ORTHO` ([`SessionState::set_polar_tracking_enabled`]) and
//! enabling `ORTHO` clears the polar bit (`AUTOSNAP` bit `8`) in
//! [`SessionState::set_ortho_enabled`]). Both directions live on the setters, so a
//! `SETVAR`, a status-bar chip and a Drafting Settings checkbox can never leave
//! session in a state where both constraints claim the same point entry.

use super::*;

impl SessionState {
    /// The session `AUTOSNAP` bitcode (initial [`crate::polar::DEFAULT_AUTOSNAP`]).
    pub fn autosnap(&self) -> u16 {
        self.autosnap
    }

    /// Parse one `AUTOSNAP` value: ASCII digits only, one token, `0..=63`.
    ///
    /// A sign, fraction, exponent, extra word or out-of-range integer is refused
    /// (`None`); nothing is clamped.
    pub fn parse_autosnap(text: &str) -> Option<u16> {
        parse_bitcode(text, crate::polar::AUTOSNAP_MAX)
    }

    /// Set the session `AUTOSNAP` bitcode (`SETVAR AUTOSNAP <n>`).
    ///
    /// Session state only. Turning the polar bit on also turns `ORTHO` off (the
    /// documented exclusion); the marker/tooltip/magnet and object-snap-tracking
    /// bits are stored verbatim.
    pub fn set_autosnap(&mut self, bits: u16) -> CadResult<()> {
        if bits > crate::polar::AUTOSNAP_MAX {
            return Err(CadError::InvalidInput(format!(
                "autosnap.invalid_value: AUTOSNAP needs one integer in 0..={}, got {bits}",
                crate::polar::AUTOSNAP_MAX
            )));
        }
        self.autosnap = bits;
        self.apply_polar_ortho_exclusion();
        Ok(())
    }

    /// Whether polar tracking is on (`AUTOSNAP` bit `8`, F10).
    pub fn polar_tracking_enabled(&self) -> bool {
        (self.autosnap & crate::polar::AUTOSNAP_POLAR_TRACKING) != 0
    }

    /// Whether object snap tracking is on (`AUTOSNAP` bit `16`, F11).
    ///
    /// Stored only: this build does not implement object snap tracking, so the bit
    /// changes no capture behaviour and is never advertised as a capability.
    pub fn object_snap_tracking_enabled(&self) -> bool {
        (self.autosnap & crate::polar::AUTOSNAP_OBJECT_SNAP_TRACKING) != 0
    }

    /// Enable or disable polar tracking (F10 / the Drafting Settings checkbox).
    ///
    /// Enabling it clears `ORTHO` (the two constraints are mutually exclusive);
    /// disabling it leaves `ORTHO` as it is. Session state only: no database write,
    /// no history entry, no ChangeSet.
    pub fn set_polar_tracking_enabled(&mut self, enabled: bool) {
        if enabled {
            self.autosnap |= crate::polar::AUTOSNAP_POLAR_TRACKING;
        } else {
            self.autosnap &= !crate::polar::AUTOSNAP_POLAR_TRACKING;
        }
        self.apply_polar_ortho_exclusion();
    }

    /// Flip polar tracking and return the new state (F10 binding).
    pub fn toggle_polar_tracking(&mut self) -> bool {
        let enabled = !self.polar_tracking_enabled();
        self.set_polar_tracking_enabled(enabled);
        enabled
    }

    /// The polar angle increment in degrees (`POLARANG`, initial `90`).
    pub fn polar_increment(&self) -> f64 {
        self.polar_increment
    }

    /// Parse one `POLARANG` value: one plain unsigned decimal in `(0, 360)`.
    pub fn parse_polar_increment(text: &str) -> Option<f64> {
        if !crate::polar::is_plain_decimal(text) {
            return None;
        }
        text.trim()
            .parse::<f64>()
            .ok()
            .filter(|value| crate::polar::polar_increment_is_valid(*value))
    }

    /// Set the polar angle increment (`SETVAR POLARANG <deg>`).
    ///
    /// Zero, a negative value, `360` or larger, `NaN` and the infinities are
    /// explicit refusals, never a clamp. Session state only.
    pub fn set_polar_increment(&mut self, increment: f64) -> CadResult<()> {
        if !crate::polar::polar_increment_is_valid(increment) {
            return Err(CadError::InvalidInput(format!(
                "polarang.invalid_value: POLARANG needs a finite increment in (0, 360) degrees, \
                 got {increment}"
            )));
        }
        self.polar_increment = increment;
        Ok(())
    }

    /// The stored additional polar angles (`POLARADDANG`, possibly empty).
    ///
    /// These are the stored angles; whether they take part in tracking is
    /// [`SessionState::polar_use_additional_angles`] (`POLARMODE` bit `4`) and the
    /// effective list is [`SessionState::polar_additional_effective`].
    pub fn polar_additional(&self) -> &[f64] {
        &self.polar_additional
    }

    /// Parse one `POLARADDANG` value: `;`-separated plain decimals, at most ten.
    pub fn parse_polar_additional(text: &str) -> Option<Vec<f64>> {
        crate::polar::parse_polar_angles(text)
    }

    /// Set the additional polar angles (`SETVAR POLARADDANG <list>`).
    ///
    /// Every entry must be in `[0, 360)` and the list holds at most
    /// [`crate::polar::MAX_POLAR_ADDITIONAL_ANGLES`] angles; an out-of-domain entry
    /// or an over-long list is an explicit refusal, never a silent truncation.
    /// Duplicates are kept as typed (they change nothing, since tracking looks for
    /// the nearest angle).
    pub fn set_polar_additional(&mut self, angles: Vec<f64>) -> CadResult<()> {
        if angles.len() > crate::polar::MAX_POLAR_ADDITIONAL_ANGLES {
            return Err(CadError::InvalidInput(format!(
                "polaraddang.too_many: POLARADDANG stores at most {} angles, got {}",
                crate::polar::MAX_POLAR_ADDITIONAL_ANGLES,
                angles.len()
            )));
        }
        if let Some(bad) = angles
            .iter()
            .find(|angle| !crate::polar::additional_angle_is_valid(**angle))
        {
            return Err(CadError::InvalidInput(format!(
                "polaraddang.invalid_value: POLARADDANG angles must be finite and in [0, 360) \
                 degrees, got {bad}"
            )));
        }
        self.polar_additional = angles;
        Ok(())
    }

    /// The stored `POLARADDANG` list as its canonical `;`-separated string.
    pub fn polar_additional_text(&self) -> String {
        crate::polar::format_polar_angles(&self.polar_additional)
    }

    /// Whether the additional angles take part in tracking (`POLARMODE` bit `4`).
    pub fn polar_use_additional_angles(&self) -> bool {
        (self.polar_mode & crate::polar::POLARMODE_ADDITIONAL_ANGLES) != 0
    }

    /// Whether polar angles are measured from the last segment (`POLARMODE` bit
    /// `1`) instead of the UCS X axis.
    pub fn polar_relative_measurement(&self) -> bool {
        (self.polar_mode & crate::polar::POLARMODE_RELATIVE_TO_LAST_SEGMENT) != 0
    }

    /// The effective additional angles: the stored list while `POLARMODE` bit `4`
    /// is set, otherwise an empty slice.
    pub fn polar_additional_effective(&self) -> &[f64] {
        if self.polar_use_additional_angles() {
            &self.polar_additional
        } else {
            &[]
        }
    }

    /// The session `POLARMODE` bitcode (initial
    /// [`crate::polar::DEFAULT_POLARMODE`]).
    pub fn polar_mode(&self) -> u16 {
        self.polar_mode
    }

    /// Parse one `POLARMODE` value: ASCII digits only, one token, `0..=15`.
    pub fn parse_polar_mode(text: &str) -> Option<u16> {
        parse_bitcode(text, crate::polar::POLARMODE_MAX)
    }

    /// Set the session `POLARMODE` bitcode (`SETVAR POLARMODE <n>`).
    ///
    /// Bits `2` and `8` (object snap tracking) are stored verbatim; only bits `1`
    /// and `4` change tracking behaviour in this build. A value above
    /// [`crate::polar::POLARMODE_MAX`] is an explicit refusal (never clamped).
    pub fn set_polar_mode(&mut self, bits: u16) -> CadResult<()> {
        if bits > crate::polar::POLARMODE_MAX {
            return Err(CadError::InvalidInput(format!(
                "polarmode.invalid_value: POLARMODE needs one integer in 0..={}, got {bits}",
                crate::polar::POLARMODE_MAX
            )));
        }
        self.polar_mode = bits;
        Ok(())
    }

    /// The polar-snap distance (`POLARDIST`, initial `0` = use `SNAPUNIT`).
    pub fn polar_distance(&self) -> f64 {
        self.polar_distance
    }

    /// Parse one `POLARDIST` value: one plain unsigned decimal, finite and `>= 0`.
    pub fn parse_polar_distance(text: &str) -> Option<f64> {
        if !crate::polar::is_plain_decimal(text) {
            return None;
        }
        text.trim()
            .parse::<f64>()
            .ok()
            .filter(|value| crate::polar::polar_distance_is_valid(*value))
    }

    /// Set the polar-snap distance (`SETVAR POLARDIST <value>`).
    ///
    /// Negative, non-finite or non-numeric values are explicit refusals. `0` is
    /// the documented "use the `SNAPUNIT` spacing" value. Session state only.
    pub fn set_polar_distance(&mut self, distance: f64) -> CadResult<()> {
        if !crate::polar::polar_distance_is_valid(distance) {
            return Err(CadError::InvalidInput(format!(
                "polardist.invalid_value: POLARDIST needs a finite distance >= 0 (0 uses the \
                 SNAPUNIT spacing), got {distance}"
            )));
        }
        self.polar_distance = distance;
        Ok(())
    }

    /// The snap style (`SNAPTYPE`): `0` grid snap, `1` PolarSnap.
    pub fn snap_type(&self) -> u8 {
        self.snap_type
    }

    /// Parse one `SNAPTYPE` value: exactly `0` or `1`.
    pub fn parse_snap_type(text: &str) -> Option<u8> {
        let trimmed = text.trim();
        if trimmed.is_empty() || !trimmed.bytes().all(|byte| byte.is_ascii_digit()) {
            return None;
        }
        trimmed.parse::<u32>().ok().and_then(|value| match value {
            0 => Some(crate::polar::SNAP_TYPE_GRID),
            1 => Some(crate::polar::SNAP_TYPE_POLAR),
            _ => None,
        })
    }

    /// Set the snap style (`SETVAR SNAPTYPE 0|1`).
    ///
    /// The closed domain is grid snap (`0`) and PolarSnap (`1`); anything else is
    /// an explicit refusal. Session state only.
    pub fn set_snap_type(&mut self, snap_type: u8) -> CadResult<()> {
        if snap_type != crate::polar::SNAP_TYPE_GRID && snap_type != crate::polar::SNAP_TYPE_POLAR {
            return Err(CadError::InvalidInput(format!(
                "snaptype.invalid_value: SNAPTYPE needs 0 (grid snap) or 1 (PolarSnap), got \
                 {snap_type}"
            )));
        }
        self.snap_type = snap_type;
        Ok(())
    }

    /// The distance spacing PolarSnap applies, or `None` while it is inactive.
    ///
    /// PolarSnap needs both `SNAPTYPE = 1` **and** the grid-snap switch on: the two
    /// are one closed style choice, and a point is never quantised twice. A stored
    /// `POLARDIST` of `0` means "use the `SNAPUNIT` spacing", exactly as documented.
    pub fn polar_snap_spacing(&self) -> Option<f64> {
        if self.snap_type != crate::polar::SNAP_TYPE_POLAR || !self.snap_grid_enabled {
            return None;
        }
        let spacing = if self.polar_distance > 0.0 {
            self.polar_distance
        } else {
            self.snap_spacing
        };
        (spacing.is_finite() && spacing > 0.0).then_some(spacing)
    }

    /// The base direction the polar increments are measured from.
    ///
    /// `0°` (the UCS X axis) for absolute measurement, or the direction of the
    /// active capture's last segment when `POLARMODE` bit `1` is set. With fewer
    /// than two captured points there is no segment, so relative measurement falls
    /// back to `0°` — the honest "no reference yet" reading, never a guessed angle.
    pub fn polar_base_angle(&self) -> f64 {
        if !self.polar_relative_measurement() {
            return 0.0;
        }
        let points = self.captured_points();
        if points.len() < 2 {
            return 0.0;
        }
        let from = points[points.len() - 2];
        let to = points[points.len() - 1];
        crate::polar::direction_degrees(from, to).unwrap_or(0.0)
    }

    /// The resolved polar settings the constraint and the hint share.
    pub fn polar_settings(&self) -> crate::polar::PolarSettings {
        crate::polar::PolarSettings {
            increment_degrees: self.polar_increment,
            base_degrees: self.polar_base_angle(),
            acquisition_degrees: crate::polar::DEFAULT_POLAR_ACQUISITION_DEGREES,
            distance_spacing: self.polar_snap_spacing(),
        }
    }

    /// The input one polar constraint starts from.
    ///
    /// While PolarSnap is inactive this is the grid-snapped point (the documented
    /// object snap → grid snap → constraint order); while PolarSnap is active the
    /// raw point is used, because PolarSnap **replaces** grid snap instead of
    /// stacking on it.
    pub(crate) fn polar_input_point(&self, raw: Point3) -> Point3 {
        if self.polar_snap_spacing().is_some() {
            raw
        } else {
            crate::snap::snap_point(self.snap_grid_enabled, self.snap_spacing, raw)
        }
    }

    /// The live polar tracking hint for the current preview, or `None`.
    ///
    /// Derived on demand from the same inputs the constraint uses (previous point,
    /// grid-snapped cursor, resolved settings), so the chrome can never show a
    /// tracking vector the next click would not use. A pending entity pick is not a
    /// point entry and therefore reports no hint — the same rule
    /// [`SessionState::ortho_previous_point`] documents for `ORTHO`.
    pub fn polar_tracking_hint(&self) -> Option<crate::polar::PolarTrackingHint> {
        if !self.polar_tracking_enabled() {
            return None;
        }
        let previous = self.ortho_previous_point()?;
        let cursor = self.tool_cursor_point()?;
        let input = self.polar_input_point(cursor);
        crate::polar::polar_tracking_hint(
            previous,
            input,
            self.polar_settings(),
            self.polar_additional_effective(),
        )
    }

    /// The active capture's captured points, or an empty slice for an idle/pick
    /// session (the base-direction input).
    pub(crate) fn captured_points(&self) -> &[Point3] {
        match &self.tool {
            ToolState::Drawing(capture) => capture.tool.points(),
            ToolState::Measuring(tool) => tool.points(),
            _ => &[],
        }
    }

    /// The active capture's raw preview cursor, or `None`.
    pub(crate) fn tool_cursor_point(&self) -> Option<Point3> {
        match &self.tool {
            ToolState::Drawing(capture) => capture.tool.cursor(),
            ToolState::Measuring(tool) => tool.cursor(),
            _ => None,
        }
    }

    /// Clear `ORTHO` while polar tracking is on (the one exclusion rule).
    fn apply_polar_ortho_exclusion(&mut self) {
        if self.polar_tracking_enabled() {
            self.ortho_enabled = false;
        }
    }
}

/// Parse one unsigned bitcode: ASCII digits only, one token, `0..=max`.
fn parse_bitcode(text: &str, max: u16) -> Option<u16> {
    let trimmed = text.trim();
    if trimmed.is_empty() || !trimmed.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    trimmed
        .parse::<u32>()
        .ok()
        .filter(|value| *value <= u32::from(max))
        .map(|value| value as u16)
}
