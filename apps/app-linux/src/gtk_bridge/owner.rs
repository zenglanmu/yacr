//! GPU-init and Wayland lifecycle methods of [`GtkOverlayOwner`].

#![allow(unused_imports, unused_macros)]
use std::ffi::c_void;
use std::marker::PhantomData;
use std::ptr::NonNull;

use crate::wayland_surface::{
    is_wayland_display, EnsureChild, NativeHealth, SubsurfaceReadiness, WaylandSurface,
};
use cad_render_wgpu::{
    gpu_time::GpuTimeConfig, ProbeBackendPolicy, ProbePresentMode, SurfaceProbePresenter,
};
use gtk::prelude::*;
use raw_window_handle::{
    RawDisplayHandle, RawWindowHandle, WaylandDisplayHandle, WaylandWindowHandle,
    XlibDisplayHandle, XlibWindowHandle,
};

use super::native::{
    apply_input_passthrough, classify_native, drawing_area_matches_dom, init_allowed,
    panic_payload_message, pending_reason_changed, wayland_buffer_scale, NativeStatus,
};
use super::{BridgeState, GtkOverlayOwner, OVERLAYS, REPARENT_DONE};

mod display_is_wayland;
mod install;
mod install_parent_alpha_clear;
pub(crate) use install_parent_alpha_clear::install_parent_alpha_clear;
