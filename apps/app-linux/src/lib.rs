//! Native Linux desktop host for the CAD viewer/measure/annotation app.
//!
//! The host is a **React (Vite) chrome in a Tauri 2 webview** using the
//! `native-below` carrier (native wgpu CAD surface below the transparent
//! React/WebView toplevel):
//!
//! - **native Wayland**: the CAD surface is an app-owned `wl_subsurface` placed
//!   below the GTK toplevel; the single Tauri event loop drives
//!   `cad-render-wgpu::SurfaceProbePresenter` on it;
//! - **X11/XWayland**: the CAD surface is an app-owned managed, undecorated
//!   top-level X11 window stacked immediately below the transparent GTK/WebView
//!   toplevel (child siblings cannot alpha-composite on X11); the same presenter
//!   renders to that window.
//!
//! In both cases the DOM owns pixel overlays and the single input funnel, and a
//! small status/input protocol is exposed to the frontend. (`dom-canvas` remains
//! the browser carrier in `app-web` when a host reports it; the Linux desktop
//! host no longer selects it.)
//!
//! The platform-independent half (wire protocol, logical layout, CAD session,
//! shell admission/error state, i18n catalogs) lives in `cad-ui-core` and is
//! imported directly. `host::*` exposes only thin convenience re-exports
//! (`host::LaunchOptions`, `host::cad_status`, …) consumed inside this crate —
//! aliases for app-internal call sites, not a compatibility shim layer.
//!
//! **Linux only** (GTK X11/XWayland **or** native Wayland; the native CAD
//! partition is an app-owned Wayland `wl_subsurface` on Wayland and an app-owned
//! managed top-level X11 window below the transparent app toplevel on X11). On
//! every other target this crate's GUI modules are empty (no `tauri`/`wry`/`tao`,
//! no GTK, no renderer), so the binary is an explicit NOT IMPLEMENTED stub
//! ([`entry::run`] returns an error). A workspace-wide wasm (or other-target)
//! `--lib` check therefore validates isolation instead of pretending the host
//! can run there.

#[cfg(target_os = "linux")]
pub mod backend;
#[cfg(target_os = "linux")]
pub mod canvas_runtime;
#[cfg(target_os = "linux")]
pub mod evidence;
#[cfg(target_os = "linux")]
pub mod gtk_bridge;
#[cfg(target_os = "linux")]
pub mod host;
#[cfg(target_os = "linux")]
mod main_thread;
#[cfg(target_os = "linux")]
mod nvidia_quirk;
#[cfg(target_os = "linux")]
pub mod platform;
#[cfg(target_os = "linux")]
pub mod recovery_store;
#[cfg(target_os = "linux")]
pub mod redraw;
#[cfg(target_os = "linux")]
mod stacking_regression;
#[cfg(target_os = "linux")]
pub mod wayland_surface;
#[cfg(target_os = "linux")]
pub mod ymodel_archive;

/// Carrier-level tests that need the container crate (a real `.ymodel` file on
/// disk); shared `cad-*` layers cannot link it.
#[cfg(all(test, target_os = "linux"))]
mod tests;

#[cfg(target_os = "linux")]
pub use backend::{
    install_surface_mode, parse_backend_policy, prepare_backend, surface_mode, BackendPlan,
    BackendPolicy, ResolvedBackend, SurfaceMode, DOM_CANVAS, NATIVE_BELOW,
};

/// The desktop entry point: Linux runs the real host, every other target is an
/// explicit NOT IMPLEMENTED error (see [`entry::run`]).
pub mod entry;
