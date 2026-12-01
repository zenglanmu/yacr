#![allow(unused_imports, unused_macros)]
use super::*;

/// The child-window procedure: the presenter paints the surface, so the background
/// is never erased and `WM_PAINT` is acknowledged without GDI drawing.
pub(crate) unsafe extern "system" fn cad_window_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    match msg {
        WM_ERASEBKGND => {
            // Diagnostic V1: a GDI marker proves whether OUR child-window content
            // reaches the composited output / shows up in a capture at all. It is
            // painted only under the knob and never touches the swapchain path.
            if gdi_marker_requested() {
                paint_gdi_marker(hwnd);
            }
            LRESULT(1)
        }
        WM_PAINT => {
            let mut paint = PAINTSTRUCT::default();
            let _ = unsafe { BeginPaint(hwnd, &mut paint) };
            let _ = unsafe { EndPaint(hwnd, &paint) };
            if gdi_marker_requested() {
                paint_gdi_marker(hwnd);
            }
            LRESULT(0)
        }
        _ => unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) },
    }
}
