//! App-side render telemetry for the Android host.
//!
//! These fields name `cad-render-wgpu` types, so they cannot live in
//! `cad-desktop-shell` (that crate is renderer-free). The command layer sees only
//! the narrow [`cad_desktop_shell::state::ShellTelemetry`] seam.
//!
//! # Lock order (frozen)
//!
//! Never lock this mutex and then lock [`super::Shared`] in the same critical
//! section: the only legal order is `Shared` -> `RenderTelemetry`. The
//! `ShellTelemetry` implementation in `super` locks **only** this mutex, which
//! makes the reverse impossible.

use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::Instant;

use cad_render_wgpu::{ProbeStageTimings, PulledState};

/// App-side render telemetry shared with the IPC worker threads.
pub struct RenderTelemetry {
    /// The most recent presented frame's per-stage timings (evidence).
    pub(crate) last_timings: Option<ProbeStageTimings>,
    /// The redraw pump's single-pending flag: the tick clears it.
    pub(crate) wake_pending: Arc<AtomicBool>,
    /// The redraw pump that keeps the single Tauri loop awake.
    pub(crate) redraw_pump: Option<super::pump::RedrawPump>,
    /// Wall-clock time of the last rendered frame (frame-rate throttle).
    pub(crate) last_frame: Option<Instant>,
    /// Wall-clock time of the last periodic status log line.
    pub(crate) last_log: Option<Instant>,
    /// Observable state of the accelerated pulled organisation on the most recent
    /// **actual** render, surfaced through the `ShellTelemetry` seam.
    pub(crate) last_pulled_state: Option<PulledState>,
    /// The presenter generation the layout was last re-validated against.
    pub(crate) last_surface_generation: Option<u64>,
    /// The last logged DOM-rect / platform-surface geometry pair, so a steady
    /// disagreement does not flood `logcat`.
    pub(crate) last_geometry_notice: Option<((u32, u32), (u32, u32))>,
    /// The last refused layout reason code, so a steady invalid rect does not
    /// flood `logcat`.
    pub(crate) last_layout_refusal: Option<u8>,
}

impl RenderTelemetry {
    fn new() -> Self {
        Self {
            last_timings: None,
            wake_pending: Arc::new(AtomicBool::new(false)),
            redraw_pump: None,
            last_frame: None,
            last_log: None,
            last_pulled_state: None,
            last_surface_generation: None,
            last_geometry_notice: None,
            last_layout_refusal: None,
        }
    }
}

/// Create the app-side render telemetry.
pub fn new_render_telemetry() -> Arc<Mutex<RenderTelemetry>> {
    Arc::new(Mutex::new(RenderTelemetry::new()))
}

/// Lock [`RenderTelemetry`], recovering the guard from a poisoned mutex.
///
/// Lock order: never call this before locking [`super::Shared`] in the same
/// critical section.
pub(crate) fn lock_telemetry(
    telemetry: &Arc<Mutex<RenderTelemetry>>,
) -> MutexGuard<'_, RenderTelemetry> {
    telemetry
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}
