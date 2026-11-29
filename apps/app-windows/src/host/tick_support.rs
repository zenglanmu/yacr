//! Evidence helpers shared by the host-tick phases.
//!
//! Kept separate from the orchestrator so the layout and frame phases emit the
//! identical classed present-failure marker.

use std::sync::{Arc, Mutex};

use crate::win32_surface::CadPresentError;

use super::{lock_telemetry, RenderTelemetry};

/// Emit the stable, classed present-failure marker (deduplicated).
///
/// One place, so every present failure — layout/placement, reconfigure,
/// composition, render, present — produces the identical greppable line, and the
/// class always comes from the typed [`CadPresentClass`](crate::win32_surface::CadPresentClass)
/// mapping (never free-text guessing). A failure that repeats on every tick is
/// printed **once** (the text is remembered until the next successful present
/// clears it), so a persistent defect does not flood the evidence log.
pub(super) fn log_present_error(telemetry: &Arc<Mutex<RenderTelemetry>>, error: &CadPresentError) {
    let text = error.marker_text();
    {
        let mut state = lock_telemetry(telemetry);
        if state.last_present_error_text.as_deref() == Some(text.as_str()) {
            return;
        }
        state.last_present_error_text = Some(text.clone());
    }
    eprintln!(
        "[probe] cad-present-error class={} text={}",
        error.class.as_str(),
        text
    );
}
