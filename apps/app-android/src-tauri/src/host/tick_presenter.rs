//! Presenter-ready bookkeeping against the live platform surface.

use std::sync::{Arc, Mutex};

use super::{lock, lock_telemetry, RenderTelemetry, Shared};

/// Record the live presenter extent/adapters and re-validate the layout when the
/// presenter generation changed.
pub(super) fn apply_ready(
    shared: &Arc<Mutex<Shared>>,
    telemetry: &Arc<Mutex<RenderTelemetry>>,
    width: u32,
    height: u32,
    generation: u64,
) {
    {
        let mut state = lock(shared);
        if state.shell.paused {
            log::info!("[probe] resumed {width}x{height} (presenter generation {generation})");
            state.shell.paused = false;
        }
        state.shell.status.width = width;
        state.shell.status.height = height;
        if let Some((backend, adapter)) = crate::surface::adapter_info() {
            state.shell.status.backend = Some(backend);
            state.shell.status.adapter = Some(adapter);
        }
        if let Some(mode) = crate::surface::present_mode() {
            state.shell.present_mode = Some(mode);
        }
    }
    let new_generation = {
        let mut telemetry = lock_telemetry(telemetry);
        let changed = telemetry.last_surface_generation != Some(generation);
        telemetry.last_surface_generation = Some(generation);
        changed
    };
    if new_generation {
        // A new GPU generation: keep the DOM input sequence monotonic and
        // re-validate the cached CAD rect against the current geometry.
        let mut state = lock(shared);
        state.layout.note_generation();
        state.layout_revalidate = true;
    }
}
