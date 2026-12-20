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
    /// Session state; the host snapshot saves it in the `.ymodel` header
    /// (`variables.file_settings.grid`), and the command writes no database,
    /// history entry or undo step. This is the **display** grid only; grid
    /// snap has its own switch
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
    /// Session state; the host snapshot saves it in the `.ymodel` header
    /// (`variables.file_settings.snap`). The default is `false` (AutoCAD's
    /// initial `SNAP` off).
    pub fn snap_grid_enabled(&self) -> bool {
        self.snap_grid_enabled
    }

    /// Enable or disable grid snap for this session.
    ///
    /// Session state; the host snapshot saves it in the `.ymodel` header
    /// (`variables.file_settings.snap`), and the command writes no database,
    /// history entry or ChangeSet. See [`crate::snap`] for the quantisation
    /// rule the capture and preview paths apply while this is on.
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
    /// and never a division by zero. Session state; the host snapshot saves it
    /// in the `.ymodel` header (`variables.file_settings.snap_unit`), and the
    /// command writes no database, history entry or ChangeSet, so it is allowed
    /// in Viewer and Work.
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
    /// Session state; the host snapshot saves it in the `.ymodel` header
    /// (`variables.file_settings.ortho`). The default is `false` (AutoCAD's
    /// initial `ORTHO` off).
    pub fn ortho_enabled(&self) -> bool {
        self.ortho_enabled
    }

    /// Enable or disable the `ORTHO` drafting constraint for this session.
    ///
    /// Session state; the host snapshot saves it in the `.ymodel` header
    /// (`variables.file_settings.ortho`), and the command writes no database,
    /// history entry or ChangeSet. See [`crate::ortho`] for the rule the
    /// capture and preview paths apply while this is on.
    ///
    /// Enabling `ORTHO` clears polar tracking (`AUTOSNAP` bit `8`): the two
    /// constraints are mutually exclusive, and the setters own both directions of
    /// that rule (see [`crate::polar`]).
    pub fn set_ortho_enabled(&mut self, enabled: bool) {
        self.ortho_enabled = enabled;
        if enabled {
            self.autosnap &= !crate::polar::AUTOSNAP_POLAR_TRACKING;
        }
    }

    /// Flip the `ORTHO` drafting constraint and return the new state (F8 binding).
    ///
    /// Routed through [`SessionState::set_ortho_enabled`], so the toggle clears
    /// polar tracking exactly like a typed `ORTHO ON` does — one exclusion rule,
    /// never a second copy.
    pub fn toggle_ortho(&mut self) -> bool {
        let enabled = !self.ortho_enabled;
        self.set_ortho_enabled(enabled);
        enabled
    }

    /// The documented initial `QPMODE` value (`-1`): automatic Quick Properties
    /// display is off but the setting is retained.
    pub const DEFAULT_QP_MODE: i16 = -1;
    /// The smallest accepted `QPMODE` value (signed 16-bit minimum).
    pub const QP_MODE_MIN: i32 = -32768;
    /// The largest accepted `QPMODE` value (signed 16-bit maximum).
    pub const QP_MODE_MAX: i32 = 32767;
    /// `QPMODE` value: automatic Quick Properties display off for all objects.
    pub const QP_MODE_OFF: i16 = 0;
    /// `QPMODE` value: automatic Quick Properties display on for all objects.
    pub const QP_MODE_ALL: i16 = 1;
    /// `QPMODE` value: only objects with CUI-supported quick properties.
    ///
    /// This build has no CUI object list, so the chrome treats this value as
    /// "all objects" and says so; the stored value is preserved.
    pub const QP_MODE_CUI_SUPPORTED: i16 = 2;
    /// The documented initial `QPLOCATION` value (`0`): cursor-dependent.
    pub const DEFAULT_QP_LOCATION: u8 = 0;
    /// `QPLOCATION` value: display relative to the cursor position.
    pub const QP_LOCATION_CURSOR: u8 = 0;
    /// `QPLOCATION` value: fixed (static) display position.
    pub const QP_LOCATION_STATIC: u8 = 1;

    /// Parse one `QPMODE` value: one ASCII integer in `-32768..=32767`.
    ///
    /// The optional leading `-` is the only sign accepted; a `+`, fraction,
    /// exponent, extra word or an integer outside the signed 16-bit range is
    /// refused (`None`). Nothing is clamped. Negative values are kept verbatim
    /// (stored, behaviour off); `0`/`1`/`2` keep their documented meanings and
    /// any other positive value behaves as "on for all objects".
    pub fn parse_qp_mode(text: &str) -> Option<i16> {
        let trimmed = text.trim();
        if trimmed.is_empty() {
            return None;
        }
        let digits = trimmed.strip_prefix('-').unwrap_or(trimmed);
        if digits.is_empty() || !digits.bytes().all(|byte| byte.is_ascii_digit()) {
            return None;
        }
        trimmed
            .parse::<i32>()
            .ok()
            .filter(|value| (Self::QP_MODE_MIN..=Self::QP_MODE_MAX).contains(value))
            .map(|value| value as i16)
    }

    /// Parse one `QPLOCATION` value: exactly `0` or `1`.
    ///
    /// A sign, fraction, word or any other integer is refused (`None`); the
    /// closed domain is the two documented modes.
    pub fn parse_qp_location(text: &str) -> Option<u8> {
        let trimmed = text.trim();
        if trimmed.is_empty() || !trimmed.bytes().all(|byte| byte.is_ascii_digit()) {
            return None;
        }
        trimmed
            .parse::<u32>()
            .ok()
            .filter(|value| *value <= u32::from(Self::QP_LOCATION_STATIC))
            .map(|value| value as u8)
    }

    /// The session mirror of the persisted `QPMODE` root preference.
    pub fn qp_mode(&self) -> i16 {
        self.qp_mode
    }

    /// Set the session mirror of `QPMODE` (the host persists the root leaf and
    /// keeps this mirror in step for `SETVAR`/`SYSVDLG` writes).
    ///
    /// No database write, revision bump or history entry. Every value in
    /// `-32768..=32767` is stored verbatim (including negative values and `2`);
    /// an integer outside that range is refused explicitly (never clamped).
    pub fn set_qp_mode(&mut self, mode: i32) -> CadResult<()> {
        if !(Self::QP_MODE_MIN..=Self::QP_MODE_MAX).contains(&mode) {
            return Err(CadError::InvalidInput(format!(
                "qp_mode.invalid_value: QPMODE needs one integer in {}..={}, got {mode}",
                Self::QP_MODE_MIN,
                Self::QP_MODE_MAX
            )));
        }
        self.qp_mode = mode as i16;
        Ok(())
    }

    /// The session mirror of the persisted `QPLOCATION` root preference.
    pub fn qp_location(&self) -> u8 {
        self.qp_location
    }

    /// Set the session mirror of `QPLOCATION` (the host persists the root leaf
    /// and keeps this mirror in step for `SETVAR`/`SYSVDLG` writes).
    ///
    /// `0` (cursor-dependent) and `1` (static) are the closed domain; any other
    /// value is an explicit refusal (never clamped).
    pub fn set_qp_location(&mut self, location: u8) -> CadResult<()> {
        if location > Self::QP_LOCATION_STATIC {
            return Err(CadError::InvalidInput(format!(
                "qp_location.invalid_value: QPLOCATION needs 0 (cursor-dependent) or 1 (static), got {location}"
            )));
        }
        self.qp_location = location;
        Ok(())
    }
}
