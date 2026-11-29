//! Evidence lines and the status flush for the Android owner tick.
//!
//! Default-OFF: the ~1 Hz line is emitted only when the shared evidence gate
//! (`YACR_PROBE_CAD_LOG`, see `cad_desktop_shell::probe_log`) is on, so a normal
//! device run's logcat stays quiet.

use std::sync::{Arc, Mutex};

use cad_ui_core::session::HostProfile;

use super::{lock_telemetry, RenderTelemetry, Shared};

/// Push one status batch with this carrier's profile (no canvas descriptor).
pub(super) fn flush(shared: &Arc<Mutex<Shared>>) {
    let _ = cad_desktop_shell::events::flush_events_current(
        shared,
        &HostProfile::native_below(),
        None::<String>,
    );
}

/// The ~1 Hz evidence line (`adb logcat -s yacr`).
pub(super) fn log_status_line(state: &Shared, timings: Option<cad_render_wgpu::ProbeStageTimings>) {
    if !cad_desktop_shell::probe_log::evidence_log_enabled() {
        return;
    }
    let stages = timings
        .map(|timings| {
            format!(
                "write={} acquire={} configure={} submit={} scope={} present={} total={}",
                timings.write_buffer_us,
                timings.acquire_us,
                timings.configure_us,
                timings.submit_us,
                timings.scope_pop_us,
                timings.present_us,
                timings.total_us
            )
        })
        .unwrap_or_else(|| "none".to_string());
    log::info!(
        "[probe] status backend={:?} adapter={:?} size={}x{} frames={} ticks={} present_mode={:?} \
         stopped={} paused={} cad_ready={} stages_us[{}] error={:?}",
        state.shell.status.backend,
        state.shell.status.adapter,
        state.shell.status.width,
        state.shell.status.height,
        state.shell.status.frames,
        state.shell.ticks,
        state.shell.present_mode,
        state.shell.status.stopped,
        state.shell.paused,
        state.shell.cad_ready,
        stages,
        state.shell.status.error,
    );
}

/// Log one distinct invalid-layout reason. The previous surface metrics stay in
/// force; a session is never created from a rejected rect.
pub(super) fn log_layout_refusal(
    telemetry: &Arc<Mutex<RenderTelemetry>>,
    error: cad_ui_core::layout::LayoutError,
) {
    let code = error as u8;
    {
        let mut telemetry = lock_telemetry(telemetry);
        if telemetry.last_layout_refusal == Some(code) {
            return;
        }
        telemetry.last_layout_refusal = Some(code);
    }
    log::warn!(
        "[probe] layout refused: {error:?}; keeping the previous canvas metrics \
         (no session is created from an invalid rect)"
    );
}

/// Log a DOM-rect / platform-surface disagreement once per distinct geometry.
pub(super) fn log_dom_surface_disagreement(
    telemetry: &Arc<Mutex<RenderTelemetry>>,
    dom_physical: (u32, u32),
    surface: (u32, u32),
) {
    {
        let mut telemetry = lock_telemetry(telemetry);
        if telemetry.last_geometry_notice == Some((dom_physical, surface)) {
            return;
        }
        telemetry.last_geometry_notice = Some((dom_physical, surface));
    }
    log::info!(
        "[probe] geometry dom_physical={}x{} native_surface={}x{} (the native viewport is the \
         surface's own extent; the DOM rect drives input and canvas metrics)",
        dom_physical.0,
        dom_physical.1,
        surface.0,
        surface.1,
    );
}
