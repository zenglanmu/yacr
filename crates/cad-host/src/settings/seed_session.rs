impl HostCore {
    /// Apply the persisted interaction values to the live session.
    ///
    /// Called after startup config load and after every authoritative document
    /// replacement (a replacement rebuilds `SessionState`, which would otherwise
    /// reset the switches and the spacing to their defaults). `None` means "the
    /// user never chose", so the session default is left untouched.
    pub(crate) fn seed_session_interaction(&self) {
        let (snap_enabled, hover_preview, grid_snap_enabled, ortho_enabled, snap_spacing) = {
            let store = self.viewer_config.borrow();
            let interaction = &store.effective().interaction;
            (
                interaction.snap_enabled,
                interaction.hover_preview,
                interaction.grid_snap_enabled,
                interaction.ortho_enabled,
                interaction.snap_spacing,
            )
        };
        // The seven dynamic-input preference tokens (`DYNPIVIS`..`DYNINFOTIPS`)
        // are always seeded from the effective preference (defaults applied), so
        // a fresh session mirror and `SETVAR`/`SYSVDLG` reads agree with
        // `cad_settings`/`cad_status` even when the user never chose a value.
        let dyn_settings = self
            .viewer_config
            .borrow()
            .effective()
            .interaction
            .dyn_input_settings();
        self.controller
            .borrow_mut()
            .session
            .set_dyn_input_settings(dyn_settings);
        // `HPASSOC` is a root preference: seed its session mirror from the
        // effective `hatchAssoc` leaf (default `1`) so a fresh session and a
        // document replacement agree with `SETVAR HPASSOC` and the creation path.
        let hatch_assoc = self.hatch_assoc();
        self.controller
            .borrow_mut()
            .session
            .set_hatch_assoc(hatch_assoc);
        // `DIMASSOC` is a root preference too: seed its session mirror from the
        // effective `dimAssoc` leaf (default `2`) so a fresh session and a
        // document replacement agree with `SETVAR DIMASSOC` and the dimension
        // creation paths.
        let dim_assoc = self.dim_assoc();
        self.controller
            .borrow_mut()
            .session
            .set_dim_assoc(dim_assoc)
            .expect("a stored DIMASSOC is in 0..=2");
        // `HPGAPTOL` is a root preference too: seed its session mirror from the
        // effective `hpgapTol` leaf (default `0.0`) so a fresh session and a
        // document replacement agree with `SETVAR HPGAPTOL` and the HATCH
        // creation paths.
        let hpgap_tol = self.hpgap_tol();
        self.controller
            .borrow_mut()
            .session
            .set_hpgap_tol(hpgap_tol)
            .expect("a stored HPGAPTOL is non-negative and finite");
        // `VPLAYEROVERRIDESMODE` is a root preference too: seed its session
        // mirror from the effective `vplayerOverridesMode` leaf (default `1`)
        // so a fresh session and a document replacement agree with
        // `SETVAR VPLAYEROVERRIDESMODE` and the display/plot gate.
        let vplayer_overrides_mode = self.vplayer_overrides_mode();
        self.controller
            .borrow_mut()
            .session
            .set_vplayer_overrides_mode(vplayer_overrides_mode);
        // `ZOOMWHEEL` is a root preference too: seed its session mirror from the
        // effective `zoomWheel` leaf (default `0`) so a fresh session and a
        // document replacement agree with `SETVAR ZOOMWHEEL` and the wheel path.
        let zoom_wheel = self.zoom_wheel();
        self.controller
            .borrow_mut()
            .session
            .set_zoom_wheel_reversed(zoom_wheel);
        // `LAYEREVALCTL`/`SHOWLAYERUSAGE` are root preferences as well: seed
        // their session mirrors from the effective leaves (defaults `1` and `0`)
        // so a fresh session and a document replacement agree with `SETVAR`.
        let layer_eval_ctl = self.layer_eval_ctl();
        self.controller
            .borrow_mut()
            .session
            .set_layer_eval_ctl(layer_eval_ctl);
        let show_layer_usage = self.show_layer_usage();
        self.controller
            .borrow_mut()
            .session
            .set_show_layer_usage(show_layer_usage);
        // `VISRETAINMODE` is a root preference too: seed its session mirror
        // from the effective `visRetainMode` leaf (default `0`) so a fresh
        // session and a document replacement agree with `SETVAR` and the xref
        // attach/reload merge.
        let vis_retain_mode = self.vis_retain_mode();
        self.controller
            .borrow_mut()
            .session
            .set_vis_retain_mode(vis_retain_mode)
            .expect("a stored VISRETAINMODE is in range");
        // `QPMODE`/`QPLOCATION` are persisted root preferences (registry-style):
        // seed their session mirrors from the effective leaves (defaults `-1`
        // and `0`) so a fresh session/replaced document agrees with `SETVAR`.
        let qp_mode = self.qp_mode();
        self.controller
            .borrow_mut()
            .session
            .set_qp_mode(i32::from(qp_mode))
            .expect("a stored QPMODE is in range");
        let qp_location = self.qp_location();
        self.controller
            .borrow_mut()
            .session
            .set_qp_location(qp_location)
            .expect("a stored QPLOCATION is valid");
        if snap_enabled.is_none()
            && hover_preview.is_none()
            && grid_snap_enabled.is_none()
            && ortho_enabled.is_none()
            && snap_spacing.is_none()
        {
            return;
        }
        // AutoCAD saves `SNAP`/`ORTHO`/`SNAPUNIT` **in the drawing**. A
        // `.ymodel` that carries its own `file_settings` block restores those
        // values in `install_snapshot`; the app-level preference must not
        // clobber them on open. A blank/imported document has no such block
        // (or sits at the header default) and keeps the existing seeding.
        let persisted_file_settings = self.controller.borrow().drawing().is_some_and(|drawing| {
            drawing.file_settings() != &cad_db::DocumentFileSettings::default()
        });
        let mut controller = self.controller.borrow_mut();
        if let Some(enabled) = snap_enabled {
            controller.session.set_snap_enabled(enabled);
        }
        if let Some(enabled) = hover_preview {
            controller.session.set_hover_preview(enabled);
        }
        if let Some(enabled) = grid_snap_enabled.filter(|_| !persisted_file_settings) {
            controller.session.set_snap_grid_enabled(enabled);
        }
        if let Some(enabled) = ortho_enabled.filter(|_| !persisted_file_settings) {
            controller.session.set_ortho_enabled(enabled);
        }
        if let Some(spacing) = snap_spacing.filter(|_| !persisted_file_settings) {
            // The effective config is validated (`interaction.snapSpacing` must be
            // finite and > 0), so the session setter cannot refuse it; a refusal
            // here would be a validator bug, not a value to silently replace with
            // the default.
            controller
                .session
                .set_snap_spacing(spacing)
                .expect("a validated interaction.snapSpacing cannot be refused");
        }
    }

    /// Install the configured tolerance policy on the live session.
    ///
    /// The pickbox/aperture are not session switches: they are derived from the
    /// effective config every time they are read. This installer exists for the
    /// two paths that rebuild the controller state out from under the
    /// configuration — startup and document replacement — so a persisted
    /// pickbox/aperture survives open/new exactly like `snapEnabled` does, and for
    /// `sync_render` so a live write reaches the snap engine immediately.
    pub(crate) fn seed_interaction_tolerance(&self) {
        let policy = self.tolerance_policy();
        self.controller.borrow_mut().set_tolerance_policy(policy);
    }
}
