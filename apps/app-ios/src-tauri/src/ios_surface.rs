//! The native CAD surface: an in-process child `UIView` **below** the WKWebView
//! layer, presented by the single renderer presenter with Metal.
//!
//! ## Composition contract
//!
//! 1. Tauri/wry creates the WKWebView inside its root `UIViewController` view.
//!    The controller's view is the host-owned parent and the WKWebView is the
//!    ordering anchor.
//! 2. This module creates a sibling `UIView` (display-only, no gesture
//!    recognizers, no responder overrides) and inserts it with
//!    `insertSubview:belowSubview:` **below** the WKWebView. The CAD view never
//!    takes OS input; the DOM is the single input funnel (`.native-input` →
//!    `probe_input` IPC).
//! 3. The renderer surface is created from raw `UiKitWindowHandle`s for that
//!    child view. wgpu-hal (through `raw-window-metal`) makes the view
//!    layer-backed and inserts/observes a `CAMetalLayer`, so resize and Retina
//!    scale tracking are automatic and no `CAMetalLayer` is created here.
//!
//! Geometry comes only from the accepted React CAD rect. The **surface size** is
//! `cad_ui_core::layout::physical_content_size` (the render session's own
//! `round(side · scale)` formula), so the drawable and the render target are the
//! same pixel count by construction. The **view frame** is the logical rect in
//! UIKit points (top-left origin, y down).
//!
//! Lifecycle: `AwaitingMap` → `Ready` (presenter created) → `Suspended`
//! (released; re-init allowed) / `Closing` (terminal). Release order is always
//! presenter → render session detach; the view stays attached until [`Drop`].
//!
//! Everything here runs on the host main thread; the value is `!Send` and lives
//! in the host thread-local. Creating the Metal surface off the main thread is a
//! hard panic in `raw-window-metal`, so [`IosCadSurface::try_init_gpu`] refuses
//! explicitly instead.
//!
//! Verification reality: compile-only on the macOS runner; real-device Metal
//! presentation/rotation/DPI are **NOT VERIFIED**.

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
use objc2::MainThreadMarker;
use objc2_core_foundation::{CGPoint, CGRect, CGSize};
use objc2_foundation::NSArray;
use objc2_ui_kit::{UIApplication, UIColor, UIView, UIViewAutoresizing, UIViewController};
use raw_window_handle::{RawDisplayHandle, RawWindowHandle, UiKitDisplayHandle, UiKitWindowHandle};

mod geometry;
mod present_error;

use geometry::reconfigure_plan;
pub use geometry::size_authority_verdict;
use present_error::render_error_class;
pub use present_error::{CadPresentClass, CadPresentError};

mod bridge_state;
mod frame_cad;
mod install;
pub use bridge_state::{BridgeState, IosCadSurface};
