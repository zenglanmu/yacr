#![allow(unused_imports, unused_macros)]
use super::*;

/// The stable refusal a preference write returns when it cannot be made durable.
///
/// The code leads ([`SETTINGS_NOT_PERSISTED`]) so the wire/UI can map it to
/// catalog copy; the store's own reason follows for diagnostics. The caller has
/// already rolled the in-memory change back, so no layer can report a value that
/// would disappear on the next start.
pub(crate) fn preference_persist_refusal(error: &CadError) -> CadError {
    CadError::Unsupported(format!(
        "{SETTINGS_NOT_PERSISTED}: {}",
        store_error_reason(error)
    ))
}
/// The inner reason of a store error, without the `CadError` debug wrapper.
///
/// `CadError::Display` delegates to `Debug`, so `to_string()` on the common
/// string-bearing variants would render `InvalidInput("…")`; diagnostics should
/// carry the reason itself, not the variant name.
pub(crate) fn store_error_reason(error: &CadError) -> String {
    match error {
        CadError::NotImplemented(feature) => (*feature).to_string(),
        CadError::InvalidInput(reason)
        | CadError::Unsupported(reason)
        | CadError::ResourceMissing(reason)
        | CadError::CorruptData(reason)
        | CadError::GpuFailure(reason)
        | CadError::Invariant(reason) => reason.clone(),
        other => other.to_string(),
    }
}
impl HostCore {
    /// Apply a host-allowed user preference and persist the allowed projection.
    ///
    /// The durable write is part of the change, not a follow-up: the store's
    /// previous document is captured first, and a failed persistence restores it
    /// before the refusal is returned. A setting that cannot survive a restart is
    /// therefore **not applied in memory either**, so `cad_settings` (and the
    /// Options dialog's read-back) can never report a value that was never
    /// written. The projection is written from the store, not from a
    /// `ConfigObserver` (which would re-borrow the store while it is mutably
    /// borrowed).
    pub fn apply_user_preference_json(&self, text: &str) -> CadResult<()> {
        self.require_config_idle()?;
        let previous = self.viewer_config.borrow().user_preference_json();
        self.viewer_config
            .borrow_mut()
            .apply_user_preference_json(text)
            .map_err(|error| CadError::InvalidInput(error.to_string()))?;
        self.clear_gestures();
        if let Err(error) = self.persist_preference() {
            self.rollback_user_preference(&previous);
            return Err(preference_persist_refusal(&error));
        }
        self.config_dirty.set(true);
        self.full_dirty.set(true);
        self.sync_render()
    }

    /// Apply a durable preference document that was just read at startup.
    ///
    /// The bytes already exist on disk, so this is the one path that does **not**
    /// require a successful write: a store that cannot re-persist its normalized
    /// projection still honors what the user saved for this session (the caller
    /// records that as a diagnostic). Runtime writes use
    /// [`Self::apply_user_preference_json`], which is all-or-nothing.
    pub(crate) fn load_user_preference(&self, text: &str) -> CadResult<()> {
        self.viewer_config
            .borrow_mut()
            .apply_user_preference_json(text)
            .map_err(|error| CadError::InvalidInput(error.to_string()))?;
        self.clear_gestures();
        self.config_dirty.set(true);
        self.full_dirty.set(true);
        self.sync_render()
    }

    /// Restore a previously accepted preference document after a failed write.
    ///
    /// The snapshot was accepted by this store under the same host config, so
    /// resolving it again succeeds. If it somehow does not, the persistence
    /// refusal remains the authoritative error and the next write or the next
    /// start reconciles the store; this never panics.
    fn rollback_user_preference(&self, previous: &str) {
        let _ = self
            .viewer_config
            .borrow_mut()
            .restore_user_preference_json(previous);
    }

    /// Drop the stored user preference so the host defaults apply again.
    ///
    /// This is a real clear of the single [`ViewerConfigStore`]: the accumulated
    /// preference is emptied, the allowed (now empty) projection is persisted
    /// through the same policy as [`Self::apply_user_preference_json`], and the
    /// config + render inputs are republished. It never fakes success: a failed
    /// persistence restores the previous document (and the backend leaf) and
    /// returns [`SETTINGS_NOT_PERSISTED`], so nothing reads as cleared while the
    /// durable file still holds the old values.
    pub fn clear_user_preference(&self) -> CadResult<()> {
        self.require_config_idle()?;
        let previous = self.viewer_config.borrow().user_preference_json();
        let previous_backend = self.wgpu_backend.borrow().clone();
        let previous_root = self.root_preferences.borrow().clone();
        let previous_recent = self.recent_files.borrow().clone();
        let previous_dyn = self.controller.borrow().session.dyn_input_settings();
        let previous_hatch_assoc = self.controller.borrow().session.hatch_assoc();
        let previous_dim_assoc = self.controller.borrow().session.dim_assoc();
        let previous_hpgap_tol = self.controller.borrow().session.hpgap_tol();
        let previous_vplayer_overrides_mode =
            self.controller.borrow().session.vplayer_overrides_mode();
        let previous_qp_mode = self.controller.borrow().session.qp_mode();
        let previous_qp_location = self.controller.borrow().session.qp_location();
        let previous_zoom_wheel = self.controller.borrow().session.zoom_wheel_reversed();
        let previous_layer_eval_ctl = self.controller.borrow().session.layer_eval_ctl();
        let previous_show_layer_usage = self.controller.borrow().session.show_layer_usage();
        let previous_vis_retain_mode = self.controller.borrow().session.vis_retain_mode();
        self.viewer_config.borrow_mut().clear_user_preference();
        // The seven dynamic-input session mirrors follow the cleared preference
        // (their documented defaults), so a later status/`SETVAR` read cannot
        // report a value the preference file no longer holds.
        let cleared_dyn = self.dyn_input_settings();
        self.controller
            .borrow_mut()
            .session
            .set_dyn_input_settings(cleared_dyn);
        // `HPASSOC` is a persisted root preference too: a real clear drops the
        // leaf and returns the session mirror to its documented `1` default.
        self.controller.borrow_mut().session.set_hatch_assoc(true);
        // `DIMASSOC` is a persisted root preference too: a real clear drops the
        // leaf and returns the session mirror to its documented `2` default.
        self.controller
            .borrow_mut()
            .session
            .set_dim_assoc(2)
            .expect("the documented DIMASSOC default is in 0..=2");
        // `HPGAPTOL` is a persisted root preference too: a real clear drops the
        // leaf and returns the session mirror to its documented `0.0` default.
        self.controller
            .borrow_mut()
            .session
            .set_hpgap_tol(0.0)
            .expect("the documented HPGAPTOL default is valid");
        // `VPLAYEROVERRIDESMODE` is a persisted root preference too: a real
        // clear drops the leaf and returns the session mirror to `1`.
        self.controller
            .borrow_mut()
            .session
            .set_vplayer_overrides_mode(true);
        // `ZOOMWHEEL` is a persisted root preference too: a real clear drops
        // the leaf and returns the session mirror to its `0` default.
        self.controller
            .borrow_mut()
            .session
            .set_zoom_wheel_reversed(false);
        // `LAYEREVALCTL`/`SHOWLAYERUSAGE` are persisted Layer Settings root
        // preferences too: a real clear drops the leaves and returns the session
        // mirrors to their documented `1`/`0` defaults.
        self.controller
            .borrow_mut()
            .session
            .set_layer_eval_ctl(true);
        self.controller
            .borrow_mut()
            .session
            .set_show_layer_usage(false);
        // `VISRETAINMODE` is a persisted root preference too: a real clear
        // drops the leaf and returns the session mirror to its `0` default.
        self.controller
            .borrow_mut()
            .session
            .set_vis_retain_mode(0)
            .expect("the documented VISRETAINMODE default is in range");
        // `QPMODE`/`QPLOCATION` are persisted registry-style root preferences:
        // a real clear drops both leaves and returns the session mirrors to
        // their documented `-1`/`0` defaults.
        self.controller
            .borrow_mut()
            .session
            .set_qp_mode(i32::from(cad_app::SessionState::DEFAULT_QP_MODE))
            .expect("the documented QPMODE default is in range");
        self.controller
            .borrow_mut()
            .session
            .set_qp_location(cad_app::SessionState::DEFAULT_QP_LOCATION)
            .expect("the documented QPLOCATION default is valid");
        // The renderer backend choice is a user preference too, even though it
        // is not a `ViewerConfig` leaf: a real clear resets it to the `auto`
        // default and removes the leaf from the durable document. The five
        // appearance/navigation leaves are reset the same way (documented
        // defaults; no stale leaf survives). Recent drawings are user data, not
        // a setting, but a real clear drops them too: the `recentFiles` leaf is
        // removed with the rest.
        *self.wgpu_backend.borrow_mut() = None;
        *self.root_preferences.borrow_mut() = RootPreferences::default();
        self.recent_files.borrow_mut().clear();
        self.clear_gestures();
        self.config_dirty.set(true);
        self.full_dirty.set(true);
        if let Err(error) = self.persist_preference() {
            self.rollback_user_preference(&previous);
            *self.wgpu_backend.borrow_mut() = previous_backend;
            *self.root_preferences.borrow_mut() = previous_root;
            *self.recent_files.borrow_mut() = previous_recent;
            self.controller
                .borrow_mut()
                .session
                .set_dyn_input_settings(previous_dyn);
            self.controller
                .borrow_mut()
                .session
                .set_hatch_assoc(previous_hatch_assoc);
            self.controller
                .borrow_mut()
                .session
                .set_dim_assoc(previous_dim_assoc)
                .expect("a stored DIMASSOC is in 0..=2");
            self.controller
                .borrow_mut()
                .session
                .set_hpgap_tol(previous_hpgap_tol)
                .expect("a stored HPGAPTOL is valid");
            self.controller
                .borrow_mut()
                .session
                .set_vplayer_overrides_mode(previous_vplayer_overrides_mode);
            self.controller
                .borrow_mut()
                .session
                .set_zoom_wheel_reversed(previous_zoom_wheel);
            self.controller
                .borrow_mut()
                .session
                .set_layer_eval_ctl(previous_layer_eval_ctl);
            self.controller
                .borrow_mut()
                .session
                .set_show_layer_usage(previous_show_layer_usage);
            self.controller
                .borrow_mut()
                .session
                .set_vis_retain_mode(previous_vis_retain_mode)
                .expect("a stored VISRETAINMODE is in range");
            self.controller
                .borrow_mut()
                .session
                .set_qp_mode(i32::from(previous_qp_mode))
                .expect("a stored QPMODE is in range");
            self.controller
                .borrow_mut()
                .session
                .set_qp_location(previous_qp_location)
                .expect("a stored QPLOCATION is valid");
            return Err(preference_persist_refusal(&error));
        }
        self.sync_render()
    }
}
