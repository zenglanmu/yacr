//! One CAD frame and its render observation for the Android owner tick.

use std::sync::{Arc, Mutex};

use cad_ui_core::shell::{clear_host_error, note_host_error, HostErrorKind};

use super::{lock, lock_telemetry, RenderTelemetry, Shared, CAD};
use crate::surface::FrameOutcome;

/// Draw/present one CAD frame (tick thread, no shared lock across GPU work).
pub(super) fn present(
    shared: &Arc<Mutex<Shared>>,
    telemetry: &Arc<Mutex<RenderTelemetry>>,
    scale: f64,
    cad_mode: bool,
) {
    let mut presented = false;
    if cad_mode && lock(shared).shell.cad_ready {
        match crate::surface::frame(scale) {
            FrameOutcome::Wait => {}
            FrameOutcome::Presented {
                frame_index,
                timings,
            } => {
                presented = true;
                CAD.with(|cell| {
                    if let Some(session) = cell.borrow().as_ref() {
                        session.note_frame(frame_index);
                    }
                });
                let mut state = lock(shared);
                state.shell.status.frames = frame_index;
                // A good present clears only a previous present error.
                clear_host_error(&mut state.shell, HostErrorKind::Present);
                lock_telemetry(telemetry).last_timings = Some(timings);
            }
            FrameOutcome::Rebuild { reason } => {
                log::warn!("[probe] cad presenter rebuild required: {reason}");
                crate::surface::release();
                let mut state = lock(shared);
                state.shell.cad_ready = false;
                state.shell.cad_bind_failed_generation = None;
                note_host_error(
                    &mut state.shell,
                    HostErrorKind::Present,
                    format!("cad presenter rebuild required: {reason}"),
                );
            }
            FrameOutcome::Failed { class, text } => {
                log::error!(
                    "[probe] cad-present-error class={} text={}",
                    class.as_str(),
                    text
                );
                note_host_error(
                    &mut lock(shared).shell,
                    HostErrorKind::Present,
                    format!("cad present failed: {text}"),
                );
            }
        }
    }
    if presented {
        let actual = CAD.with(|cell| {
            cell.borrow()
                .as_ref()
                .and_then(|session| session.render_session().take_render_stats_observation())
        });
        if let Some(actual) = actual {
            lock_telemetry(telemetry).last_pulled_state = Some(actual.pulled_state);
        }
    }
}
