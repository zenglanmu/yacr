#![allow(unused_imports, unused_macros)]
use super::*;

impl MacosCadSurface {
    /// Create the CAD child view below the child WKWebView and remember both
    /// anchors.
    ///
    /// The presenter is **not** created here: it waits for the accepted CAD rect
    /// (see [`Self::try_init_gpu`]). The child starts hidden at 1×1 and is shown
    /// on the first accepted layout.
    pub fn install(window: &tauri::Window, gpu_time: GpuTimeConfig) -> Result<Self, String> {
        let mtm = MainThreadMarker::new().ok_or_else(|| {
            "the macOS CAD child view must be installed on the host main thread".to_string()
        })?;
        let content = window
            .ns_view()
            .map_err(|error| format!("window ns_view unavailable: {error}"))?;
        let content = NonNull::new(content.cast::<NSView>())
            .ok_or_else(|| "window ns_view is null".to_string())?;
        // The child webview is a direct subview of the content view (wry's
        // `build_as_child` path). It is located by class rather than through
        // `tauri::Webview::inner()`: that accessor lives on `PlatformWebview`,
        // which is only reachable from the asynchronous `with_webview` callback.
        // SAFETY: live content view on the host main thread (see `install`).
        let content_ref: &NSView = unsafe { content.as_ref() };
        let webview = find_webview_view(content_ref)
            .ok_or_else(|| "WKWebView subview not found after add_child".to_string())?;

        let cad = NSView::new(mtm);
        cad.setFrame(NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(1.0, 1.0)));
        // Hidden until the first accepted DOM rect: a 1×1 visible Metal surface
        // would otherwise flash at the window's origin.
        cad.setHidden(true);
        // No autoresizing mask: the frame is driven only by the accepted React
        // CAD rect, never by the window. AppKit coordinates are bottom-left and
        // the view is not flipped, so `apply_layout` converts the DOM top-left
        // origin.
        cad.setAutoresizingMask(NSAutoresizingMaskOptions::empty());
        // SAFETY: both pointers were just obtained from live Tauri objects on the
        // main thread; the window outlives this surface (the host releases the
        // surface before the window is torn down).
        let webview_ref: &NSView = unsafe { webview.as_ref() };
        content_ref.addSubview_positioned_relativeTo(
            &cad,
            NSWindowOrderingMode::Below,
            Some(webview_ref),
        );

        Ok(Self {
            _not_send_sync: PhantomData,
            content,
            webview,
            cad,
            presenter: None,
            desired: (0, 0),
            frame: (0.0, 0.0, 0.0, 0.0),
            state: BridgeState::AwaitingMap,
            generation: 0,
            session: None,
            gpu_time,
            order_logged: false,
            order_failure_logged: false,
        })
    }

    /// The physical CAD rectangle last applied (also the desired surface size).
    pub fn desired_size(&self) -> (u32, u32) {
        self.desired
    }

    /// The presenter's current surface size, if initialized.
    pub fn surface_size(&self) -> Option<(u32, u32)> {
        self.presenter
            .as_ref()
            .map(SurfaceProbePresenter::surface_size)
    }

    /// Adapter description, if initialized.
    pub fn adapter(&self) -> Option<&cad_render_wgpu::ProbeAdapterInfo> {
        self.presenter.as_ref().map(SurfaceProbePresenter::adapter)
    }

    /// Present mode, if initialized.
    pub fn present_mode(&self) -> Option<cad_render_wgpu::wgpu::PresentMode> {
        self.presenter
            .as_ref()
            .map(SurfaceProbePresenter::present_mode)
    }

    /// The current lifecycle state.
    pub fn state(&self) -> &BridgeState {
        &self.state
    }

    /// Whether GPU init failed (explicit, never a fallback).
    pub fn failure(&self) -> Option<&str> {
        match &self.state {
            BridgeState::Failed(message) => Some(message.as_str()),
            _ => None,
        }
    }

    /// The current presenter generation (incremented per successful init).
    pub fn generation(&self) -> u64 {
        self.generation
    }

    /// Re-assert the CAD-view-below-WKWebView order when it drifted.
    ///
    /// Idempotent and cheap: a steady order only enumerates the content view's
    /// subviews (a few pointers). wry adds its webview with `addSubview:` and
    /// any later re-add appends on top, so the CAD view is re-inserted below the
    /// webview whenever the sibling order disagrees.
    pub fn ensure_order(&mut self) {
        // SAFETY: the content view and WKWebView are live for the surface's
        // lifetime (the host releases the surface before window teardown).
        let (content, webview) = unsafe { (self.content.as_ref(), self.webview.as_ref()) };
        if self.order_holds(content, webview) {
            if !self.order_logged {
                self.order_logged = true;
                eprintln!(
                    "[probe] macos z-order: cad child directly below the WKWebView \
                     (anchor=webview, rect={:.0}x{:.0})",
                    self.frame.2, self.frame.3
                );
            }
            return;
        }
        // Remove first so a repeated re-assert cannot accumulate duplicates.
        self.cad.removeFromSuperview();
        content.addSubview_positioned_relativeTo(
            &self.cad,
            NSWindowOrderingMode::Below,
            Some(webview),
        );
        if !self.order_holds(content, webview) {
            // A persistent failure (e.g. the WKWebView left the hierarchy) would
            // otherwise print every tick; report once per failure state.
            if !self.order_failure_logged {
                eprintln!(
                    "[probe] macos z-order re-assert FAILED \
                     (suppressing repeats until recovery)"
                );
                self.order_failure_logged = true;
            }
            return;
        }
        self.order_failure_logged = false;
        self.order_logged = true;
        eprintln!(
            "[probe] macos z-order (re-assert): cad child directly below the WKWebView \
             (rect={:.0}x{:.0})",
            self.frame.2, self.frame.3
        );
    }

    /// Whether the CAD view is the sibling immediately below `webview`.
    fn order_holds(&self, content: &NSView, webview: &NSView) -> bool {
        let subviews = content.subviews();
        let cad = Retained::as_ptr(&self.cad);
        let mut webview_index = None;
        let mut cad_index = None;
        for index in 0..subviews.count() {
            let view = subviews.objectAtIndex(index);
            let ptr = Retained::as_ptr(&view);
            if std::ptr::eq(ptr, webview as *const NSView) {
                webview_index = Some(index);
            } else if std::ptr::eq(ptr, cad) {
                cad_index = Some(index);
            }
        }
        match (cad_index, webview_index) {
            // `subviews` is back-to-front: index 0 is the bottom-most view.
            (Some(cad), Some(webview)) => cad + 1 == webview,
            _ => false,
        }
    }

    /// Apply the accepted DOM layout: size the surface from the CAD content size
    /// authority and frame the child view at the DOM rect in AppKit points.
    ///
    /// The **surface size** is [`physical_content_size`] so the drawable and the
    /// render target are the same pixel count by construction. The **frame** is
    /// logical (points); AppKit's bottom-left origin means the DOM's top-left
    /// `y` becomes `content_height - (y + height)`.
    pub fn apply_layout(&mut self, rect: &CadMetrics, scale: f64) -> Result<(), CadPresentError> {
        let scale = scale.max(0.1);
        let (width, height) = physical_content_size(rect, scale);
        // SAFETY: live content view for this surface's lifetime (see `install`).
        let content = unsafe { self.content.as_ref() };
        let content_height: f64 = content.bounds().size.height;
        let x = f64::from(rect.x).max(0.0);
        let y = (content_height - (f64::from(rect.y) + f64::from(rect.height))).max(0.0);
        let frame = (x, y, f64::from(rect.width), f64::from(rect.height));
        self.frame = frame;
        self.cad.setFrame(NSRect::new(
            NSPoint::new(frame.0, frame.1),
            NSSize::new(frame.2, frame.3),
        ));
        self.cad.setHidden(false);
        self.desired = (width.max(1), height.max(1));
        // The size authority must hold at runtime, not only at init: reconfigure
        // the swapchain in the same step that frames the view, so the geometry
        // snapshot taken right after this call already reports
        // `native_surface == child_desired == dom_physical`.
        self.resize_to(width, height)?;
        Ok(())
    }

    /// Deferred GPU init: create the presenter once a confirmed CAD rect yields a
    /// non-zero physical size.
    ///
    /// `None` means "wait"; `Some(Err)` is a terminal failure.
    pub fn try_init_gpu(&mut self, layout_confirmed: bool) -> Option<Result<(), String>> {
        if !matches!(
            self.state,
            BridgeState::AwaitingMap | BridgeState::Suspended
        ) {
            return None;
        }
        if !layout_confirmed || self.presenter.is_some() {
            return None;
        }
        let (width, height) = self.desired_size();
        if width == 0 || height == 0 {
            return None;
        }
        // `raw-window-metal::Layer::from_ns_view` panics off the main thread.
        // Refuse explicitly instead of letting the presenter panic.
        if MainThreadMarker::new().is_none() {
            let message =
                "the macOS CAD presenter must be created on the host main thread".to_string();
            self.state = BridgeState::Failed(message.clone());
            return Some(Err(message));
        }
        // Durable `wgpu_backend` preference, read once per presenter build (never
        // per frame) through the host's own preference store. An absent or
        // unreadable preference resolves to the renderer's `auto`, which is
        // Metal on macOS.
        let backend_policy =
            ProbeBackendPolicy::parse(crate::host::wgpu_backend_preference().as_deref());
        let display = RawDisplayHandle::AppKit(AppKitDisplayHandle::new());
        let window_handle = RawWindowHandle::AppKit(AppKitWindowHandle::new(
            NonNull::from(&*self.cad).cast::<std::ffi::c_void>(),
        ));
        // Metal advertises `Fifo` (and `Immediate` only when display sync is
        // available); it does not advertise `Mailbox`, so the Windows host's
        // `MailboxElseImmediate` request would select a mode this backend may not
        // support. `Fifo` is the v-synced product mode.
        //
        // SAFETY: `self.cad` is a live `NSView` owned (retained) by this surface,
        // inserted into a live window content view on the main thread. The
        // presenter and this surface both live in the host main thread's
        // thread-local; the view is not removed until the surface is dropped,
        // after the presenter has been dropped.
        let presenter = match unsafe {
            SurfaceProbePresenter::new_from_raw_handles(
                display,
                window_handle,
                width,
                height,
                ProbePresentMode::Fifo,
                self.gpu_time,
                backend_policy,
            )
        } {
            Ok(presenter) => presenter,
            Err(error) => {
                let message = format!("probe presenter init failed: {error}");
                self.state = BridgeState::Failed(message.clone());
                eprintln!("[probe] macos surface presenter FAILED: {error}");
                return Some(Err(message));
            }
        };
        eprintln!(
            "[probe] macos surface presenter ready generation={} backend={} adapter={} device_type={} present_mode={:?} size={}x{}",
            self.generation + 1,
            presenter.adapter().backend,
            presenter.adapter().name,
            presenter.adapter().device_type,
            presenter.present_mode(),
            width,
            height,
        );
        self.presenter = Some(presenter);
        self.state = BridgeState::Ready;
        self.generation += 1;
        if let Some(result) = self.attach_render_session() {
            return Some(result);
        }
        Some(Ok(()))
    }

    /// Bind (or clear) the CAD render session for this surface.
    ///
    /// A live presenter is first detached from the old session and the retained
    /// frame cache is cleared, then the new session is attached to the current
    /// device. With no presenter the session is stored and attached on the next
    /// successful [`Self::try_init_gpu`].
    pub fn set_render_session(
        &mut self,
        session: Option<RenderSessionHandle>,
    ) -> Result<(), String> {
        if let Some(previous) = self.session.take() {
            previous.detach_device();
        }
        if let Some(presenter) = self.presenter.as_mut() {
            presenter.clear_binding_cache();
        }
        let Some(session) = session else {
            return Ok(());
        };
        if let Some(presenter) = self.presenter.as_ref() {
            let (device, queue) = presenter.device_queue();
            session.set_msaa_supported_samples(presenter.supported_msaa_samples());
            if let Err(error) = session.attach_device_with_gpu_time(device, queue, self.gpu_time) {
                session.fail_device(format!("attach_device: {error}"), false);
                return Err(format!("render session attach failed: {error}"));
            }
        }
        self.session = Some(session);
        Ok(())
    }

    /// Reconfigure the presenter surface to `width`x`height` (the size authority).
    ///
    /// This is the **single** place the drawable follows the accepted CAD rect:
    /// `apply_layout` calls it after framing the view, and the frame path calls
    /// it as an idempotent backstop. A successful change logs
    /// `[probe] surface reconfigure {from} -> {to}`; a failure is a classed
    /// [`CadPresentError`] (`surface_reconfigure`), never a silent skip.
    pub fn resize_to(&mut self, width: u32, height: u32) -> Result<(), CadPresentError> {
        let Some(presenter) = self.presenter.as_mut() else {
            return Ok(());
        };
        let current = presenter.surface_size();
        let Some((from, to)) = reconfigure_plan(Some(current), (width, height)) else {
            return Ok(());
        };
        presenter.resize(to.0, to.1).map_err(|error| {
            CadPresentError::new(
                CadPresentClass::SurfaceReconfigure,
                format!(
                    "surface reconfigure {}x{} -> {}x{} failed: {error}",
                    from.0, from.1, to.0, to.1
                ),
            )
        })?;
        eprintln!(
            "[probe] surface reconfigure {}x{} -> {}x{}",
            from.0, from.1, to.0, to.1
        );
        Ok(())
    }

    /// Draw the probe marker (the `--probe` path: no CAD session).
    pub fn frame(
        &mut self,
        marker: f32,
    ) -> Option<Result<(u64, cad_render_wgpu::ProbeStageTimings), String>> {
        let presenter = self.presenter.as_mut()?;
        Some(match presenter.frame(marker) {
            Ok(stats) => Ok((stats.frame_index, stats.timings)),
            Err(error) => Err(format!("probe frame failed: {error}")),
        })
    }
}
