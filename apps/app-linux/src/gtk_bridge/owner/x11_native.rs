#![allow(unused_imports, unused_macros)]
use super::*;
use crate::gtk_bridge::x11_surface::{self, X11Surface};
use gtk::glib::translate::ToGlibPtr;
use std::rc::Rc;

impl GtkOverlayOwner {
    /// X11 GPU init: create the app-owned top-level CAD window (stacked below
    /// the transparent GTK toplevel) and build the wgpu presenter on its XID.
    pub(crate) fn try_init_gpu_x11(
        &mut self,
        phys_w: u32,
        phys_h: u32,
        _scale: i32,
    ) -> Option<Result<(), String>> {
        assert!(
            gtk::is_initialized_main_thread(),
            "gtk bridge x11 init must run on the GTK main thread"
        );
        if self.x11_surface.is_none() {
            let Some(top_gdk) = self.top_level.window() else {
                return self.defer("top-level GdkWindow is not realized yet");
            };
            let Ok(owner_x11) = top_gdk.clone().downcast::<gdkx11::X11Window>() else {
                let error = "top-level GdkWindow is not an X11 window".to_string();
                self.state = BridgeState::Failed(error.clone());
                eprintln!("[probe] bridge x11 FAILED (terminal): {error}");
                return Some(Err(error));
            };
            let Ok(display_x11) = self.drawing_area.display().downcast::<gdkx11::X11Display>()
            else {
                let error = "GDK display is not an X11 display".to_string();
                self.state = BridgeState::Failed(error.clone());
                eprintln!("[probe] bridge x11 FAILED (terminal): {error}");
                return Some(Err(error));
            };
            let Some(screen) = self
                .drawing_area
                .screen()
                .and_then(|screen| screen.downcast::<gdkx11::X11Screen>().ok())
                .map(|screen| screen.screen_number())
            else {
                let error = "GDK screen is not an X11 screen".to_string();
                self.state = BridgeState::Failed(error.clone());
                eprintln!("[probe] bridge x11 FAILED (terminal): {error}");
                return Some(Err(error));
            };
            // SAFETY: live GDK-owned X11 display; pointer lives as long as GDK.
            let display =
                unsafe { gdkx11::ffi::gdk_x11_display_get_xdisplay(display_x11.to_glib_none().0) };
            let surface = match X11Surface::new(display, screen, owner_x11.xid()) {
                Ok(surface) => Rc::new(surface),
                Err(error) => {
                    let message = format!("x11 CAD surface create failed: {error}");
                    self.state = BridgeState::Failed(message.clone());
                    eprintln!("[probe] bridge x11 FAILED (terminal): {error}");
                    return Some(Err(message));
                }
            };
            eprintln!(
                "[probe] bridge x11 surface: cad_xid={:#x} owner_xid={:#x} override_redirect=false managed=true undecorated=true placement=top-level-below-owner",
                surface.xid(),
                owner_x11.xid(),
            );
            x11_surface::register(surface.clone());
            self.x11_surface = Some(surface);
        }
        self.sync_x11_surface();
        let Some(surface) = self.x11_surface.clone() else {
            return self.defer("x11 CAD surface is not created yet");
        };
        if !surface.is_viewable() {
            return self.defer("x11 CAD window is not mapped/viewable yet");
        }
        let Some(display_nn) = NonNull::new(surface.display_ptr().cast::<c_void>()) else {
            let error = "Xlib Display is null".to_string();
            self.state = BridgeState::Failed(error.clone());
            eprintln!("[probe] bridge x11 FAILED (terminal): {error}");
            return Some(Err(error));
        };
        self.pending_reason = None;
        let backend_policy =
            ProbeBackendPolicy::parse(crate::host::wgpu_backend_preference().as_deref());
        let created = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| unsafe {
            SurfaceProbePresenter::new_from_raw_handles(
                RawDisplayHandle::Xlib(XlibDisplayHandle::new(Some(display_nn), surface.screen())),
                RawWindowHandle::Xlib(XlibWindowHandle::new(surface.xid())),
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
                self.release_x11_surface();
                self.state = BridgeState::Failed(message.clone());
                eprintln!("[probe] bridge x11 presenter FAILED: {error}");
                return Some(Err(message));
            }
            Err(payload) => {
                let message = format!(
                    "presenter construction panicked: {}",
                    panic_payload_message(payload.as_ref())
                );
                self.release_x11_surface();
                self.state = BridgeState::Failed(message.clone());
                eprintln!("[probe] bridge x11 {message} (terminal)");
                return Some(Err(message));
            }
        };
        eprintln!(
            "[probe] bridge x11 presenter ready generation={} backend={} adapter={} device_type={} present_mode={:?} configure_us={}",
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
        if let Some(result) = self.attach_render_session() {
            return Some(result);
        }
        Some(Ok(()))
    }

    /// Keep the X11 CAD window positioned beneath the drawing area and stacked
    /// immediately below the owner's root window. No-op before creation.
    pub(crate) fn sync_x11_surface(&mut self) {
        let Some(surface) = self.x11_surface.as_ref() else {
            return;
        };
        let owner_viewable = self
            .top_level
            .window()
            .is_some_and(|window| window.is_viewable())
            && self.top_level.is_mapped();
        let origin = self
            .drawing_area
            .translate_coordinates(&self.top_level, 0, 0);
        let scale = self.buffer_scale();
        let physical = self.planned_size.or_else(|| {
            let w = self.drawing_area.allocated_width();
            let h = self.drawing_area.allocated_height();
            if w > 0 && h > 0 {
                Some((
                    (w * scale).try_into().unwrap_or(0),
                    (h * scale).try_into().unwrap_or(0),
                ))
            } else {
                None
            }
        });
        surface.sync(origin, scale, physical, owner_viewable);
    }

    /// Release the app-owned X11 CAD window (ordered after the GPU presenter).
    pub(crate) fn release_x11_surface(&mut self) {
        if let Some(surface) = self.x11_surface.take() {
            x11_surface::unregister(&surface);
            surface.hide();
        }
    }
}
