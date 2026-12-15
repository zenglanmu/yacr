#![allow(unused_imports, unused_macros)]
use super::*;

/// The one stable GPU-memory refusal line, in the headless CLI's vocabulary.
///
/// Fixed field order and `none` for an absent cap/limit, so a refused session is
/// diagnosable from the log alone (the structured facts are also carried by the
/// error message and by [`cad_render_wgpu::GpuMemoryRefusal`]).
pub(crate) fn gpu_memory_refusal_line(
    device_out_of_memory: bool,
    category: &str,
    used_bytes: u64,
    requested_bytes: u64,
    cap_bytes: Option<u64>,
    limit_bytes: Option<u64>,
) -> String {
    let origin = if device_out_of_memory {
        "device-out-of-memory"
    } else {
        "application-budget"
    };
    format!(
        "[probe] gpu-memory-refused: origin={origin} category={category} used={used_bytes} \
         requested={requested_bytes} cap={} limit={}",
        count_or_none(cap_bytes),
        count_or_none(limit_bytes),
    )
}
/// Log one GPU-memory refusal, deduplicated on the line body.
///
/// A refused staging attempt can be retried on the next tick; logging every retry
/// would bury the event. A *different* refusal (category, counts, cap) still logs.
pub(crate) fn log_gpu_memory_refusal(refusal: &cad_render_wgpu::GpuMemoryRefusal) {
    let line = gpu_memory_refusal_line(
        refusal.is_device_out_of_memory(),
        refusal.category.label(),
        refusal.used_bytes,
        refusal.requested_bytes,
        refusal.cap_bytes,
        refusal.limit_bytes,
    );
    let unchanged = GPU_REFUSAL_LOG.with(|last| last.borrow().as_deref() == Some(line.as_str()));
    if unchanged {
        return;
    }
    GPU_REFUSAL_LOG.with(|last| *last.borrow_mut() = Some(line.clone()));
    eprintln!("{line}");
}
/// Whether GPU init is allowed from `state` (B1): only `AwaitingMap`/`Suspended`.
pub(crate) fn init_allowed(state: &BridgeState) -> bool {
    matches!(state, BridgeState::AwaitingMap | BridgeState::Suspended)
}
/// Whether a new "not ready yet" reason differs from the last one logged.
///
/// A deferral is logged once per change, so a persistently pending Wayland
/// global/selection does not spam the log but is still visible.
pub(crate) fn pending_reason_changed(current: Option<&str>, reason: &str) -> bool {
    current != Some(reason)
}
/// The integer buffer scale handed to the Wayland child surface: GTK3 only
/// reports integer scale, and it is never below 1.
pub(crate) fn wayland_buffer_scale(scale_factor: i32) -> i32 {
    scale_factor.max(1)
}
/// Grow a physical buffer size to the next integer multiple of `buffer_scale`.
///
/// A Wayland surface's buffer size is in device pixels and must be an integer
/// multiple of the surface's `buffer_scale`; otherwise the compositor raises
/// `wl_surface` error 2 (`invalid_size`: "Buffer size (WxH) must be an integer
/// multiple of the buffer_scale (N)"). That is a **protocol error on the
/// connection**, not a per-frame failure: the display and the process die with
/// it. The single CAD size authority (`round(rect × scale)`) produces odd sizes
/// at a 2× output (3963×1645), so the child buffer is grown to the next
/// multiple.
///
/// Growth (never shrink) keeps the CAD rect fully covered; the added strip is
/// below `buffer_scale` device pixels (≤ 0.5 logical px at 2×), the same order
/// as the already-integer drawing-area allocation and the integer
/// `wl_subsurface.set_position` origin. A zero axis stays zero (the caller
/// waits), and a scale below 1 is treated as 1.
pub(crate) fn wayland_aligned_buffer_size(size: (u32, u32), buffer_scale: i32) -> (u32, u32) {
    let scale = u32::try_from(buffer_scale.max(1)).unwrap_or(1);
    if scale == 1 || size.0 == 0 || size.1 == 0 {
        return size;
    }
    let align = |value: u32| value.saturating_add(scale - 1) / scale * scale;
    (align(size.0), align(size.1))
}
/// Whether the native drawing area occupies exactly the React DOM CAD rect.
///
/// The DOM rect is relative to the margin-receiving container (the overlay), so
/// the drawing area's **toplevel-relative** origin must equal the container's
/// toplevel origin plus the DOM rect origin, and its size must equal the DOM
/// rect size. Both are logical (CSS) pixels. The surface is blitted 1:1 and
/// pointer input maps through the DOM rect, so a disagreement stretches the
/// image or offsets the pointer. A tolerance of one logical pixel absorbs GTK's
/// integer rounding.
///
/// `None` origins mean the widgets are not realized/allocated yet: not a match
/// (the caller must wait or drive the layout), never a silent success.
pub(crate) fn drawing_area_matches_dom(
    container_origin: Option<(i32, i32)>,
    drawing_area_origin: Option<(i32, i32)>,
    drawing_area_size: (i32, i32),
    dom: (f32, f32, f32, f32),
) -> bool {
    let (Some((container_x, container_y)), Some((area_x, area_y))) =
        (container_origin, drawing_area_origin)
    else {
        return false;
    };
    let close = |a: i32, b: f32| (a as f32 - b).abs() <= 1.0;
    close(area_x, container_x as f32 + dom.0)
        && close(area_y, container_y as f32 + dom.1)
        && close(drawing_area_size.0, dom.2)
        && close(drawing_area_size.1, dom.3)
}
/// A bounded, human-readable summary of a caught panic payload.
///
/// The panic message from `catch_unwind` is preserved for diagnostics but capped
/// so an adversarial/large payload cannot flood the log.
pub(crate) fn panic_payload_message(payload: &(dyn std::any::Any + Send)) -> String {
    const MAX_CHARS: usize = 200;
    let text = if let Some(text) = payload.downcast_ref::<&str>() {
        (*text).to_string()
    } else if let Some(text) = payload.downcast_ref::<String>() {
        text.clone()
    } else {
        "non-string panic payload".to_string()
    };
    if text.chars().count() > MAX_CHARS {
        let mut bounded: String = text.chars().take(MAX_CHARS).collect();
        bounded.push('…');
        bounded
    } else {
        text
    }
}
/// The transient prerequisites for a native surface, in order. `None` means the
/// widget is realized/mapped with its own window and native classification may
/// proceed; `Some(reason)` means "not ready yet" — the caller must **defer**
/// (keep `AwaitingMap`/`Suspended`) and never turn this into a terminal failure.
#[allow(dead_code)]
pub(crate) fn pending_prerequisite(
    has_window: bool,
    realized: bool,
    mapped: bool,
) -> Option<&'static str> {
    if !has_window {
        return Some("drawing area does not own a window yet");
    }
    if !realized {
        return Some("drawing area is not realized");
    }
    if !mapped {
        return Some("drawing area is not mapped");
    }
    None
}
/// Verified native X11 handles for the drawing area's own GdkWindow (B2).
#[allow(dead_code)]
pub(crate) struct NativeHandles {
    pub(crate) xid: core::ffi::c_ulong,
    pub(crate) display: NonNull<c_void>,
    pub(crate) screen: i32,
    /// Native (logical) window geometry, recorded for evidence.
    pub(crate) geom: (i32, i32),
    /// Retained so the XID/display stay valid while the surface exists.
    _window: gdk::Window,
    _display: gdkx11::X11Display,
}
/// Outcome of probing the drawing area's native X window.
#[allow(dead_code)]
pub(crate) enum NativeStatus {
    /// A real native X child window is ready for a surface.
    Ready(NativeHandles),
    /// Not ready yet (transient); keep waiting, never fail.
    Pending(&'static str),
    /// Genuinely terminal native problem; never retried.
    Fatal(String),
}
/// Classify the drawing area's native X window. Transient states (not
/// realized/mapped, no own GdkWindow, empty or not-steady geometry, not yet a
/// descendant of the top level) are [`NativeStatus::Pending`]; only terminal
/// native problems (not an X11 window, wrong screen/backend, invalid handles)
/// are [`NativeStatus::Fatal`]. `set_has_window` is not sufficient on its own.
/// There is **no screen-0 fallback**.
#[allow(dead_code)]
pub(crate) fn classify_native(
    drawing_area: &gtk::DrawingArea,
    top_level: &gtk::ApplicationWindow,
) -> NativeStatus {
    assert!(
        gtk::is_initialized_main_thread(),
        "gtk bridge classify_native must run on the GTK main thread"
    );
    if let Some(reason) = pending_prerequisite(
        drawing_area.has_window(),
        drawing_area.is_realized(),
        drawing_area.is_mapped(),
    ) {
        return NativeStatus::Pending(reason);
    }
    let Some(gdk_window) = drawing_area.window() else {
        return NativeStatus::Pending("drawing area has no GdkWindow");
    };
    // Explicit native promotion: `set_has_window` alone does NOT guarantee a
    // native X window. A FALSE here is terminal (the widget cannot be native).
    let native_ok = unsafe { gdk::ffi::gdk_window_ensure_native(gdk_window.to_glib_none().0) != 0 };
    if !native_ok {
        return NativeStatus::Fatal(
            "gdk_window_ensure_native returned FALSE (not a native window)".into(),
        );
    }
    if !gdk_window.is_visible() {
        return NativeStatus::Pending("drawing area GdkWindow is not visible/mapped");
    }
    let (gx, gy, gw, gh) = gdk_window.geometry();
    if gw <= 0 || gh <= 0 {
        return NativeStatus::Pending("drawing area GdkWindow geometry is empty");
    }
    // The native window must be a real descendant of the top level (parent chain)
    // and its geometry must be steady (equal to the widget allocation). If either
    // is not true yet, wait for a steady state instead of failing.
    let Some(top_gdk) = top_level.window() else {
        return NativeStatus::Pending("top-level GdkWindow is not realized yet");
    };
    let Some(top_xid) = top_gdk
        .clone()
        .downcast::<gdkx11::X11Window>()
        .ok()
        .map(|x| x.xid())
    else {
        return NativeStatus::Fatal("top-level GdkWindow is not an X11 window".into());
    };
    let mut cur = gdk_window.parent();
    let mut descendant = false;
    while let Some(parent) = cur {
        if let Ok(x) = parent.clone().downcast::<gdkx11::X11Window>() {
            if x.xid() == top_xid {
                descendant = true;
                break;
            }
        }
        cur = parent.parent();
    }
    if !descendant {
        return NativeStatus::Pending("drawing area is not a descendant of the top level yet");
    }
    let alloc_w = drawing_area.allocated_width();
    let alloc_h = drawing_area.allocated_height();
    if (gw - alloc_w).abs() > 1 || (gh - alloc_h).abs() > 1 {
        return NativeStatus::Pending("native geometry is not steady (allocation mismatch)");
    }
    let Ok(x11_window) = gdk_window.clone().downcast::<gdkx11::X11Window>() else {
        return NativeStatus::Fatal("GdkWindow is not an X11 window".into());
    };
    let xid = x11_window.xid();

    let display = gdk_window.display();
    let Ok(x11_display) = display.downcast::<gdkx11::X11Display>() else {
        return NativeStatus::Fatal("GdkDisplay is not an X11 display".into());
    };
    let Ok(screen) = gdk_window
        .screen()
        .downcast::<gdkx11::X11Screen>()
        .map(|s| s.screen_number())
    else {
        return NativeStatus::Fatal("GdkScreen is not an X11 screen (wrong backend)".into());
    };
    // SAFETY: `x11_display` is a live GdkX11Display; the returned Xlib Display
    // pointer is owned by GDK and lives as long as the display.
    let xdisplay = unsafe {
        gdkx11::ffi::gdk_x11_display_get_xdisplay(x11_display.to_glib_none().0) as *mut c_void
    };
    let Some(display) = NonNull::new(xdisplay) else {
        return NativeStatus::Fatal("Xlib Display is null (invalid handles)".into());
    };

    let _ = (gx, gy);
    NativeStatus::Ready(NativeHandles {
        xid,
        display,
        screen,
        geom: (gw, gh),
        _window: gdk_window,
        _display: x11_display,
    })
}
