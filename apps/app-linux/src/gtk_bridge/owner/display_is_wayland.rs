#![allow(unused_imports, unused_macros)]
use super::*;

impl GtkOverlayOwner {
    /// Whether this owner is on the GDK Wayland backend.
    pub(crate) fn display_is_wayland(&self) -> bool {
        is_wayland_display(&self.drawing_area.display())
    }

    /// Record a transient "not ready yet" reason once per change and defer (never
    /// a terminal failure).
    pub(crate) fn defer(&mut self, reason: &str) -> Option<Result<(), String>> {
        if pending_reason_changed(self.pending_reason.as_deref(), reason) {
            eprintln!("[probe] bridge waiting: {reason}");
            self.pending_reason = Some(reason.to_string());
        }
        None
    }

    /// Attach the bound render session to the just-created presenter's device.
    ///
    /// `None` means "no session / attached"; `Some(Err)` is a terminal bridge
    /// failure (the session device is failed first so no clean frame can follow).
    pub(crate) fn attach_render_session(&mut self) -> Option<Result<(), String>> {
        let session = self.session.clone()?;
        let (device, queue) = self
            .presenter
            .as_ref()
            .expect("presenter was just set")
            .device_queue();
        if let Some(presenter) = self.presenter.as_ref() {
            session.set_msaa_supported_samples(presenter.supported_msaa_samples());
        }
        if let Err(error) = session.attach_device_with_gpu_time(device, queue, self.gpu_time) {
            session.fail_device(format!("attach_device: {error}"), false);
            let message = format!("render session attach failed: {error}");
            // Ordered release BEFORE the terminal failure: the presenter owns a
            // device that could not be bound to the session, so it must not survive
            // (this is reachable on the CAD path, not only the probe path).
            self.release_gpu();
            self.state = BridgeState::Failed(message.clone());
            eprintln!("[probe] bridge render session attach FAILED (released): {error}");
            return Some(Err(message));
        }
        eprintln!(
            "[probe] bridge: render session attached (generation {})",
            self.generation
        );
        None
    }

    /// Wayland GPU init: create the app-owned child surface over the borrowed GDK
    /// toplevel surface and build the presenter on it.
    ///
    /// Transient states (display/globals/parent surface not ready yet) defer; only
    /// genuinely terminal problems (wrong backend, missing/failed globals, a
    /// replaced parent, the distinct child/parent invariant, or presenter
    /// construction) fail explicitly.
    pub(crate) fn try_init_gpu_wayland(
        &mut self,
        phys_w: u32,
        phys_h: u32,
        scale: i32,
    ) -> Option<Result<(), String>> {
        assert!(
            gtk::is_initialized_main_thread(),
            "gtk bridge wayland init must run on the GTK main thread"
        );
        let Some(top) = self.top_level.window() else {
            return self.defer("top-level GdkWindow is not realized yet");
        };
        // Lazily attach the shim to the borrowed GDK Wayland display. The shim's
        // registry + discovery-sync requests are answered by GTK's own dispatch of
        // the shared queue (this never dispatches or round-trips).
        if self.wayland.is_none() {
            match WaylandSurface::attach(&top.display()) {
                Ok(wayland) => {
                    eprintln!("[probe] bridge wayland: attached to the GDK Wayland display");
                    self.wayland = Some(wayland);
                }
                Err(error) => {
                    self.state = BridgeState::Failed(error.clone());
                    eprintln!("[probe] bridge wayland FAILED (terminal): {error}");
                    return Some(Err(error));
                }
            }
        }
        let readiness = self.wayland.as_ref().expect("attached above").readiness();
        match readiness {
            SubsurfaceReadiness::Pending => {
                return self.defer("waiting for wl_compositor/wl_subcompositor discovery");
            }
            SubsurfaceReadiness::Failed(error) => {
                self.state = BridgeState::Failed(error.clone());
                eprintln!("[probe] bridge wayland FAILED (terminal): {error}");
                return Some(Err(error));
            }
            SubsurfaceReadiness::Ready {
                compositor_version,
                subcompositor_version,
            } => {
                eprintln!(
                    "[probe] bridge wayland: globals ready wl_compositor=v{compositor_version} wl_subcompositor=v{subcompositor_version}"
                );
            }
        }
        // The CAD region's logical origin inside the toplevel: on Wayland the
        // drawing area is a non-native GDK child, so the app-owned subsurface is
        // what actually occupies that rectangle.
        let translation = self
            .drawing_area
            .translate_coordinates(&self.top_level, 0, 0);
        let Some((x, y)) = translation else {
            return self.defer("drawing area has no translation to the toplevel yet");
        };
        let ensure_result = {
            let wayland = self.wayland.as_mut().expect("attached above");
            wayland.ensure_child(&top, x, y, scale)
        };
        match ensure_result {
            Ok(EnsureChild::Created) => {
                // Every (re)created child re-applies `place_below`; record the
                // generation whose first parent commit is now pending.
                super::super::stacking_regression::child_created(self.generation + 1);
            }
            Ok(EnsureChild::Current) => {}
            Ok(EnsureChild::ParentReplaced) => {
                // No presenter exists on this (init) path, so a stale child from a
                // replaced parent can be safely destroyed and re-created once.
                self.release_wayland_child();
                let retry = {
                    let wayland = self.wayland.as_mut().expect("attached above");
                    wayland.ensure_child(&top, x, y, scale)
                };
                match retry {
                    Ok(EnsureChild::Created) => {
                        super::super::stacking_regression::child_created(self.generation + 1);
                    }
                    Ok(EnsureChild::Current) => {}
                    Ok(EnsureChild::ParentReplaced) => {
                        let error = "wayland GDK parent surface replaced twice in one init tick"
                            .to_string();
                        self.state = BridgeState::Failed(error.clone());
                        eprintln!("[probe] bridge wayland FAILED (terminal): {error}");
                        return Some(Err(error));
                    }
                    Err(error) => {
                        self.state = BridgeState::Failed(error.clone());
                        eprintln!("[probe] bridge wayland FAILED (terminal): {error}");
                        return Some(Err(error));
                    }
                }
            }
            Err(error) => {
                self.state = BridgeState::Failed(error.clone());
                eprintln!("[probe] bridge wayland FAILED (terminal): {error}");
                return Some(Err(error));
            }
        }
        let child_and_display = {
            let wayland = self.wayland.as_ref().expect("attached above");
            wayland
                .child_surface()
                .map(|child| (child, wayland.display_ptr()))
        };
        let Some((child, display_ptr)) = child_and_display else {
            return self.defer("child wl_surface is not created yet");
        };
        self.pending_reason = None;

        let Some(display_handle) = NonNull::new(display_ptr as *mut c_void) else {
            let error = "borrowed wl_display is null".to_string();
            self.state = BridgeState::Failed(error.clone());
            eprintln!("[probe] bridge wayland FAILED (terminal): {error}");
            return Some(Err(error));
        };
        let Some(surface_handle) = NonNull::new(child.as_ptr() as *mut c_void) else {
            let error = "child wl_surface is null".to_string();
            self.state = BridgeState::Failed(error.clone());
            eprintln!("[probe] bridge wayland FAILED (terminal): {error}");
            return Some(Err(error));
        };
        eprintln!(
            "[probe] bridge wayland surface: wl_display={:p} child_wl_surface={:p} pos=({x},{y}) scale={scale} phys={phys_w}x{phys_h}",
            display_ptr,
            child.as_ptr(),
        );

        // Same one-read-per-build preference as the X11 path (see above).
        let backend_policy =
            ProbeBackendPolicy::parse(crate::host::wgpu_backend_preference().as_deref());
        // This boundary spans the **whole presenter constructor**. wgpu-hal 30
        // panics (`expect("WaylandSurface failed")`) when `vkCreateWaylandSurfaceKHR`
        // returns an error instead of surfacing `Err`. Any panic inside the
        // constructor unwinds its own locals before we release the child surface, and
        // its bounded payload is preserved in the diagnostic. Terminal: the state
        // becomes `Failed` and is never retried. Only effective under the default
        // unwind strategy (no `panic = "abort"`); deliberately not a general panic
        // net.
        let created = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| unsafe {
            SurfaceProbePresenter::new_from_raw_handles(
                RawDisplayHandle::Wayland(WaylandDisplayHandle::new(display_handle)),
                RawWindowHandle::Wayland(WaylandWindowHandle::new(surface_handle)),
                phys_w,
                phys_h,
                ProbePresentMode::MailboxElseImmediate,
                self.gpu_time,
                backend_policy,
            )
        }));
        let presenter = match created {
            Ok(Ok(presenter)) => presenter,
            Ok(Err(error)) => {
                let message = format!("probe presenter init failed: {error}");
                self.release_wayland_child();
                self.state = BridgeState::Failed(message.clone());
                eprintln!("[probe] bridge wayland presenter FAILED: {error}");
                return Some(Err(message));
            }
            Err(payload) => {
                let message = format!(
                    "presenter construction panicked: {}",
                    panic_payload_message(payload.as_ref())
                );
                // The constructor's locals have already unwound; now release the
                // child surface so it cannot outlive the failed presenter.
                self.release_wayland_child();
                self.state = BridgeState::Failed(message.clone());
                eprintln!("[probe] bridge wayland {message} (terminal)");
                return Some(Err(message));
            }
        };
        eprintln!(
            "[probe] bridge wayland presenter ready generation={} backend={} adapter={} device_type={} present_mode={:?} configure_us={}",
            self.generation + 1,
            presenter.adapter().backend,
            presenter.adapter().name,
            presenter.adapter().device_type,
            presenter.present_mode(),
            presenter.last_configure_us(),
        );
        self.size = (phys_w, phys_h);
        self.presenter = Some(presenter);
        self.state = BridgeState::Ready;
        self.generation += 1;
        // The sub-surface position is parent-relative double-buffered state and is
        // applied on the **parent's** next commit: request a GTK toplevel
        // `queue_draw` so GTK commits it. We never commit the GDK surface ourselves.
        self.top_level.queue_draw();
        if let Some(result) = self.attach_render_session() {
            return Some(result);
        }
        Some(Ok(()))
    }

    /// Sync the Wayland subsurface's logical position / integer buffer scale to
    /// the drawing area's current toplevel-relative origin.
    ///
    /// No-op on X11 or before the child exists. `set_position` is parent-relative
    /// double-buffered state, so when it actually changes this requests a GTK
    /// toplevel `queue_draw` (GTK commits the parent; the app never commits the GDK
    /// surface itself). Re-synced every frame from [`Self::resize_to`].
    pub(crate) fn sync_wayland_layout(&mut self) {
        if self.wayland.is_none() {
            return;
        }
        let scale = self.buffer_scale();
        let Some((x, y)) = self
            .drawing_area
            .translate_coordinates(&self.top_level, 0, 0)
        else {
            return;
        };
        let changed = {
            let wayland = self.wayland.as_mut().expect("checked above");
            match wayland.update_layout(x, y, scale) {
                Ok(changed) => changed,
                Err(error) => {
                    eprintln!("[probe] bridge wayland layout update deferred: {error}");
                    return;
                }
            }
        };
        if !changed {
            return;
        }
        // Re-assert the empty input region when the geometry changed (the child is
        // created with it); never per frame.
        if let Some(wayland) = self.wayland.as_mut() {
            if let Err(error) = wayland.reassert_empty_input() {
                eprintln!("[probe] bridge wayland input-region reassert deferred: {error}");
            }
        }
        self.top_level.queue_draw();
    }

    /// Common pre-presentation native-health check (Wayland only).
    ///
    /// Verifies the shim/protocol is still ready and the GDK parent `wl_surface`
    /// has not been replaced, then performs an **ordered release** (presenter
    /// first, then the child surface) so a stale frame is never submitted. A
    /// replaced parent leaves the owner `Suspended` for re-creation on the next
    /// tick; a shim/protocol failure is terminal (`Failed`). `Ok(())` on X11 or
    /// before a presenter exists.
    pub(crate) fn enforce_wayland_health(&mut self) -> Result<(), String> {
        if self.presenter.is_none() || self.wayland.is_none() {
            return Ok(());
        }
        let health = {
            let current = self
                .top_level
                .window()
                .and_then(|window| crate::wayland_surface::toplevel_surface_ptr(&window));
            self.wayland
                .as_ref()
                .expect("checked above")
                .health(current)
        };
        match health {
            NativeHealth::Healthy => Ok(()),
            NativeHealth::ParentReplaced => {
                // Ordered release: presenter, then child. State becomes Suspended.
                self.release_gpu();
                let message =
                    "wayland GDK parent surface replaced; released for re-create".to_string();
                eprintln!("[probe] bridge wayland: {message}");
                Err(message)
            }
            NativeHealth::ShimFailed(reason) => {
                self.release_gpu();
                self.state = BridgeState::Failed(reason.clone());
                eprintln!("[probe] bridge wayland FAILED (terminal, released): {reason}");
                Err(reason)
            }
        }
    }

    /// Release the app-owned Wayland child surface/subsurface, if any.
    pub(crate) fn release_wayland_child(&mut self) {
        let Some(wayland) = self.wayland.as_mut() else {
            return;
        };
        if wayland.child_surface().is_some() {
            wayland.release_child();
            eprintln!(
                "[probe] bridge: wayland child surface released (before GTK parent unrealize)"
            );
        }
    }
}
