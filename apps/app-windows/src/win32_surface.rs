//! The native CAD surface: an in-process child HWND **below** the WebView2
//! layer, presented by the single renderer presenter.
//!
//! ## Composition contract
//!
//! 1. wry creates a host-process container window (class `WRY_WEBVIEW`,
//!    `WS_CHILD | WS_CLIPCHILDREN`) inside the Tauri top-level window and parents
//!    the cross-process WebView2 render windows to it. That container is the only
//!    host-owned parent we can touch; the WebView2 child windows belong to
//!    `msedgewebview2.exe` and cannot be subclassed.
//! 2. This module creates a sibling `WS_CHILD` window (class `YACR_CAD_CHILD`,
//!    `WS_CHILD | WS_VISIBLE | WS_DISABLED | WS_CLIPSIBLINGS`) under the same
//!    top-level window, then places it **directly below** the `WRY_WEBVIEW`
//!    container with `SetWindowPos(cad, container, …)` (creation order plus an
//!    explicit re-assert). `WS_DISABLED` is the belt-and-braces counterpart of the
//!    Wayland empty input region: the CAD surface is display-only and never takes
//!    OS input; the DOM is the single input funnel.
//! 3. The renderer surface is a **DirectComposition** surface, not a
//!    HWND-targeted swapchain: this module owns an `IDCompositionDevice`, an
//!    `IDCompositionTarget` for the CAD child HWND and its root
//!    `IDCompositionVisual`; the presenter is built from that visual
//!    ([`SurfaceProbePresenter::new_from_composition_visual`]), so wgpu-hal
//!    creates the swapchain with `CreateSwapChainForComposition` and binds it with
//!    `IDCompositionVisual::SetContent`. Why: under a transparent
//!    (`WS_EX_NOREDIRECTIONBITMAP`) top-level window a HWND flip chain
//!    (`DXGI_SWAP_EFFECT_FLIP_DISCARD`, hardcoded by wgpu-hal 30) binds to the
//!    **top-level** DWM visual, which a `WS_CHILD` does not have — its pixels are
//!    produced and presented but never composed. There are **no** other renderer
//!    changes, no readback, and exactly one presenter.
//!
//! Geometry comes only from the accepted React CAD rect. The child's **size** is
//! `cad_ui_core::layout::physical_content_size` (one rounding of `round(side ·
//! scale)`, the render session's own formula), so `child size == session render
//! target` by construction at every scale — the presenter refuses to blit a
//! size-mismatched texture, making an independently rounded size a total present
//! failure. The **offset** is `round(x · scale)`, rounded independently (a
//! half-pixel placement is invisible and never reaches the size guard). A
//! residual disagreement is never "fixed" by stretching the image.
//!
//! Lifecycle: `AwaitingMap` → `Ready` (presenter created) → `Suspended`
//! (released, re-init allowed) / `Closing` (terminal). Release order is always
//! presenter → child HWND → top-level window; `Drop` repeats the guarantee.
//!
//! Everything here runs on the host main thread (the thread that owns the native
//! windows); the value is `!Send` and lives in the host thread-local.

#![allow(unused_imports, unused_macros)]
use std::marker::PhantomData;
use std::rc::Rc;
use std::sync::OnceLock;

use cad_engine::render::RenderSessionHandle;
use cad_render_wgpu::{
    gpu_time::GpuTimeConfig, ProbeBackendPolicy, ProbeError, ProbeFrameStats, ProbePresentMode,
    SurfaceProbePresenter,
};
use cad_ui_core::layout::{physical_content_size, CadMetrics};
use windows::core::{w, Interface, BOOL, PCWSTR};
use windows::Win32::Foundation::{
    GetLastError, ERROR_CLASS_ALREADY_EXISTS, HINSTANCE, HWND, LPARAM, LRESULT, WPARAM,
};
use windows::Win32::Graphics::DirectComposition::{
    DCompositionCreateDevice, IDCompositionDevice, IDCompositionRectangleClip, IDCompositionTarget,
    IDCompositionVisual,
};
use windows::Win32::Graphics::Gdi::{BeginPaint, EndPaint, InvalidateRect, PAINTSTRUCT};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, EnumChildWindows, GetClassNameW, GetClientRect,
    GetWindow, GetWindowLongPtrW, RegisterClassExW, SetWindowPos, CS_HREDRAW, CS_VREDRAW,
    GWL_EXSTYLE, GW_HWNDNEXT, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOOWNERZORDER, SWP_NOSIZE,
    WINDOW_EX_STYLE, WINDOW_STYLE, WM_ERASEBKGND, WM_PAINT, WNDCLASSEXW, WS_CHILD, WS_CLIPSIBLINGS,
    WS_DISABLED, WS_EX_NOREDIRECTIONBITMAP, WS_VISIBLE,
};

mod composition;
mod discovery;
mod geometry;
mod present_error;
mod styles;

use crate::composition_geometry::composition_placement;
use composition::CompositionSurface;
use discovery::find_webview_container;
use geometry::reconfigure_plan;
pub use geometry::size_authority_verdict;
use present_error::render_error_class;
pub use present_error::{CadPresentClass, CadPresentError};
use styles::{
    child_ex_style, child_no_clipsiblings_requested, child_no_redirect_requested, child_style,
    gdi_marker_requested, log_child_ex_style, paint_gdi_marker, solid_frame_requested,
};
pub use styles::{
    ex_style_is_no_redirection_bitmap, no_redirection_bitmap_state, NoRedirectionBitmapState,
};

mod cad_class;
mod cad_window_proc;
pub(crate) use cad_window_proc::cad_window_proc;
mod install;
mod set_render_session;
pub use cad_class::{BridgeState, Win32CadSurface};
pub(crate) use cad_class::{CAD_CLASS, WEBVIEW_CONTAINER_CLASS};
pub use set_render_session::client_size;
pub(crate) use set_render_session::ensure_class;
