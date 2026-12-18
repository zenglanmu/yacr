//! Session drafting switches (object snap, display grid, grid snap, SNAPUNIT,
//! ORTHO) as their own `impl SessionState` block.
//!
//! Split out of `session_state.rs` so the struct and its command-facing methods
//! stay inside the file-size gate; nothing here is a second state authority.

use super::*;

/// The `OSMODE` bit for one modelled snap kind, or `0` for a kind outside the
/// six this build models.
///
/// The mapping is the AutoCAD 2024 Object Snap bitcode: endpoint 1, midpoint 2,
/// center 4, quadrant 16, intersection 32, perpendicular 128. The remaining
/// `OSMODE` bits belong to modes the snap engine does not produce; they are
/// stored in the session token but never filter candidates.
pub(crate) fn osnap_bit_for(kind: cad_measure::SnapKind) -> u16 {
    match kind {
        cad_measure::SnapKind::Endpoint => SessionState::OSMODE_ENDPOINT,
        cad_measure::SnapKind::Midpoint => SessionState::OSMODE_MIDPOINT,
        cad_measure::SnapKind::Center => SessionState::OSMODE_CENTER,
        cad_measure::SnapKind::Quadrant => SessionState::OSMODE_QUADRANT,
        cad_measure::SnapKind::LocalIntersection => SessionState::OSMODE_INTERSECTION,
        cad_measure::SnapKind::Perpendicular => SessionState::OSMODE_PERPENDICULAR,
    }
}

/// Whether `mode` enables the bit for `kind`.
///
/// Only the six modelled bits participate; a set unmodelled bit has no effect
/// because no candidate carries a matching kind.
pub(crate) fn osnap_mode_allows(mode: u16, kind: cad_measure::SnapKind) -> bool {
    (mode & osnap_bit_for(kind)) != 0
}

impl SessionState {
    /// AutoCAD 2024's initial `OSMODE` value (`4133`): endpoint (1), center (4),
    /// intersection (32) and the unmodelled extension bit (4096).
    ///
    /// Under this default midpoint (2), quadrant (16) and perpendicular (128)
    /// are **off**, which matches AutoCAD's out-of-the-box behaviour. The
    /// extension bit is stored and preserved but produces no candidates here.
    pub const DEFAULT_OSNAP_MODE: u16 = 4133;
    /// The largest accepted `OSMODE` value (a 15-bit bitcode, `0..=32767`).
    pub const OSMODE_MAX: u16 = 32767;
    /// `OSMODE` bit: endpoint.
    pub const OSMODE_ENDPOINT: u16 = 1;
    /// `OSMODE` bit: midpoint.
    pub const OSMODE_MIDPOINT: u16 = 2;
    /// `OSMODE` bit: center.
    pub const OSMODE_CENTER: u16 = 4;
    /// `OSMODE` bit: quadrant.
    pub const OSMODE_QUADRANT: u16 = 16;
    /// `OSMODE` bit: intersection.
    pub const OSMODE_INTERSECTION: u16 = 32;
    /// `OSMODE` bit: perpendicular.
    pub const OSMODE_PERPENDICULAR: u16 = 128;
    /// Every bit this build's snap engine models (`1 | 2 | 4 | 16 | 32 | 128`).
    pub const OSMODE_MODELLED_BITS: u16 = Self::OSMODE_ENDPOINT
        | Self::OSMODE_MIDPOINT
        | Self::OSMODE_CENTER
        | Self::OSMODE_QUADRANT
        | Self::OSMODE_INTERSECTION
        | Self::OSMODE_PERPENDICULAR;

    /// Parse one `OSMODE` value: ASCII digits only, one token, `0..=32767`.
    ///
    /// A sign, fraction, exponent, extra word or out-of-range integer is
    /// refused (`None`); nothing is clamped.
    pub fn parse_osnap_mode(text: &str) -> Option<u16> {
        let trimmed = text.trim();
        if trimmed.is_empty() || !trimmed.bytes().all(|byte| byte.is_ascii_digit()) {
            return None;
        }
        trimmed
            .parse::<u32>()
            .ok()
            .filter(|value| *value <= u32::from(Self::OSMODE_MAX))
            .map(|value| value as u16)
    }

    /// The session object-snap mode bitcode (`OSMODE`).
    pub fn osnap_mode(&self) -> u16 {
        self.osnap_mode
    }

    /// Set the session object-snap mode bitcode (`SETVAR OSMODE <n>`).
    ///
    /// Session state only: no database write, no revision bump, no history
    /// entry. Unmodelled bits are stored and preserved verbatim; only a value
    /// above [`Self::OSMODE_MAX`] is refused explicitly (never clamped).
    pub fn set_osnap_mode(&mut self, mode: u16) -> CadResult<()> {
        if mode > Self::OSMODE_MAX {
            return Err(CadError::InvalidInput(format!(
                "osmode.invalid_value: OSMODE needs one integer in 0..={}, got {mode}",
                Self::OSMODE_MAX
            )));
        }
        self.osnap_mode = mode;
        Ok(())
    }

    /// Whether the current `OSMODE` enables the bit for one modelled snap kind.
    pub fn osnap_mode_allows(&self, kind: cad_measure::SnapKind) -> bool {
        osnap_mode_allows(self.osnap_mode, kind)
    }

    pub fn mode(&self) -> AppMode {
        self.mode
    }

    /// Whether object snapping is active in this session.
    pub fn snap_enabled(&self) -> bool {
        self.snap_enabled
    }

    /// Enable or disable object snapping for this session.
    ///
    /// Session state only: no database write, no history entry. When disabled,
    /// [`crate::host::HostController::resolve_snap`] returns `Ok(None)` (the raw
    /// point is used) and the snap-hint overlay is empty.
    pub fn set_snap_enabled(&mut self, enabled: bool) {
        self.snap_enabled = enabled;
    }

    /// Flip object snapping and return the new state (F3 binding).
    pub fn toggle_snap(&mut self) -> bool {
        self.snap_enabled = !self.snap_enabled;
        self.snap_enabled
    }

    /// The interaction tolerance with this session's `APERTURE` token applied.
    ///
    /// `base` is the host's configured policy (`view.aperture.sizePixels` turned
    /// into [`TolerancePolicy::interaction_logical_pixels`]). Once `APERTURE <n>`
    /// has set the session token explicitly, that token is authoritative for the
    /// object-snap aperture; until then the configured value is returned
    /// unchanged, so a default session keeps the pre-command aperture bit for
    /// bit. Only the **snap/candidate** aperture moves: `PICKBOX`
    /// ([`TolerancePolicy::pickbox_logical_pixels`]) is a separate quantity and
    /// this command never changes it.
    pub fn interaction_tolerance(&self, base: TolerancePolicy) -> TolerancePolicy {
        if !self.drafting_extras.aperture_explicit() {
            return base;
        }
        TolerancePolicy {
            interaction_logical_pixels: f64::from(self.drafting_extras.aperture()),
            ..base
        }
    }

    /// Whether the display grid overlay is enabled in this session.
    ///
    /// Session/display state only, and **off** when a session is created (the
    /// grid is opt-in). `true` here does not by itself mean the grid is drawn:
    /// the host also requires the persisted `view.overlays.grid` preference, so
    /// the two gates compose with AND.
    pub fn grid_enabled(&self) -> bool {
        self.grid_enabled
    }

    /// Enable or disable the display grid for this session.
    ///
    /// Session state only: no database write, no history entry. This is the
    /// **display** grid only; grid snap has its own switch
    /// ([`SessionState::set_snap_grid_enabled`]).
    pub fn set_grid_enabled(&mut self, enabled: bool) {
        self.grid_enabled = enabled;
    }

    /// Flip the display grid and return the new state (F7 binding).
    pub fn toggle_grid(&mut self) -> bool {
        self.grid_enabled = !self.grid_enabled;
        self.grid_enabled
    }

    /// Whether **grid snap** is active in this session (`SNAP`, F9).
    ///
    /// Session/display state only; the default is `false` (AutoCAD's initial
    /// `SNAP` off).
    pub fn snap_grid_enabled(&self) -> bool {
        self.snap_grid_enabled
    }

    /// Enable or disable grid snap for this session.
    ///
    /// Session state only: no database write, no history entry, no ChangeSet and
    /// no persisted preference. See [`crate::snap`] for the quantisation rule the
    /// capture and preview paths apply while this is on.
    pub fn set_snap_grid_enabled(&mut self, enabled: bool) {
        self.snap_grid_enabled = enabled;
    }

    /// Flip grid snap and return the new state (F9 binding).
    pub fn toggle_snap_grid(&mut self) -> bool {
        self.snap_grid_enabled = !self.snap_grid_enabled;
        self.snap_grid_enabled
    }

    /// The session grid-snap spacing in drawing units (`SNAPUNIT`).
    ///
    /// Session sysvar state only; see [`SessionState::set_snap_spacing`] for the
    /// accepted values and the default.
    pub fn snap_spacing(&self) -> f64 {
        self.snap_spacing
    }

    /// Set the session grid-snap spacing (`SNAPUNIT <value>`).
    ///
    /// Only a finite, strictly positive spacing is stored
    /// ([`crate::snap::snap_spacing_is_valid`]); `0`, a negative value, `NaN` and
    /// the infinities are explicit `InvalidInput` refusals, never a silent clamp
    /// and never a division by zero. Session/display state only: no database
    /// write, no history entry, no ChangeSet and no persisted preference, so it is
    /// allowed in Viewer and Work.
    pub fn set_snap_spacing(&mut self, spacing: f64) -> CadResult<()> {
        if !crate::snap::snap_spacing_is_valid(spacing) {
            return Err(CadError::InvalidInput(
                "snap spacing must be finite and positive".into(),
            ));
        }
        self.snap_spacing = spacing;
        Ok(())
    }

    /// Whether the `ORTHO` drafting constraint is active in this session.
    ///
    /// Session/display state only; the default is `false` (AutoCAD's initial
    /// `ORTHO` off).
    pub fn ortho_enabled(&self) -> bool {
        self.ortho_enabled
    }

    /// Enable or disable the `ORTHO` drafting constraint for this session.
    ///
    /// Session state only: no database write, no history entry, no ChangeSet and
    /// no persisted preference. See [`crate::ortho`] for the rule the capture and
    /// preview paths apply while this is on.
    pub fn set_ortho_enabled(&mut self, enabled: bool) {
        self.ortho_enabled = enabled;
    }

    /// Flip the `ORTHO` drafting constraint and return the new state (F8 binding).
    pub fn toggle_ortho(&mut self) -> bool {
        self.ortho_enabled = !self.ortho_enabled;
        self.ortho_enabled
    }
}
