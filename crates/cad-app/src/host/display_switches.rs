//! Session display switches: idle hover preview, object snap, the display grid,
//! grid snap and the `ORTHO` drafting constraint.
//!
//! Each of these is session/display state only: toggling it writes no database,
//! produces no history entry and schedules no ChangeSet, so all of them are
//! allowed in Viewer **and** Work. They are independent of one another and of
//! the persisted preferences with the same-sounding names — `view.overlays.*`
//! gates what is **drawn**, not what the session resolves. The display grid is
//! the one case where both gates compose: the host draws it only when the
//! session switch and `view.overlays.grid` are both on.
//!
//! Two switches here change the **value** a capture stores (see
//! [`crate::SessionState::capture_point`], which applies them in this order):
//!
//! 1. grid snap (`SNAP`, F9) quantises X and Y to the session spacing
//!    ([`crate::snap`]);
//! 2. `ORTHO` then constrains the snapped point to a horizontal or vertical
//!    direction from the tool's previous point ([`crate::ortho`]).
//!
//! Both still have no database, history or preference side effect, and the
//! matching preview cursor goes through the same single session helper.

use super::*;

impl HostController {
    /// The session's object-snap switch (session state only).
    pub fn snap_enabled(&self) -> bool {
        self.session.snap_enabled()
    }

    /// Enable or disable object snapping for this session.
    ///
    /// Session state only: no database write, no history entry, and no change
    /// to the persisted `view.overlays.snapHints` preference (ADR 0014 A.4).
    pub fn set_snap_enabled(&mut self, enabled: bool) {
        self.session.set_snap_enabled(enabled);
    }

    /// Flip object snapping and return the new state (F3 binding).
    pub fn toggle_snap(&mut self) -> bool {
        self.session.toggle_snap()
    }

    /// The session `OSMODE` bitcode (session state only).
    ///
    /// Defaults to [`crate::SessionState::DEFAULT_OSNAP_MODE`] (`4133`). The
    /// snap candidate paths filter by the bits the engine models; unmodelled
    /// bits are stored and preserved verbatim.
    pub fn osnap_mode(&self) -> u16 {
        self.session.osnap_mode()
    }

    /// Set the session `OSMODE` bitcode (`SETVAR OSMODE <n>`).
    ///
    /// Session state only: no database write, no history entry and no change to
    /// any persisted preference.
    pub fn set_osnap_mode(&mut self, mode: u16) -> CadResult<()> {
        self.session.set_osnap_mode(mode)
    }

    /// The session `QPMODE` token (session state only).
    ///
    /// Defaults to -1; 0/1/2 and negative values keep their documented
    /// meanings (negative = off but retained).
    pub fn qp_mode(&self) -> i16 {
        self.session.qp_mode()
    }

    /// Set the session `QPMODE` token (`SETVAR QPMODE <n>`).
    ///
    /// Session state only: no database write, no history entry and no change
    /// to any persisted preference, so it is allowed in Viewer and Work.
    pub fn set_qp_mode(&mut self, mode: i32) -> CadResult<()> {
        self.session.set_qp_mode(mode)
    }

    /// The session `QPLOCATION` token (session state only).
    ///
    /// Defaults to 0 (cursor-dependent); 1 is static.
    pub fn qp_location(&self) -> u8 {
        self.session.qp_location()
    }

    /// Set the session `QPLOCATION` token (`SETVAR QPLOCATION <n>`).
    pub fn set_qp_location(&mut self, location: u8) -> CadResult<()> {
        self.session.set_qp_location(location)
    }

    /// The session `PICKADD` token (User-settings style, session state only).
    ///
    /// Defaults to 2 (add mode); 0/3 replace on an ordinary click, 1/2 add.
    pub fn pickadd(&self) -> i16 {
        self.session.pickadd()
    }

    /// Set the session `PICKADD` token (`SETVAR PICKADD <n>`).
    ///
    /// Session state only: no database write, no revision bump, no history entry
    /// and no change to any persisted preference. One integer in `0..=3`.
    pub fn set_pickadd(&mut self, value: i32) -> CadResult<()> {
        self.session.set_pickadd(value)
    }

    /// Whether the display grid overlay is enabled for this session (`GRID`,
    /// F7).
    ///
    /// The session switch only; the persisted `view.overlays.grid` preference is
    /// a separate gate, and the grid is drawn only when both are on.
    pub fn grid_enabled(&self) -> bool {
        self.session.grid_enabled()
    }

    /// Enable or disable the display grid for this session.
    ///
    /// Session state only: no database write, no history entry, and no change to
    /// the persisted `view.overlays.grid` preference. Display grid only — grid
    /// snap has its own switch ([`HostController::set_snap_grid_enabled`]).
    pub fn set_grid_enabled(&mut self, enabled: bool) {
        self.session.set_grid_enabled(enabled);
        self.sync_file_settings_dirty();
    }

    /// Flip the display grid and return the new state (F7 binding).
    pub fn toggle_grid(&mut self) -> bool {
        let enabled = self.session.toggle_grid();
        self.sync_file_settings_dirty();
        enabled
    }

    /// Whether grid snap is enabled for this session (`SNAP`, F9).
    ///
    /// Session state only; the capture and preview paths read the same flag, so a
    /// rubber band and its commit can never disagree. This is neither object snap
    /// ([`HostController::snap_enabled`]) nor the display grid
    /// ([`HostController::grid_enabled`]).
    pub fn snap_grid_enabled(&self) -> bool {
        self.session.snap_grid_enabled()
    }

    /// Enable or disable grid snap for this session.
    ///
    /// Session state only: no database write, no history entry, and no change to
    /// any persisted preference. See [`crate::snap`] for the constraint itself.
    pub fn set_snap_grid_enabled(&mut self, enabled: bool) {
        self.session.set_snap_grid_enabled(enabled);
        self.sync_file_settings_dirty();
    }

    /// Flip grid snap and return the new state (F9 binding).
    pub fn toggle_snap_grid(&mut self) -> bool {
        let enabled = self.session.toggle_snap_grid();
        self.sync_file_settings_dirty();
        enabled
    }

    /// Whether the session's PBR environment-lighting switch is image-based
    /// (`IBL`).
    ///
    /// Session/display state only; the procedural-IBL render lane reads the same
    /// token. `false` means the shader falls back to the single dominant light
    /// (`LEGACY`).
    pub fn ibl_enabled(&self) -> bool {
        self.session.view_extras.pbr_environment.is_image_based()
    }

    /// The session grid-snap spacing in drawing units (`SNAPUNIT`).
    pub fn snap_spacing(&self) -> f64 {
        self.session.snap_spacing()
    }

    /// Set the session grid-snap spacing (`SNAPUNIT <value>`).
    ///
    /// Session state only: no database write, no history entry, and no change to
    /// any persisted preference. A non-finite or non-positive spacing is an
    /// explicit refusal (never a silent clamp); see
    /// [`crate::SessionState::set_snap_spacing`].
    pub fn set_snap_spacing(&mut self, spacing: f64) -> CadResult<()> {
        self.session.set_snap_spacing(spacing)?;
        self.sync_file_settings_dirty();
        Ok(())
    }

    /// Whether the `ORTHO` drafting constraint is enabled for this session
    /// (`ORTHO`, F8).
    ///
    /// Session state only; the capture and preview paths read the same flag, so a
    /// rubber band and its commit can never disagree.
    pub fn ortho_enabled(&self) -> bool {
        self.session.ortho_enabled()
    }

    /// Enable or disable the `ORTHO` drafting constraint for this session.
    ///
    /// Session state only: no database write, no history entry, and no change to
    /// any persisted preference. See [`crate::ortho`] for the constraint itself.
    pub fn set_ortho_enabled(&mut self, enabled: bool) {
        self.session.set_ortho_enabled(enabled);
        self.sync_file_settings_dirty();
    }

    /// Flip the `ORTHO` drafting constraint and return the new state (F8 binding).
    pub fn toggle_ortho(&mut self) -> bool {
        let enabled = self.session.toggle_ortho();
        self.sync_file_settings_dirty();
        enabled
    }

    /// The session `AUTOSNAP` bitcode (initial `63`).
    ///
    /// Session state only. Bit `8` is polar tracking (F10); bit `16` is object
    /// snap tracking, which is stored and preserved but not implemented.
    pub fn autosnap(&self) -> u16 {
        self.session.autosnap()
    }

    /// Set the session `AUTOSNAP` bitcode (`SETVAR AUTOSNAP <n>`).
    ///
    /// Session state only: no database write, no history entry, and no persisted
    /// preference. Turning the polar bit on also clears `ORTHO` (the documented
    /// exclusion), and the file-settings dirty flag is refreshed because `ORTHO`
    /// is one of the header values a save carries.
    pub fn set_autosnap(&mut self, bits: u16) -> CadResult<()> {
        self.session.set_autosnap(bits)?;
        self.sync_file_settings_dirty();
        Ok(())
    }

    /// Whether polar tracking is on (`AUTOSNAP` bit `8`, F10).
    pub fn polar_tracking_enabled(&self) -> bool {
        self.session.polar_tracking_enabled()
    }

    /// Enable or disable polar tracking for this session.
    ///
    /// Session state only; enabling it clears `ORTHO` (see [`crate::polar`]). The
    /// file-settings dirty flag is refreshed for the same reason as
    /// [`HostController::set_autosnap`].
    pub fn set_polar_tracking_enabled(&mut self, enabled: bool) {
        self.session.set_polar_tracking_enabled(enabled);
        self.sync_file_settings_dirty();
    }

    /// Flip polar tracking and return the new state (F10 binding).
    pub fn toggle_polar_tracking(&mut self) -> bool {
        let enabled = self.session.toggle_polar_tracking();
        self.sync_file_settings_dirty();
        enabled
    }

    /// The session polar angle increment in degrees (`POLARANG`, initial `90`).
    pub fn polar_increment(&self) -> f64 {
        self.session.polar_increment()
    }

    /// Set the session polar angle increment (`SETVAR POLARANG <deg>`).
    pub fn set_polar_increment(&mut self, increment: f64) -> CadResult<()> {
        self.session.set_polar_increment(increment)
    }

    /// The stored additional polar angles (`POLARADDANG`).
    pub fn polar_additional(&self) -> &[f64] {
        self.session.polar_additional()
    }

    /// Set the stored additional polar angles (`SETVAR POLARADDANG <list>`).
    pub fn set_polar_additional(&mut self, angles: Vec<f64>) -> CadResult<()> {
        self.session.set_polar_additional(angles)
    }

    /// The session `POLARMODE` bitcode (initial `0`).
    pub fn polar_mode(&self) -> u16 {
        self.session.polar_mode()
    }

    /// Set the session `POLARMODE` bitcode (`SETVAR POLARMODE <n>`).
    pub fn set_polar_mode(&mut self, bits: u16) -> CadResult<()> {
        self.session.set_polar_mode(bits)
    }

    /// Whether the additional angles take part in tracking (`POLARMODE` bit `4`).
    pub fn polar_use_additional_angles(&self) -> bool {
        self.session.polar_use_additional_angles()
    }

    /// Whether polar angles are measured from the last segment (`POLARMODE` bit
    /// `1`).
    pub fn polar_relative_measurement(&self) -> bool {
        self.session.polar_relative_measurement()
    }

    /// The polar-snap distance (`POLARDIST`, initial `0` = use `SNAPUNIT`).
    pub fn polar_distance(&self) -> f64 {
        self.session.polar_distance()
    }

    /// Set the polar-snap distance (`SETVAR POLARDIST <value>`).
    pub fn set_polar_distance(&mut self, distance: f64) -> CadResult<()> {
        self.session.set_polar_distance(distance)
    }

    /// The snap style (`SNAPTYPE`): `0` grid snap, `1` PolarSnap.
    pub fn snap_type(&self) -> u8 {
        self.session.snap_type()
    }

    /// Set the snap style (`SETVAR SNAPTYPE 0|1`).
    pub fn set_snap_type(&mut self, snap_type: u8) -> CadResult<()> {
        self.session.set_snap_type(snap_type)
    }

    /// The live polar tracking hint for the current preview, or `None`.
    ///
    /// Derived from the same inputs the capture/preview constraint uses
    /// ([`crate::SessionState::polar_tracking_hint`]), so the chrome can never show
    /// a tracking vector the next click would not use.
    pub fn polar_tracking_hint(&self) -> Option<crate::polar::PolarTrackingHint> {
        self.session.polar_tracking_hint()
    }

    /// The dynamic-input field projection for the pending capture step, or `None`.
    ///
    /// Projected from [`crate::SessionState::dyn_input_hint`], the single
    /// authority of the field set, its `ortho_previous_point` base and the
    /// constraint-free cursor delta. The chrome reads it and owns no geometry.
    pub fn dyn_input_hint(&self) -> Option<crate::dyn_input::DynInputHint> {
        self.session.dyn_input_hint()
    }

    /// Whether idle pointer movement previews the entity under the cursor.
    ///
    /// See [`crate::SessionState::hover_preview`] for the default (`true`,
    /// matching AutoCAD's `SELECTIONPREVIEW` initial `3`).
    pub fn hover_preview_enabled(&self) -> bool {
        self.session.hover_preview()
    }

    /// Flip the idle hover entity preview and return the new state.
    ///
    /// Session/display state only: no database write, no history entry and no
    /// ChangeSet. Object-snap markers are unaffected.
    pub fn toggle_hover_preview(&mut self) -> bool {
        self.session.toggle_hover_preview()
    }
}
