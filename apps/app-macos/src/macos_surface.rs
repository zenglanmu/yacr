//! The native CAD surface: an in-process child `NSView` **below** the WKWebView
//! layer, presented by the single renderer presenter.
//!
//! ## Composition contract
//!
//! 1. Tauri/wry creates the WKWebView as a subview of the window's content view
//!    (`window.add_child`). The content view is the only host-owned parent we
//!    need; the WKWebView is the ordering anchor.
//! 2. This module creates a sibling `NSView` (**not** layer-hosting, no
//!    responder overrides, no gesture recognizers) and inserts it with
//!    `addSubview:positioned:relativeTo:` **below** the WKWebView
//!    (`NSWindowOrderingMode::Below`). The CAD view is display-only and never
//!    takes OS input; the DOM is the single input funnel.
//! 3. The renderer surface is created from raw `AppKitWindowHandle`s for **that
//!    child view**. wgpu-hal (through `raw-window-metal`) makes the view
//!    layer-backed and inserts/observes a `CAMetalLayer`, so resize/Retina
//!    tracking is automatic and no `CAMetalLayer` is created here.
//!
//! Geometry comes only from the accepted React CAD rect. The **surface size** is
//! `cad_ui_core::layout::physical_content_size` (the render session's own
//! `round(side · scale)` formula), so the drawable and the render target are the
//! same pixel count by construction. The **view frame** is the logical rect in
//! AppKit points (bottom-left origin), which is what lets the observed layer
//! derive the same physical bounds.
//!
//! Lifecycle: `AwaitingMap` → `Ready` (presenter created) → `Suspended`
//! (released; re-init allowed) / `Closing` (terminal). Release order is always
//! presenter → render session detach; the view itself belongs to the window's
//! content view and stays attached until [`Drop`].
//!
//! Everything here runs on the host main thread (the thread that owns the
//! native views); the value is `!Send` and lives in the host thread-local.
//! Creating the Metal surface off the main thread is a hard panic in
//! `raw-window-metal`, so [`MacosCadSurface::try_init_gpu`] refuses explicitly
//! instead.

#![allow(unused_imports, unused_macros)]
use std::marker::PhantomData;
use std::ptr::NonNull;
use std::rc::Rc;

use cad_engine::render::RenderSessionHandle;
use cad_render_wgpu::{
    gpu_time::GpuTimeConfig, ProbeBackendPolicy, ProbeError, ProbeFrameStats, ProbePresentMode,
    SurfaceProbePresenter,
};
use cad_ui_core::layout::{physical_content_size, CadMetrics};
use objc2::rc::Retained;
use objc2::runtime::AnyClass;
use objc2::MainThreadMarker;
use objc2_app_kit::{NSAutoresizingMaskOptions, NSView, NSWindowOrderingMode};
use objc2_foundation::{NSObjectProtocol, NSPoint, NSRect, NSSize};
use raw_window_handle::{
    AppKitDisplayHandle, AppKitWindowHandle, RawDisplayHandle, RawWindowHandle,
};

mod geometry;
mod present_error;

use geometry::reconfigure_plan;
pub use geometry::size_authority_verdict;
use present_error::render_error_class;
pub use present_error::{CadPresentClass, CadPresentError};

mod bridge_state;
mod frame_cad;
mod install;
pub use bridge_state::{BridgeState, MacosCadSurface};
pub(crate) use frame_cad::find_webview_view;
