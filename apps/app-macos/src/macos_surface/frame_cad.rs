#![allow(unused_imports, unused_macros)]
use super::*;

impl MacosCadSurface {
    /// Draw one CAD frame through the bound render session and present it.
    ///
    /// `Ok(None)` means the engine has no new frame **and** no reusable retained
    /// frame: the caller waits — no blank or fake grid is drawn. Frame-state
    /// failures are explicit and **classified** ([`CadPresentError`]) so the host
    /// can emit a stable `[probe] cad-present-error class=…` marker instead of
    /// guessing from free text; a device loss marks the session device as failed
    /// and does not loop.
    pub fn frame_cad(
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
            // and the refusal carries its own `gpu_memory` class.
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
                if error.is_device_loss() {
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

    /// Stop and drop the GPU presenter (the child view stays attached so a later
    /// re-init can reuse it).
    ///
    /// Ordering: detach the session → drop the presenter. Safe to call
    /// repeatedly (there is no permanent latch; a later re-init is allowed and a
    /// repeated release is a no-op).
    pub fn release_gpu(&mut self) {
        if let Some(session) = self.session.as_ref() {
            session.detach_device();
            eprintln!("[probe] macos surface: render session detached (before GPU drop)");
        }
        self.clear_presenter_cache();
        if let Some(mut presenter) = self.presenter.take() {
            presenter.stop();
            drop(presenter);
            eprintln!(
                "[probe] macos surface: GPU released (generation {})",
                self.generation
            );
        }
        self.cad.setHidden(true);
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
            eprintln!("[probe] macos surface session attach FAILED (released): {error}");
            return Some(Err(message));
        }
        eprintln!(
            "[probe] macos surface: render session attached (generation {})",
            self.generation
        );
        None
    }

    fn clear_presenter_cache(&mut self) {
        if let Some(presenter) = self.presenter.as_mut() {
            presenter.clear_binding_cache();
        }
    }
}
impl Drop for MacosCadSurface {
    fn drop(&mut self) {
        // Guarantee ordering even if no explicit release ran: GPU first, then the
        // child view (the content view and window belong to Tauri).
        self.release_gpu();
        self.cad.removeFromSuperview();
    }
}
/// Locate the child WKWebView among the content view's subviews.
///
/// Tauri exposes the WKWebView pointer only through the asynchronous
/// `Webview::with_webview` callback (`PlatformWebview::inner`), which cannot be
/// used while `setup` needs the pointer synchronously. The class check is exact
/// (`isKindOfClass:WKWebView`), so an unrelated subview is never used as the
/// ordering anchor.
pub(crate) fn find_webview_view(content: &NSView) -> Option<NonNull<NSView>> {
    let class = AnyClass::get(c"WKWebView")?;
    let subviews = content.subviews();
    for index in 0..subviews.count() {
        let view = subviews.objectAtIndex(index);
        if view.isKindOfClass(class) {
            return NonNull::new(Retained::as_ptr(&view) as *mut NSView);
        }
    }
    None
}
