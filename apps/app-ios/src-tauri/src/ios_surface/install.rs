#![allow(unused_imports, unused_macros)]
use super::*;

impl IosCadSurface {
    /// Create the CAD child view below the WKWebView and remember both anchors.
    ///
    /// `webview_ptr` and `view_controller_ptr` come from Tauri's
    /// `PlatformWebview` (iOS): the WKWebView and its `UIViewController`. The
    /// presenter is **not** created here: it waits for the accepted CAD rect
    /// (see [`Self::try_init_gpu`]). The child starts hidden at 1×1 and is shown
    /// on the first accepted layout.
    pub fn install(
        webview_ptr: *mut std::ffi::c_void,
        view_controller_ptr: *mut std::ffi::c_void,
        gpu_time: GpuTimeConfig,
    ) -> Result<Self, String> {
        let mtm = MainThreadMarker::new().ok_or_else(|| {
            "the iOS CAD child view must be installed on the host main thread".to_string()
        })?;
        if webview_ptr.is_null() {
            return Err("WKWebView pointer is null".to_string());
        }
        if view_controller_ptr.is_null() {
            return Err("UIViewController pointer is null".to_string());
        }
        // SAFETY: both pointers are live Tauri/wry objects on the main thread for
        // the duration of `with_webview`; retaining them keeps the anchors valid.
        let webview: Retained<UIView> =
            unsafe { Retained::retain(webview_ptr.cast::<UIView>()) }
                .ok_or_else(|| "WKWebView pointer could not be retained".to_string())?;
        let controller: Retained<UIViewController> =
            unsafe { Retained::retain(view_controller_ptr.cast::<UIViewController>()) }
                .ok_or_else(|| "UIViewController pointer could not be retained".to_string())?;
        let container = controller
            .view()
            .ok_or_else(|| "UIViewController has no root view".to_string())?;

        let cad = UIView::new(mtm);
        cad.setFrame(CGRect::new(CGPoint::new(0.0, 0.0), CGSize::new(1.0, 1.0)));
        // Hidden until the first accepted DOM rect: a 1×1 visible Metal surface
        // would otherwise flash at the origin.
        cad.setHidden(true);
        cad.setAutoresizingMask(UIViewAutoresizing::None);
        cad.setBackgroundColor(Some(&UIColor::blackColor()));
        cad.setOpaque(true);
        container.insertSubview_belowSubview(&cad, &webview);

        Ok(Self {
            _not_send_sync: PhantomData,
            container,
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

    /// The logical size of the container view in UIKit points.
    pub fn container_bounds(&self) -> (f32, f32) {
        let bounds = self.container.bounds();
        (bounds.size.width as f32, bounds.size.height as f32)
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
    /// Idempotent and cheap: a steady order only enumerates the container's
    /// subviews (a few pointers). Any later re-add appends the webview on top,
    /// so the CAD view is re-inserted below the webview whenever the sibling
    /// order disagrees.
    pub fn ensure_order(&mut self) {
        if self.order_holds(&self.container, &self.webview) {
            if !self.order_logged {
                self.order_logged = true;
                eprintln!(
                    "[probe] ios z-order: cad child directly below the WKWebView \
                     (anchor=webview, rect={:.0}x{:.0})",
                    self.frame.2, self.frame.3
                );
            }
            return;
        }
        // Remove first so a repeated re-assert cannot accumulate duplicates.
        self.cad.removeFromSuperview();
        self.container
            .insertSubview_belowSubview(&self.cad, &self.webview);
        if !self.order_holds(&self.container, &self.webview) {
            if !self.order_failure_logged {
                eprintln!(
                    "[probe] ios z-order re-assert FAILED \
                     (suppressing repeats until recovery)"
                );
                self.order_failure_logged = true;
            }
            return;
        }
        self.order_failure_logged = false;
        self.order_logged = true;
        eprintln!(
            "[probe] ios z-order (re-assert): cad child directly below the WKWebView \
             (rect={:.0}x{:.0})",
            self.frame.2, self.frame.3
        );
    }

    /// Whether the CAD view is the sibling immediately below `webview`.
    fn order_holds(&self, container: &UIView, webview: &UIView) -> bool {
        let subviews: Retained<NSArray<UIView>> = container.subviews();
        let cad = Retained::as_ptr(&self.cad);
        let mut webview_index = None;
        let mut cad_index = None;
        for index in 0..subviews.count() {
            let view = subviews.objectAtIndex(index);
            let ptr = Retained::as_ptr(&view);
            if std::ptr::eq(ptr, webview as *const UIView) {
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
    /// authority and frame the child view at the DOM rect in UIKit points
    /// (top-left origin, y down — the same orientation as DOM CSS pixels).
    pub fn apply_layout(&mut self, rect: &CadMetrics, scale: f64) -> Result<(), CadPresentError> {
        let scale = scale.max(0.1);
        let (width, height) = physical_content_size(rect, scale);
        let frame = (
            f64::from(rect.x).max(0.0),
            f64::from(rect.y).max(0.0),
            f64::from(rect.width),
            f64::from(rect.height),
        );
        self.frame = frame;
        self.cad.setFrame(CGRect::new(
            CGPoint::new(frame.0, frame.1),
            CGSize::new(frame.2, frame.3),
        ));
        self.cad.setHidden(false);
        self.desired = (width.max(1), height.max(1));
        // Reconfigure the swapchain in the same step that frames the view, so
        // the geometry snapshot taken right after this call already reports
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
        // `raw-window-metal::Layer::from_ui_view` panics off the main thread.
        // Refuse explicitly instead of letting the presenter panic.
        if MainThreadMarker::new().is_none() {
            let message =
                "the iOS CAD presenter must be created on the host main thread".to_string();
            self.state = BridgeState::Failed(message.clone());
            return Some(Err(message));
        }
        let backend_policy =
            ProbeBackendPolicy::parse(crate::host::wgpu_backend_preference().as_deref());
        let display = RawDisplayHandle::UiKit(UiKitDisplayHandle::new());
        let window_handle = RawWindowHandle::UiKit(UiKitWindowHandle::new(
            NonNull::from(&*self.cad).cast::<std::ffi::c_void>(),
        ));
        // SAFETY: `self.cad` is a live `UIView` owned (retained) by this surface,
        // inserted below the WKWebView on the main thread. The presenter and
        // this surface both live in the host main thread's thread-local; the
        // view is not removed until the surface is dropped, after the presenter
        // has been dropped.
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
                eprintln!("[probe] ios surface presenter FAILED: {error}");
                return Some(Err(message));
            }
        };
        eprintln!(
            "[probe] ios surface presenter ready generation={} backend={} adapter={} device_type={} present_mode={:?} size={}x{}",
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
