#![allow(unused_imports, unused_macros)]
use super::*;

impl Win32CadSurface {
    /// Create the CAD child window under `window` and remember the top-level HWND.
    ///
    /// The presenter is **not** created here: it waits for the accepted CAD rect
    /// (see [`Self::try_init_gpu`]). The child starts at 1×1 and is placed on the
    /// first accepted layout.
    pub fn install(window: &tauri::Window, gpu_time: GpuTimeConfig) -> Result<Self, String> {
        let top = window
            .hwnd()
            .map_err(|error| format!("window hwnd unavailable: {error}"))?;
        ensure_class()?;
        let no_redirect = child_no_redirect_requested();
        let no_clipsiblings = child_no_clipsiblings_requested();
        if no_clipsiblings {
            eprintln!(
                "[probe] cad-child style: WS_CLIPSIBLINGS dropped (diagnostic; not acceptance \
                 evidence)"
            );
        }
        let cad = unsafe {
            CreateWindowExW(
                child_ex_style(no_redirect),
                w!("YACR_CAD_CHILD"),
                PCWSTR::null(),
                child_style(no_clipsiblings),
                0,
                0,
                1,
                1,
                Some(top),
                None,
                GetModuleHandleW(PCWSTR::null()).map(Into::into).ok(),
                None,
            )
            .map_err(|error| format!("CreateWindowExW({CAD_CLASS}) failed: {error}"))?
        };
        if no_redirect {
            log_child_ex_style(cad);
        }
        let container = find_webview_container(top);
        // The CAD child is composited through DirectComposition, never through a
        // HWND-targeted swapchain: under a transparent top-level window a flip
        // chain binds to the top-level DWM visual, which a `WS_CHILD` does not
        // have (the pixels are produced and presented but never composed).
        let (dcomp, state) = match CompositionSurface::new(top) {
            Ok(dcomp) => {
                eprintln!(
                    "[probe] win32 cad-composition: device+target+visual ready \
                     (composed swapchain path; surface=composition target={})",
                    dcomp.target_kind().as_token()
                );
                (Some(dcomp), BridgeState::AwaitingMap)
            }
            Err(error) => {
                eprintln!("[probe] win32 cad-composition FAILED: {error}");
                (
                    None,
                    BridgeState::Failed(format!("CAD composition unavailable: {error}")),
                )
            }
        };
        let mut surface = Self {
            _not_send_sync: PhantomData,
            top,
            cad,
            container,
            presenter: None,
            rect: (0, 0, 1, 1),
            state,
            generation: 0,
            session: None,
            gpu_time,
            order_logged: false,
            order_failure_logged: false,
            dcomp,
            committed_generation: 0,
            pending_placement: None,
        };
        surface.log_z_order("install");
        if solid_frame_requested() {
            eprintln!("[probe] solid-frame active (diagnostic; not acceptance evidence)");
        }
        if gdi_marker_requested() {
            eprintln!(
                "[probe] gdi-marker active: 40x40 red square at the CAD child's top-left \
                 (diagnostic; not acceptance evidence)"
            );
            // The child is display-only and may never receive a first paint on its
            // own; force one so the calibrator is present in the next capture.
            unsafe {
                let _ = InvalidateRect(Some(cad), None, true);
            }
        }
        Ok(surface)
    }

    /// The physical CAD rectangle last applied (also the desired surface size).
    pub fn desired_size(&self) -> (u32, u32) {
        (self.rect.2.max(0) as u32, self.rect.3.max(0) as u32)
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

    /// Discover the wry container if it was not there yet and re-assert the
    /// CAD-below-WebView order when it drifted.
    ///
    /// Idempotent and cheap: a steady order performs one `GetWindow` comparison.
    pub fn ensure_order(&mut self) {
        if self.container.is_none() {
            self.container = find_webview_container(self.top);
        }
        let Some(container) = self.container else {
            return;
        };
        let below = unsafe { GetWindow(container, GW_HWNDNEXT).ok() };
        if below == Some(self.cad) {
            return;
        }
        // Re-assert: place the CAD window directly below the webview container
        // without touching its current geometry or activation.
        let result = unsafe {
            SetWindowPos(
                self.cad,
                Some(container),
                0,
                0,
                0,
                0,
                SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_NOOWNERZORDER,
            )
        };
        match result {
            Ok(()) => {
                self.order_failure_logged = false;
                self.log_z_order("re-assert");
            }
            Err(error) => {
                // Persistent failure (e.g. the container vanished) would
                // otherwise print on every tick; report once per failure state
                // and reset on recovery.
                if !self.order_failure_logged {
                    eprintln!(
                        "[probe] win32 z-order re-assert FAILED \
                         (suppressing repeats until recovery): {error}"
                    );
                    self.order_failure_logged = true;
                }
            }
        }
    }

    /// Apply the accepted DOM layout: size the child from the CAD content size
    /// authority and place it at the scaled DOM offset.
    ///
    /// The **size** is [`physical_content_size`] — the render session's own
    /// `round(side · scale)` formula — so the child window and the render target
    /// are the same pixel count by construction. It is deliberately **not**
    /// derived by subtracting independently rounded insets
    /// (`round(container·s) − round(start·s) − round(end·s)`): that second
    /// rounding path can disagree by a pixel at fractional DPI, and the
    /// presenter's size guard then refuses *every* frame (transparent CAD region
    /// plus a sticky `cad present failed`). Only the offset keeps its own
    /// rounding.
    ///
    /// Placement **waits** while the wry container is unknown: `hWndInsertAfter =
    /// NULL` is `HWND_TOP`, which would put the CAD child above the DOM — the
    /// exact inversion this composition forbids. The desired rect is still
    /// recorded, so [`Self::try_init_gpu`] can wait for the same container.
    pub fn apply_layout(&mut self, rect: &CadMetrics, scale: f64) -> Result<(), CadPresentError> {
        let scale = scale.max(0.1);
        let (width, height) = physical_content_size(rect, scale);
        // Independent rounding of the offset is fine: a half-pixel placement is
        // invisible and never reaches the presenter's size guard.
        let x = (f64::from(rect.x) * scale).round().max(0.0) as i32;
        let y = (f64::from(rect.y) * scale).round().max(0.0) as i32;
        self.rect = (
            x,
            y,
            i32::try_from(width).unwrap_or(i32::MAX).max(1),
            i32::try_from(height).unwrap_or(i32::MAX).max(1),
        );
        self.container = self.container.or_else(|| find_webview_container(self.top));
        let Some(container) = self.container else {
            // Wait for the wry container: passing `NULL` here would mean
            // `HWND_TOP` and invert the CAD-below-DOM contract. The child is
            // still empty/1x1 and the presenter refuses to initialize without a
            // container, so skipping the placement has no visual consequence.
            return Ok(());
        };
        let (x, y, w, h) = self.rect;
        // `hWndInsertAfter = container` puts the CAD window immediately **below**
        // the WebView container in the sibling z-order.
        unsafe {
            SetWindowPos(
                self.cad,
                Some(container),
                x,
                y,
                w,
                h,
                SWP_NOACTIVATE | SWP_NOOWNERZORDER,
            )
        }
        .map_err(|error| {
            CadPresentError::new(
                CadPresentClass::SurfaceReconfigure,
                format!("SetWindowPos(cad child) failed: {error}"),
            )
        })?;
        self.log_z_order("layout");
        // The size authority must hold **at runtime**, not only at init: the
        // swapchain is reconfigured here, in the same step that places the child,
        // so the geometry snapshot taken right after this call already reports
        // `native_surface == child_desired == dom_physical`. (The frame path also
        // calls `resize_to` as an idempotent backstop.)
        self.apply_composition_placement(rect, scale)?;
        self.resize_to(width, height)?;
        // One commit for both changes (placement and/or reconfigure). A layout
        // that only *moves* the CAD rect changes no size, so the presenter's
        // configure generation does not move — hence the explicit pending
        // placement, or the visual would stay at the old offset forever.
        self.sync_composition()
    }

    /// Position/clip the composition visual to the accepted CAD rect (pixels).
    ///
    /// DirectComposition geometry is in device pixels (no DIP conversion, no
    /// device DPI), so the placement carries the window scale itself; see
    /// [`composition_placement`]. Records the placement as pending so
    /// `sync_composition` commits it, even when the swapchain size (and its
    /// configure generation) is unchanged.
    fn apply_composition_placement(
        &mut self,
        rect: &CadMetrics,
        scale: f64,
    ) -> Result<(), CadPresentError> {
        let Some(dcomp) = self.dcomp.as_ref() else {
            return Err(CadPresentError::new(
                CadPresentClass::SurfaceComposition,
                "DirectComposition is unavailable for the CAD content",
            ));
        };
        let placement = composition_placement(rect, scale);
        dcomp
            .set_placement(placement.offset, placement.clip)
            .map_err(|error| {
                CadPresentError::new(
                    CadPresentClass::SurfaceComposition,
                    format!("composition placement failed: {error}"),
                )
            })?;
        self.pending_placement = Some((placement.offset, placement.clip));
        eprintln!(
            "[probe] composition placement offset=({:.1},{:.1}) clip={:.1}x{:.1} px \
             swapchain={}x{}",
            placement.offset.0,
            placement.offset.1,
            placement.clip.0,
            placement.clip.1,
            placement.physical_size.0,
            placement.physical_size.1,
        );
        Ok(())
    }

    /// Deferred GPU init: create the presenter once a confirmed CAD rect yields a
    /// non-zero physical size and the WebView container exists.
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
        if self.container.is_none() {
            self.container = find_webview_container(self.top);
            self.container?;
        }
        // Without the composition tree there is no way to composite the CAD
        // child at all; fail explicitly instead of presenting into a swapchain
        // that can never appear (no silent fallback to the dead HWND path).
        let Some(visual) = self.dcomp.as_ref().map(CompositionSurface::visual_ptr) else {
            let message = format!(
                "CAD composition is unavailable, so the presentation surface cannot be created \
                 (the HWND flip-swapchain path cannot composite under a transparent top-level \
                 window): {}",
                self.failure().unwrap_or("composition was never created")
            );
            self.state = BridgeState::Failed(message.clone());
            return Some(Err(message));
        };
        // Durable `wgpu_backend` preference, read once per presenter build
        // (never per frame) through the host's own preference store. An absent
        // or unreadable preference resolves to the renderer's `auto`.
        let backend_policy =
            ProbeBackendPolicy::parse(crate::host::wgpu_backend_preference().as_deref());
        // SAFETY: the caller contract of `new_from_composition_visual` is
        // satisfied: `visual` is a live `IDCompositionVisual` owned by `self.dcomp`
        // whose target is this CAD child HWND (created above on this thread); the
        // device/target/visual stay alive until this presenter is dropped (release
        // order in `release_gpu`/`Drop`: presenter → composition → child HWND),
        // and construction/frame/resize/drop all happen on the host main thread.
        let presenter = match unsafe {
            SurfaceProbePresenter::new_from_composition_visual(
                visual,
                width,
                height,
                ProbePresentMode::MailboxElseImmediate,
                self.gpu_time,
                backend_policy,
            )
        } {
            Ok(presenter) => presenter,
            Err(error) => {
                let message = format!("probe presenter init failed: {error}");
                self.state = BridgeState::Failed(message.clone());
                eprintln!("[probe] win32 surface presenter FAILED: {error}");
                return Some(Err(message));
            }
        };
        eprintln!(
            "[probe] win32 surface presenter ready generation={} backend={} adapter={} device_type={} present_mode={:?} size={}x{} surface={} target={}",
            self.generation + 1,
            presenter.adapter().backend,
            presenter.adapter().name,
            presenter.adapter().device_type,
            presenter.present_mode(),
            width,
            height,
            presenter.surface_kind().as_token(),
            self.dcomp
                .as_ref()
                .map(|dcomp| dcomp.target_kind().as_token())
                .unwrap_or("none"),
        );
        self.presenter = Some(presenter);
        self.state = BridgeState::Ready;
        self.generation += 1;
        // hal already issued `SetContent` for the construction configure; the
        // composition tree only picks it up on `Commit`.
        if let Err(error) = self.sync_composition() {
            // Without a committed tree the content can never appear; release and
            // fail the surface explicitly instead of presenting into a black
            // region (no silent fallback to the dead HWND swapchain path).
            self.release_gpu();
            self.state = BridgeState::Failed(error.text.clone());
            return Some(Err(error.text));
        }
        if let Some(result) = self.attach_render_session() {
            return Some(result);
        }
        Some(Ok(()))
    }
}
