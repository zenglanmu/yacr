//! Webview reparenting, input pass-through and the native X11 classification
//! helpers (free functions and small private types).
//!
//! The WebView is reparented **above** the drawing area: DOM-on-top is the only
//! production arrangement. The X11 helpers are retained but unreachable: X11 runs
//! `surfaceMode=dom-canvas` (ADR 0024) and never installs this bridge.

#![allow(unused_imports, unused_macros)]
use std::ffi::c_void;
use std::ptr::NonNull;

use gtk::glib::translate::ToGlibPtr;
use gtk::prelude::*;

use crate::wayland_surface::is_wayland_display;

use super::{
    BridgeState, GPU_REFUSAL_LOG, OVERLAYS, REPARENT_DONE, WEBVIEW_FILL_ACTIVE, WEBVIEW_SIZE_LOG,
    WEBVIEW_WIDGET,
};

mod gpu_memory_refusal_line;
mod reparent_webview;
pub(crate) use gpu_memory_refusal_line::{
    classify_native, drawing_area_matches_dom, gpu_memory_refusal_line, init_allowed,
    log_gpu_memory_refusal, panic_payload_message, pending_prerequisite, pending_reason_changed,
    wayland_aligned_buffer_size, wayland_buffer_scale, NativeHandles, NativeStatus,
};
pub(crate) use reparent_webview::{
    allocate_webview, apply_allocation, apply_input_passthrough, connect_webview_fill,
    count_or_none, emit_webview_state, log_webview_size, render_error_class, webview_target_size,
    WebviewSkip, GPU_MEMORY_CLASS,
};
pub use reparent_webview::{reparent_webview, sync_webview_size};
