//! The Android native CAD surface: the frozen JNI surface callbacks and the
//! `SurfaceProbePresenter` lifecycle that presents below the WebView.
//!
//! # Composition
//!
//! The Kotlin lane inserts a `SurfaceView` at index `0` of the content frame
//! (behind the WebView, `setZOrderOnTop(false)`) and hands its
//! `android.view.Surface` to [`Java_io_github_zenglanmu_yacr_MainActivity_nativeSurfaceCreated`].
//! This module turns that `Surface` into an `ANativeWindow`, keeps it alive, and
//! builds the renderer surface from raw `AndroidNdkWindowHandle`s
//! ([`SurfaceProbePresenter::new_from_raw_handles`]) — the renderer's own
//! documented entry point for a host-owned, non-`Send` native widget. There is no
//! second window, no GLES path and no software fallback.
//!
//! # Threading (two threads, one hand-off)
//!
//! With Tauri `2.12.3`/`tao 0.37.1` the two sides are **not** the same thread:
//!
//! * the `SurfaceHolder` callbacks (and therefore the four JNI functions here)
//!   arrive on the **Android UI thread**;
//! * `tao`'s `onFirstActivityCreate` spawns a thread that prepares its own looper
//!   and calls the app entry point (`tao 0.37.1`,
//!   `platform_impl/android/ndk_glue.rs`), so the Tauri event loop — and the owner
//!   tick with every GPU call — runs there.
//!
//! The hand-off is one small `Mutex<PlatformSurface>`: the UI thread publishes
//! "which `Surface` is live, at what size" and the tick thread *takes* it. That
//! struct only holds plain data plus a refcounted `ANativeWindow` (`Send + Sync`),
//! so no GPU object ever crosses threads. The presenter and the render session
//! (which is `Rc`-based and `!Send`) stay in the tick thread's thread-local.
//!
//! Because the UI thread must not touch the presenter, `surfaceDestroyed` does not
//! drop it; it clears the platform slot and the next tick (≤16 ms) releases the
//! presenter **before** it stops presenting. The presenter holds its own
//! `ANativeWindow` reference meanwhile, so the pointer stays valid across that
//! window and the buffer queue's release cannot free it under the swapchain.
//!
//! # Ordering (frozen)
//!
//! A `NativeWindow` must outlive every GPU object that targets it, and the render
//! session must be detached **before** the device it borrowed disappears. Both are
//! enforced structurally:
//!
//! 1. [`LiveSurface`]'s `Drop` detaches the session first, before any field is
//!    dropped — so this holds on every release path *and* when the tick thread
//!    exits and the thread-local `LIVE` is dropped by its TLS destructor (which
//!    never calls [`release`]);
//! 2. [`LiveSurface`] declares `presenter` before `window`, so after `Drop` the
//!    fields are released in that order (Rust drops fields in declaration order) and
//!    the presenter goes before the window it targets;
//! 3. every explicit release path ([`release`], a replaced surface, a lost device)
//!    goes through that same `Drop`, and only then lets the platform's own
//!    `NativeWindow` reference go.
//!
//! # Pause / resume
//!
//! `surfaceDestroyed` clears the platform slot; the tick releases the presenter on
//! its next pass (a hidden surface must not keep drawing, and Android destroys the
//! buffer queue when the window is hidden). A new `surfaceCreated` produces a new
//! handle and the next tick builds a fresh presenter and re-attaches the session —
//! the session itself (the document) is untouched, so a rotation or a
//! background/foreground cycle never loses the drawing.
//!
//! # Refusals (never silent)
//!
//! * no usable surface / zero-size frame: no presenter, no frame, explicit
//!   `awaiting` state ([`SurfaceStep::Awaiting`]);
//! * no Vulkan adapter, or a **software** Vulkan adapter (SwiftShader/lavapipe):
//!   the stable marker [`crate::policy::SOFTWARE_VULKAN_MARKER`] (or the adapter
//!   error) is logged and [`SurfaceStep::Refused`] is returned; the refusal is
//!   remembered per surface creation so it is logged once, not every tick;
//! * `Lost`/`Outdated`/`Timeout`/`Occluded`/`Validation` from the swapchain:
//!   classified ([`FrameOutcome`]) instead of being retried blindly — `Lost`
//!   rebuilds, `Outdated` waits for the platform's resized extent (and retries the
//!   configure), `Timeout`/`Occluded` wait (a hidden surface is not an error), and
//!   a `Validation` failure is an explicit present error.

#![allow(unused_imports, unused_macros)]
use std::cell::RefCell;
use std::ffi::c_void;
use std::sync::Mutex;

use cad_engine::render::RenderSessionHandle;
use cad_render_wgpu::gpu_time::GpuTimeConfig;
use cad_render_wgpu::{
    NativeTextureKey, ProbeBackendPolicy, ProbeError, ProbePresentMode, SurfaceProbePresenter,
};
use raw_window_handle::{
    AndroidDisplayHandle, AndroidNdkWindowHandle, RawDisplayHandle, RawWindowHandle,
};

use crate::policy::{self, PresentClass};

thread_local! {
    /// The live presenter: created, used and dropped only on the tick thread.
    static LIVE: RefCell<Option<LiveSurface>> = const { RefCell::new(None) };
    /// The last refusal, keyed by surface creation (reported once, not per tick).
    static REFUSED: RefCell<Refusal> = const { RefCell::new(None) };
}

#[cfg(test)]
mod tests {
    // The source-structure assertions of this file (the JNI symbols and the
    // presenter-before-window drop order) live in `crate::contract`, which is
    // compiled on the development host — this module is `cfg(target_os = "android")`,
    // so tests declared here never run on a gate. The two below are behavioural and
    // need the Android-only presenter/JNI types; they are Android-target tests.
    use super::*;

    #[test]
    fn a_frame_without_a_surface_waits_and_never_presents_a_placeholder() {
        // No JNI callback ran in this test process, so there is no platform
        // surface: the only honest answer is `Wait` (no fabricated frame).
        assert!(matches!(frame(1.0), FrameOutcome::Wait));
        assert!(surface_size().is_none());
        assert!(generation().is_none());
        assert!(bound_generation().is_none());
    }

    #[test]
    fn a_tick_before_any_surface_awaits_instead_of_refusing() {
        assert_eq!(
            ensure_presenter(GpuTimeConfig::disabled()),
            SurfaceStep::Awaiting
        );
    }
}
mod frame;
mod refusal;
pub use frame::frame;
pub(crate) use frame::{next_generation, next_handle, remember_refusal};
pub use refusal::{
    adapter_info, bind_session, bound_generation, ensure_presenter, generation, present_mode,
    release, surface_size, FrameOutcome, SurfaceStep,
};
pub(crate) use refusal::{
    platform_lock, Counters, LiveSurface, PlatformSurface, Refusal, COUNTERS, PLATFORM,
};
