//! React CAD layout → native child placement for one host tick.

use std::sync::{Arc, Mutex};

use cad_ui_core::layout::{surface_metrics, LayoutError};

use super::tick_support::log_present_error;
use super::{lock, RenderTelemetry, Shared, CAD_ENV, SURFACE};

/// Install the native child `UIView` once `with_webview` has delivered the
/// WKWebView/UIViewController pointers. Runs on the host main thread (the tick).
pub(super) fn ensure_surface_installed(shared: &Arc<Mutex<Shared>>) {
    let already = SURFACE.with(|cell| cell.borrow().is_some());
    if already {
        return;
    }
    let Some((webview, view_controller)) = crate::host::take_pending_webview_handles() else {
        return;
    };
    let gpu_time = cad_render_wgpu::gpu_time::GpuTimeConfig {
        enabled: std::env::var_os("YACR_PROBE_GPU_TIME").is_some(),
    };
    match crate::ios_surface::IosCadSurface::install(
        webview as *mut std::ffi::c_void,
        view_controller as *mut std::ffi::c_void,
        gpu_time,
    ) {
        Ok(surface) => {
            SURFACE.with(|cell| *cell.borrow_mut() = Some(surface));
            // The DOM rect may already have been accepted before the surface
            // existed; revalidate it against the new generation on the next tick.
            lock(shared).layout_revalidate = true;
            eprintln!("[probe] ios CAD child installed (display-only, below WKWebView)");
        }
        Err(error) => {
            eprintln!("[probe] ios CAD child install FAILED: {error} (no fallback)");
            lock(shared).shell.status.error =
                Some(format!("ios CAD surface install failed: {error}"));
        }
    }
}

/// Validate the DOM CAD rect against the container and place the child `UIView`.
///
/// The child's size comes from the same authority the render session uses
/// (`physical_content_size`), never from scaled insets: see
/// `IosCadSurface::apply_layout`.
pub(super) fn place_child(
    shared: &Arc<Mutex<Shared>>,
    telemetry: &Arc<Mutex<RenderTelemetry>>,
    size: tauri::PhysicalSize<u32>,
    container_bounds: (f32, f32),
    scale: f64,
) {
    let last_rect = lock(shared).shell.input.last_rect();
    let Some(rect) = last_rect else {
        return;
    };
    let (revalidate, decision) = {
        let mut state = lock(shared);
        // Re-validate the cached rect when a GPU generation changed **or**
        // the container bounds changed (the window resized under an
        // unchanged DOM sequence).
        let revalidate = state.layout_revalidate || state.layout_bounds != Some(container_bounds);
        state.layout_revalidate = false;
        let decision = if revalidate {
            state
                .layout
                .revalidate(&rect, container_bounds.0, container_bounds.1)
        } else {
            state
                .layout
                .accept(&rect, container_bounds.0, container_bounds.1)
        };
        (revalidate, decision)
    };
    match decision {
        Ok(margins) => {
            lock(shared).layout_bounds = Some(container_bounds);
            // Keep the CAD surface source in sync with the accepted DOM rect
            // (the session validates canvas metrics against it).
            CAD_ENV.with(|cell| {
                if let Some(env) = cell.borrow().as_ref() {
                    env.surface.set_metrics(surface_metrics(&rect, scale));
                }
            });
            let layout_result = SURFACE.with(|cell| {
                cell.borrow_mut()
                    .as_mut()
                    .map(|surface| surface.apply_layout(&rect, scale))
            });
            if let Some(Err(error)) = layout_result {
                log_present_error(telemetry, &error);
                lock(shared).shell.status.error =
                    Some(format!("ios CAD child placement failed: {}", error.text));
            }
            let geometry = SURFACE.with(|cell| {
                let borrowed = cell.borrow();
                borrowed.as_ref().map(|surface| {
                    (
                        surface.desired_size(),
                        surface.surface_size(),
                        format!("{:?}", surface.state()),
                    )
                })
            });
            let (desired, presented, state_label) =
                geometry.unwrap_or(((0, 0), None, "absent".to_string()));
            // The size invariant, stated as a verdict rather than left to the
            // reader: the child is sized from the same authority the render
            // session uses, and a presented surface must equal it. `FAIL` here
            // means the presenter's size guard will refuse every frame.
            let target = cad_ui_core::layout::physical_content_size(&rect, scale);
            // `apply_layout` reconfigures the swapchain in the same step, so
            // this verdict reflects the post-layout state (no one-tick lag).
            let size_authority =
                crate::ios_surface::size_authority_verdict(desired, presented, target);
            // Distinguish every geometry explicitly (evidence only; emitted
            // only on a layout change, never per frame): the DOM CAD rect,
            // the margin-receiving client area and the physical child size.
            eprintln!(
                "[probe] geometry top={}x{} container={:.0}x{:.0} dom={}x{} dom_xy=({},{}) scale={} dom_physical={}x{} native_surface={}x{} child_desired={}x{} size_authority={} margins top={} bottom={} start={} end={} revalidated={} state={}",
                size.width,
                size.height,
                container_bounds.0,
                container_bounds.1,
                rect.width,
                rect.height,
                rect.x,
                rect.y,
                scale,
                target.0,
                target.1,
                presented.map(|s| s.0).unwrap_or(0),
                presented.map(|s| s.1).unwrap_or(0),
                desired.0,
                desired.1,
                size_authority,
                margins.top,
                margins.bottom,
                margins.start,
                margins.end,
                revalidate,
                state_label,
            );
        }
        Err(LayoutError::StaleSequence) => {}
        Err(error) => {
            if revalidate {
                // The cached rect no longer fits the current client area:
                // wait for fresh metrics instead of applying stale margins.
                eprintln!(
                    "[probe] layout revalidation deferred (waiting for fresh metrics): {error:?}"
                );
            } else {
                lock(shared).shell.status.error = Some(format!("layout rejected: {error:?}"));
            }
        }
    }
}
