#![allow(unused_imports, unused_macros)]
use super::*;

impl Win32CadSurface {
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
    /// This is the **single** place the swapchain follows the accepted CAD rect:
    /// `apply_layout` calls it after moving the child window, and the frame path
    /// calls it as an idempotent backstop. A successful change logs
    /// `[probe] surface reconfigure {from} -> {to}`; a failure is a classed
    /// [`CadPresentError`] (`surface_reconfigure`), never a silent skip — a
    /// surface frozen at the old size makes the presenter's size guard refuse
    /// every frame, which is exactly the "transparent/black CAD region with no
    /// present error" symptom.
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
        // The reconfigure created a new composition swapchain and hal re-issued
        // `SetContent`; the caller commits (`apply_layout` for layout changes,
        // `frame_cad` for the per-frame backstop path).
        Ok(())
    }

    /// Commit the composition tree when the presenter (re)configured.
    ///
    /// `Surface::configure` is where hal re-issues
    /// `IDCompositionVisual::SetContent`; the change only becomes visible after
    /// `IDCompositionDevice::Commit`. The presenter exposes its configure
    /// generation, so this is a no-op on ordinary ticks and exactly one COM call
    /// after init / resize / an internal `Outdated` re-configure. A failure is a
    /// classed `surface_composition` error (the content would never appear).
    pub(super) fn sync_composition(&mut self) -> Result<(), CadPresentError> {
        let Some(dcomp) = self.dcomp.as_ref() else {
            return Err(CadPresentError::new(
                CadPresentClass::SurfaceComposition,
                "DirectComposition is unavailable for the CAD child",
            ));
        };
        let Some(presenter) = self.presenter.as_ref() else {
            return Ok(());
        };
        let generation = presenter.configure_generation();
        let placement_pending = self.pending_placement.is_some();
        if generation == self.committed_generation && !placement_pending {
            return Ok(());
        }
        dcomp.commit().map_err(|error| {
            CadPresentError::new(
                CadPresentClass::SurfaceComposition,
                format!(
                    "composition commit failed (configure generation {generation}, \
                     pending placement: {placement_pending}): {error}"
                ),
            )
        })?;
        self.committed_generation = generation;
        self.pending_placement = None;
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

    /// Draw one CAD frame through the bound render session and present it.
    ///
    /// `Ok(None)` means the engine has no new frame **and** no reusable retained
    /// frame: the caller waits — no blank or fake grid is drawn. Frame-state
    /// failures are explicit and **classified** ([`CadPresentError`]) so the host
    /// can emit a stable `[probe] cad-present-error class=…` marker instead of
    /// guessing from free text; a device loss marks the session device as failed
    /// and does not loop.
    ///
    /// With the presence-based `YACR_PROBE_SOLID_FRAME` diagnostic knob this
    /// skips the texture blit **and** the size guard and presents a solid
    /// alternating frame instead (see
    /// [`cad_render_wgpu::SurfaceProbePresenter::present_solid`]).
    pub fn frame_cad(
        &mut self,
        logical: [f64; 2],
        scale: f64,
    ) -> Result<Option<ProbeFrameStats>, CadPresentError> {
        let result = self.frame_cad_inner(logical, scale);
        // A present path may have reconfigured internally (hal retries
        // `Surface::configure` on `Outdated`); commit before reporting the tick.
        match self.sync_composition() {
            Ok(()) => result,
            // Never mask a more specific frame failure with the commit error:
            // the frame error is reported now and the commit error on the next
            // tick that gets far enough to try again.
            Err(_) if result.is_err() => result,
            Err(error) => Err(error),
        }
    }

    fn frame_cad_inner(
        &mut self,
        logical: [f64; 2],
        scale: f64,
    ) -> Result<Option<ProbeFrameStats>, CadPresentError> {
        if self.presenter.is_none() {
            return Err(CadPresentError::new(
                CadPresentClass::ApplyUpdates,
                "no GPU presenter (surface not ready)",
            ));
        }
        // Diagnostic discrimination knob: no texture, no size guard.
        if solid_frame_requested() {
            let presenter = self.presenter.as_mut().expect("presenter checked above");
            return match presenter.present_solid() {
                Ok(stats) => Ok(Some(stats)),
                Err(error) => Err(CadPresentError::from_probe(
                    &error,
                    format!("solid frame failed: {error}"),
                )),
            };
        }
        let Some(session) = self.session.clone() else {
            return Err(CadPresentError::new(
                CadPresentClass::ApplyUpdates,
                "no render session attached",
            ));
        };
        if let Err(error) = session.apply_ready_updates() {
            // A **GPU-memory refusal** is the one exception to failing the
            // device: the renderer's resident scene is intact and still renders
            // (`cad_render_wgpu::RenderError::GpuMemory`), so the device is kept
            // and the refusal carries its own `gpu_memory` class instead of the
            // generic staging class.
            let refused_for_memory = session.gpu_budget_refusal().is_some();
            if !refused_for_memory {
                session.fail_device(format!("apply_ready_updates: {error:?}"), false);
            }
            self.clear_presenter_cache();
            let class = if refused_for_memory {
                CadPresentClass::GpuMemory
            } else {
                CadPresentClass::ApplyUpdates
            };
            return Err(CadPresentError::new(
                class,
                format!("apply_ready_updates failed: {error:?}"),
            ));
        }
        let presented = match session.render(logical, scale) {
            Ok(presented) => presented,
            Err(error) => {
                let device_loss = error.is_device_loss();
                if device_loss {
                    session.fail_device(format!("render device lost: {error}"), true);
                }
                self.clear_presenter_cache();
                return Err(CadPresentError::new(
                    CadPresentClass::from_render(&error),
                    format!("render failed ({}) : {error}", render_error_class(&error)),
                ));
            }
        };
        let Some(frame) = presented else {
            // The engine returns its cached texture whenever the runtime is
            // `Ready`, so `None` means "not ready": wait. Never replay an old
            // frame and never draw a blank/fake grid.
            return Ok(None);
        };
        let key = cad_render_wgpu::NativeTextureKey {
            device_epoch: frame.binding.device_epoch,
            texture_revision: frame.binding.texture_revision,
            size: frame.binding.size,
        };
        let result = self
            .presenter
            .as_mut()
            .expect("presenter checked above")
            .present_texture(&frame.texture, key);
        match result {
            Ok(stats) => Ok(Some(stats)),
            // A bounded size disagreement: the presenter refuses to stretch a
            // mismatched texture and treats the first few consecutive ticks as a
            // transient (a mid-resize frame, or a DOM-derived size rounded one
            // pixel off). This tick simply waits.
            Err(ProbeError::TextureNotReady(_)) => Ok(None),
            Err(error) => {
                self.clear_presenter_cache();
                Err(CadPresentError::from_probe(
                    &error,
                    format!("present_texture failed: {error}"),
                ))
            }
        }
    }

    /// Stop and drop the GPU presenter **before** the child window is destroyed.
    ///
    /// Ordering: detach the session → drop the presenter → destroy the child HWND.
    /// Safe to call repeatedly (there is no permanent latch; a later re-init is
    /// allowed and a repeated release is a no-op).
    pub fn release_gpu(&mut self) {
        if let Some(session) = self.session.as_ref() {
            session.detach_device();
            eprintln!("[probe] win32 surface: render session detached (before GPU drop)");
        }
        self.clear_presenter_cache();
        if let Some(mut presenter) = self.presenter.take() {
            presenter.stop();
            drop(presenter);
            eprintln!(
                "[probe] win32 surface: GPU released (generation {})",
                self.generation
            );
        }
        if !self.cad.0.is_null() {
            // Destroying the child here keeps the "presenter before HWND"
            // invariant even when the top-level window is about to go away.
            unsafe {
                let _ = DestroyWindow(self.cad);
            }
            self.cad = HWND::default();
        }
        // The composition target references the child HWND that was just
        // destroyed. Dropping the tree here means a later re-init fails with an
        // explicit `surface_composition` error instead of composing into a dead
        // window (there is no silent fallback to a HWND swapchain).
        self.dcomp = None;
        self.committed_generation = 0;
        self.pending_placement = None;
        if !matches!(self.state, BridgeState::Closing | BridgeState::Failed(_)) {
            self.state = BridgeState::Suspended;
        }
    }

    /// Enter the terminal closing state; never inits again.
    pub fn close(&mut self) {
        self.state = BridgeState::Closing;
        self.release_gpu();
    }

    /// Attach the stored session to a just-created presenter.
    ///
    /// `None` means "no session / attached"; `Some(Err)` is a terminal failure
    /// (the session device is failed first so no clean frame can follow).
    pub(super) fn attach_render_session(&mut self) -> Option<Result<(), String>> {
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
            // device that could not be bound to the session, so it must not
            // survive.
            self.release_gpu();
            self.state = BridgeState::Failed(message.clone());
            eprintln!("[probe] win32 surface session attach FAILED (released): {error}");
            return Some(Err(message));
        }
        eprintln!(
            "[probe] win32 surface: render session attached (generation {})",
            self.generation
        );
        None
    }

    fn clear_presenter_cache(&mut self) {
        if let Some(presenter) = self.presenter.as_mut() {
            presenter.clear_binding_cache();
        }
    }

    /// Print the sibling order once per change (evidence only).
    pub(super) fn log_z_order(&mut self, origin: &str) {
        let Some(container) = self.container else {
            if !self.order_logged {
                self.order_logged = true;
                eprintln!(
                    "[probe] win32 z-order ({origin}): container=absent cad={:?} cad_below_container=unknown",
                    self.cad
                );
            }
            return;
        };
        let below = unsafe { GetWindow(container, GW_HWNDNEXT).ok() };
        let cad_below = below == Some(self.cad);
        let body = format!(
            "[probe] win32 z-order ({origin}): top={:?} container={:?} cad={:?} below_container={cad_below} cad_rect={:?}x{:?}",
            self.top, container, self.cad, self.rect.2, self.rect.3
        );
        if self.order_logged && cad_below {
            return;
        }
        self.order_logged = true;
        eprintln!("{body}");
    }
}
impl Drop for Win32CadSurface {
    fn drop(&mut self) {
        // Guarantee ordering even if no explicit release ran: GPU first, then the
        // child HWND (the top-level window belongs to Tauri).
        self.release_gpu();
    }
}
/// The physical client-area size of `top` (window/WebView container bounds).
pub fn client_size(top: HWND) -> Option<(i32, i32)> {
    let mut rect = windows::Win32::Foundation::RECT::default();
    unsafe { GetClientRect(top, &mut rect) }.ok()?;
    Some((rect.right - rect.left, rect.bottom - rect.top))
}
/// Register the CAD window class once per process.
pub(crate) fn ensure_class() -> Result<(), String> {
    static CLASS: OnceLock<Result<(), String>> = OnceLock::new();
    CLASS
        .get_or_init(|| {
            let instance = unsafe { GetModuleHandleW(PCWSTR::null()) }
                .map_err(|error| format!("GetModuleHandleW failed: {error}"))?;
            let class = WNDCLASSEXW {
                cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
                style: CS_HREDRAW | CS_VREDRAW,
                lpfnWndProc: Some(cad_window_proc),
                cbClsExtra: 0,
                cbWndExtra: 0,
                hInstance: HINSTANCE(instance.0),
                hIcon: Default::default(),
                hCursor: Default::default(),
                hbrBackground: Default::default(),
                lpszMenuName: PCWSTR::null(),
                lpszClassName: w!("YACR_CAD_CHILD"),
                hIconSm: Default::default(),
            };
            let atom = unsafe { RegisterClassExW(&class) };
            if atom == 0 {
                let error = unsafe { GetLastError() };
                if error != ERROR_CLASS_ALREADY_EXISTS {
                    return Err(format!("RegisterClassExW({CAD_CLASS}) failed: {error:?}"));
                }
            }
            Ok(())
        })
        .clone()
}
