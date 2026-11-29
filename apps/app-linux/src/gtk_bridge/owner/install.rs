#![allow(unused_imports, unused_macros)]
use super::*;

impl GtkOverlayOwner {
    pub fn install(
        window: &tauri::Window,
        label: &str,
        gpu_time: GpuTimeConfig,
    ) -> Result<Self, String> {
        let gtk_window = window
            .gtk_window()
            .map_err(|error| format!("gtk_window: {error}"))?;
        gtk_window.set_app_paintable(true);
        // DOM-on-top production path: the GDK toplevel must be transparent so the
        // CAD child placed below it is visible. This is not probe-gated and there
        // is no alternative arrangement.
        install_parent_alpha_clear(&gtk_window);
        let vbox = window
            .default_vbox()
            .map_err(|error| format!("default_vbox: {error}"))?;

        let overlay = gtk::Overlay::new();
        let drawing_area = gtk::DrawingArea::new();
        // On X11 the swapchain needs a native X child window of its own: promote
        // the widget before realize (else it is client-side and its XID would
        // equal the parent's). On Wayland the native region is the app-owned
        // `wl_subsurface` (never a GTK child), so leave `has_window` false and
        // never call `gdk_window_ensure_native` there.
        // unreachable_since_dom_on_top: X11 runs `surfaceMode=dom-canvas` (ADR
        // 0024) and `host::init` skips this bridge entirely there, so
        // `x11_backend` is always false in the shipped product; retained for an
        // explicit cleanup decision.
        let x11_backend = !is_wayland_display(&gtk_window.display());
        #[allow(deprecated)]
        drawing_area.set_has_window(x11_backend);
        drawing_area.set_app_paintable(true);
        drawing_area.set_hexpand(true);
        drawing_area.set_vexpand(true);
        // Central CAD partition: leave the React ribbon (top) and command bar
        // (bottom) visible around the native surface.
        drawing_area.set_margin_top(101);
        drawing_area.set_margin_bottom(60);
        // Block the default class draw so GTK never paints over the surface.
        drawing_area.connect_draw(|_, _| gtk::glib::Propagation::Stop);

        overlay.add(&drawing_area);
        vbox.pack_start(&overlay, true, true, 0);
        overlay.show_all();

        drawing_area.realize();

        // B3: let OS events reach the React DOM instead of this native child.
        apply_input_passthrough(&overlay, &drawing_area);

        OVERLAYS.with(|map| {
            map.borrow_mut().insert(label.to_string(), overlay.clone());
        });
        REPARENT_DONE.with(|flag| flag.set(false));

        Ok(Self {
            _not_send_sync: PhantomData,
            top_level: gtk_window,
            vbox,
            overlay,
            drawing_area,
            presenter: None,
            size: (0, 0),
            planned_size: None,
            state: BridgeState::AwaitingMap,
            generation: 0,
            native: None,
            wayland: None,
            pending_reason: None,
            session: None,
            last_uploads_started: 0,
            last_cpu_payload_releases: 0,
            last_cad_frame: None,
            last_frame_stages: None,
            gpu_time,
        })
    }

    /// Apply the React CAD rect as drawing-area insets (logical px == CSS px)
    /// and mark the layout confirmed so GPU init may proceed. A rect that only
    /// shifts still updates the insets.
    ///
    /// `physical_size` is the **single size authority** for the CAD child
    /// surface: `cad_ui_core::layout::physical_content_size(&rect, scale)`, the
    /// same formula the render session uses for its render target. It is passed
    /// in rather than re-derived here so there is exactly one rounding
    /// (`round(width × scale)`); deriving it from the GTK allocation is a second
    /// rounding path that differs by one physical pixel at a fractional rect
    /// (5K/scale=2), which the presenter refuses to stretch.
    pub fn apply_layout(
        &mut self,
        margins: cad_ui_core::layout::ViewportInsets,
        physical_size: (u32, u32),
    ) {
        assert!(
            gtk::is_initialized_main_thread(),
            "gtk bridge apply_layout must run on the GTK main thread"
        );
        self.planned_size = Some(physical_size);
        self.drawing_area.set_margin_top(margins.top);
        self.drawing_area.set_margin_bottom(margins.bottom);
        self.drawing_area.set_margin_start(margins.start);
        self.drawing_area.set_margin_end(margins.end);
        // Re-assert the empty input region on every (re)layout.
        apply_input_passthrough(&self.overlay, &self.drawing_area);
        // Drive the layout explicitly. Setting a margin only *queues* a GTK
        // resize, and that queued resize is never drained in this host: the
        // drawing area kept its install-time geometry and no `resize configure`
        // ever arrived. The webview reparent also leaves the drawing area as a
        // GtkOverlay **overlay** child, for which GtkOverlay ignores the
        // position margins, so `set_margin_*` alone can never place it on the
        // DOM CAD rect. `GtkWindow::check_resize` runs GTK's size negotiation
        // synchronously, which is what actually re-lays out the drawing area
        // (and the widget window that carries its margins) onto the DOM rect.
        let origin = self.drive_drawing_area_layout();
        // Wayland: the subsurface position follows the drawing area's logical
        // origin within the toplevel (the native region is app-owned, not a GTK
        // child window). Read it *after* the explicit layout above. Re-synced
        // again per frame in `resize_to`.
        self.sync_wayland_layout();
        eprintln!(
            "[probe] bridge layout: margins top={} bottom={} start={} end={} origin={:?} physical={}x{}",
            margins.top,
            margins.bottom,
            margins.start,
            margins.end,
            origin,
            physical_size.0,
            physical_size.1
        );
    }

    /// Drive GTK's size negotiation so the drawing area lands on the DOM CAD
    /// rect, and return its resulting toplevel-relative origin.
    ///
    /// The queued resize that `set_margin_*` schedules is never drained in this
    /// host, so the margins must be applied by an explicit synchronous
    /// `GtkWindow::check_resize` (after queueing the resize up the ancestor
    /// chain). Returns `None` while the widgets are not realized/allocated.
    pub fn drive_drawing_area_layout(&mut self) -> Option<(i32, i32)> {
        assert!(
            gtk::is_initialized_main_thread(),
            "gtk bridge drive_drawing_area_layout must run on the GTK main thread"
        );
        self.drawing_area.queue_resize();
        self.overlay.queue_resize();
        self.vbox.queue_resize();
        self.top_level.queue_resize();
        self.top_level.check_resize();
        self.drawing_area_origin()
    }

    /// The drawing area's origin translated into the toplevel, in logical px
    /// (`None` until both widgets are realized/allocated). The DOM CAD rect is
    /// relative to the container, so this must equal the container origin plus
    /// the DOM rect origin for pointer input to line up.
    pub fn drawing_area_origin(&self) -> Option<(i32, i32)> {
        self.drawing_area
            .translate_coordinates(&self.top_level, 0, 0)
    }

    /// The integer buffer scale the Wayland child surface uses. GTK3 reports an
    /// integer scale factor and it is never below 1. This is the authority for
    /// the buffer-size alignment, not a separately derived window value.
    pub(crate) fn buffer_scale(&self) -> i32 {
        wayland_buffer_scale(self.drawing_area.scale_factor())
    }

    /// The margin-receiving container's (the overlay's) origin in the toplevel.
    pub fn container_origin(&self) -> Option<(i32, i32)> {
        self.overlay.translate_coordinates(&self.top_level, 0, 0)
    }

    /// The drawing area's current allocation `(x, y, width, height)`, relative
    /// to its parent (the overlay == the DOM/CSS container), in logical px.
    pub fn drawing_area_allocation(&self) -> (i32, i32, i32, i32) {
        let allocation = self.drawing_area.allocation();
        (
            allocation.x(),
            allocation.y(),
            allocation.width(),
            allocation.height(),
        )
    }

    /// Whether the drawing area currently occupies exactly the React DOM CAD
    /// rect (within one logical pixel). See [`drawing_area_matches_dom`].
    pub fn drawing_area_matches_dom(&self, dom: (f32, f32, f32, f32)) -> bool {
        let size = (
            self.drawing_area.allocated_width(),
            self.drawing_area.allocated_height(),
        );
        drawing_area_matches_dom(
            self.container_origin(),
            self.drawing_area_origin(),
            size,
            dom,
        )
    }

    /// Log the native window tree / map state / surface identity (diagnostics).
    pub fn log_tree(&self) {
        eprintln!(
            "[probe] bridge tree: top_level_has_window={} drawing_area_has_window={}",
            self.top_level.has_window(),
            self.drawing_area.has_window(),
        );
        if self.display_is_wayland() {
            let wl_display = self
                .wayland
                .as_ref()
                .map(|wayland| wayland.display_ptr() as usize)
                .unwrap_or(0);
            let child = self
                .wayland
                .as_ref()
                .and_then(|wayland| wayland.child_surface())
                .map(|surface| surface.as_ptr() as usize)
                .unwrap_or(0);
            let parent = self
                .top_level
                .window()
                .and_then(|window| crate::wayland_surface::toplevel_surface_ptr(&window))
                .map(|surface| surface.as_ptr() as usize)
                .unwrap_or(0);
            eprintln!(
                "[probe] bridge window (wayland): wl_display={wl_display:#x} parent_wl_surface={parent:#x} child_wl_surface={child:#x} alloc={}x{} scale={}",
                self.drawing_area.allocated_width(),
                self.drawing_area.allocated_height(),
                self.drawing_area.scale_factor(),
            );
            return;
        }
        if let Some(win) = self.drawing_area.window() {
            let xid = win
                .clone()
                .downcast::<gdkx11::X11Window>()
                .ok()
                .map(|x| format!("0x{:x}", x.xid()))
                .unwrap_or_else(|| "non-x11".into());
            let top_xid = self
                .top_level
                .window()
                .and_then(|w| w.downcast::<gdkx11::X11Window>().ok())
                .map(|x| format!("0x{:x}", x.xid()))
                .unwrap_or_else(|| "none".into());
            eprintln!(
                "[probe] bridge window: xid={xid} top_xid={top_xid} mapped={} size={}x{} scale={} alloc={}x{}",
                win.is_visible(),
                win.width(),
                win.height(),
                win.scale_factor(),
                self.drawing_area.allocated_width(),
                self.drawing_area.allocated_height(),
            );
        } else {
            eprintln!("[probe] bridge window: drawing area has no GdkWindow yet");
        }
    }

    /// Attempt GPU init once the surface can legally exist. Returns `Some(Ok/Err)`
    /// on the transition; `None` while still waiting.
    ///
    /// `layout_confirmed` is the single source of truth for "a valid React CAD
    /// rect has been accepted" (the host passes `LayoutTracker::confirmed`); the
    /// bridge keeps no second copy of that flag.
    ///
    /// Prerequisites that are merely **not ready yet** (widget not
    /// realized/mapped, no own GdkWindow, empty or not-steady geometry, not yet a
    /// descendant of the top level) return `None` and keep the state
    /// `AwaitingMap`/`Suspended` — they are never turned into a terminal `Failed`.
    /// Only genuinely terminal native problems (not an X11 window, wrong
    /// screen/backend, invalid handles, XID equal to the top level) fail.
    pub fn try_init_gpu(&mut self, layout_confirmed: bool) -> Option<Result<(), String>> {
        // B1: only init from AwaitingMap/Suspended. Closing/Failed never re-init.
        if !init_allowed(&self.state) {
            return None;
        }
        // Do not init before a valid React CAD rect has been confirmed.
        if !layout_confirmed {
            return None;
        }
        if self.presenter.is_some() {
            return None;
        }
        let reparented = REPARENT_DONE.with(|flag| flag.get());
        if !reparented {
            return None;
        }
        let alloc_w = self.drawing_area.allocated_width();
        let alloc_h = self.drawing_area.allocated_height();
        let scale = self.buffer_scale();
        if alloc_w <= 0 || alloc_h <= 0 {
            return None;
        }
        // The CAD child surface is sized from the accepted DOM rect (the single
        // size authority stored by `apply_layout`), **never** from
        // `allocation × scale`. GTK allocates integral logical pixels while the
        // accepted rect may be fractional (a 5K/scale=2 host), so the
        // allocation-derived size is a second rounding path that can differ from
        // `round(width × scale)` by one physical pixel — the presenter then
        // refuses every frame (`TextureInvalid`) and the CAD region stays
        // transparent. A confirmed layout without a stored size is a state bug:
        // wait explicitly instead of guessing.
        let Some((phys_w, phys_h)) = self.planned_size else {
            return self.defer("accepted layout has no physical size yet");
        };

        // Backend dispatch: the Wayland path owns an app-owned child
        // `wl_surface`/`wl_subsurface` and never promotes the drawing area to a
        // native GDK window (`gdk_window_ensure_native` is X11-only).
        if self.display_is_wayland() {
            return self.try_init_gpu_wayland(phys_w, phys_h, scale);
        }

        // unreachable_since_dom_on_top: the X11 native-child path below cannot run
        // in the shipped host because X11 resolves to `surfaceMode=dom-canvas`
        // (ADR 0024) and installs no bridge, so no presenter exists to reach it.
        // Retained for an explicit cleanup decision; unit tests keep it from
        // rotting.
        let handles = match classify_native(&self.drawing_area, &self.top_level) {
            NativeStatus::Ready(handles) => handles,
            NativeStatus::Pending(reason) => {
                // Transient: wait for the next tick instead of failing forever.
                return self.defer(reason);
            }
            NativeStatus::Fatal(error) => {
                self.state = BridgeState::Failed(error.clone());
                eprintln!("[probe] bridge native verification FAILED (terminal): {error}");
                return Some(Err(error));
            }
        };
        self.pending_reason = None;
        let (xid, display, screen, native_geom) =
            (handles.xid, handles.display, handles.screen, handles.geom);
        let top_xid = self
            .top_level
            .window()
            .and_then(|w| w.downcast::<gdkx11::X11Window>().ok())
            .map(|x| x.xid());
        if top_xid == Some(xid) {
            let error =
                format!("drawing-area XID 0x{xid:x} equals the top-level XID (client-side window)");
            self.state = BridgeState::Failed(error.clone());
            eprintln!("[probe] bridge FAILED: {error}");
            return Some(Err(error));
        }

        eprintln!(
            "[probe] bridge surface: xid=0x{xid:x} top_xid={} alloc={alloc_w}x{alloc_h} scale={scale} native_geom={}x{} phys={phys_w}x{phys_h}",
            top_xid.map(|x| format!("0x{x:x}")).unwrap_or_else(|| "none".into()),
            native_geom.0,
            native_geom.1,
        );
        // Durable `wgpu_backend` preference, read once per presenter build
        // (never per frame). Absent/unreadable resolves to the renderer's
        // `auto`; an explicit `dx12` fails explicitly on this host instead of
        // silently falling back to Vulkan.
        let backend_policy =
            ProbeBackendPolicy::parse(crate::host::wgpu_backend_preference().as_deref());
        // SAFETY: the drawing area owns a live native X child window (classified
        // above: distinct XID, realized, mapped, non-zero steady geometry, a real
        // descendant of the top level). The handles stay valid while this owner
        // lives, and the owner drops the presenter before the widgets (Drop impl
        // + unrealize hooks).
        let presenter = match unsafe {
            SurfaceProbePresenter::new_from_raw_handles(
                RawDisplayHandle::Xlib(XlibDisplayHandle::new(Some(display), screen)),
                RawWindowHandle::Xlib(XlibWindowHandle::new(xid)),
                phys_w,
                phys_h,
                ProbePresentMode::MailboxElseImmediate,
                self.gpu_time,
                backend_policy,
            )
        } {
            Ok(presenter) => presenter,
            Err(error) => {
                let message = format!("probe presenter init failed: {error}");
                self.state = BridgeState::Failed(message.clone());
                eprintln!("[probe] bridge presenter FAILED: {error}");
                return Some(Err(message));
            }
        };
        eprintln!(
            "[probe] bridge presenter ready generation={} backend={} adapter={} device_type={} present_mode={:?} configure_us={}",
            self.generation + 1,
            presenter.adapter().backend,
            presenter.adapter().name,
            presenter.adapter().device_type,
            presenter.present_mode(),
            presenter.last_configure_us(),
        );
        self.size = (phys_w, phys_h);
        self.presenter = Some(presenter);
        self.native = Some(handles);
        self.state = BridgeState::Ready;
        self.generation += 1;
        // Attach the render session to the new device generation: the device is
        // bound before any texture generation happens.
        if let Some(result) = self.attach_render_session() {
            return Some(result);
        }
        Some(Ok(()))
    }
}
