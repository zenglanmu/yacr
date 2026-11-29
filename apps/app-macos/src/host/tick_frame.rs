//! The CAD/probe frame paths of one host tick.

use std::sync::{Arc, Mutex};

use cad_ui_core::shell::{clear_host_error, note_host_error, HostErrorKind};

use super::tick_support::log_present_error;
use super::{lock, lock_telemetry, RenderTelemetry, Shared, CAD, SURFACE};
use crate::macos_surface::{BridgeState, CadPresentClass, CadPresentError};

/// Draw/present one CAD frame (main thread, no shared lock across GPU work).
pub(super) fn present(
    shared: &Arc<Mutex<Shared>>,
    telemetry: &Arc<Mutex<RenderTelemetry>>,
    scale: f64,
) {
    let (logical, rect_scale) = {
        let rect = lock(shared).shell.input.last_rect();
        (
            rect.map(|rect| [f64::from(rect.width), f64::from(rect.height)])
                .unwrap_or([0.0, 0.0]),
            scale,
        )
    };
    let frame_result: Option<
        Result<Option<(u64, cad_render_wgpu::ProbeStageTimings)>, CadPresentError>,
    > = CAD.with(|cell| {
        let borrowed = cell.borrow();
        let session = borrowed.as_ref()?;
        Some(SURFACE.with(|bridge| {
            let mut slot = bridge.borrow_mut();
            let Some(surface) = slot.as_mut() else {
                return Ok(None);
            };
            // Explicit lifecycle admission: only a `Ready` surface presents.
            // Waiting states (`AwaitingMap`, `Suspended`) produce no present
            // attempt and no error; a terminal state (`Closing`, or the
            // surface's own failure state) is never presented on and keeps
            // its diagnostic. Stated as a positive allowlist because the
            // terminal variant set belongs to `macos_surface::BridgeState`.
            if !matches!(surface.state(), BridgeState::Ready) {
                return Ok(None);
            }
            let (width, height) = surface.desired_size();
            if width == 0 || height == 0 {
                return Ok(None);
            }
            // Idempotent backstop: `apply_layout` already reconfigured the
            // swapchain in the same tick, so this is a no-op unless a layout
            // never reached the surface. Either way the surface must be at
            // the authority size before a frame is drawn into it.
            surface.resize_to(width, height)?;
            if let Some(applied) = surface.surface_size() {
                if applied != (width, height) {
                    return Err(CadPresentError::new(
                        CadPresentClass::SurfaceReconfigure,
                        format!(
                            "surface did not take the authority size {width}x{height} (still {}x{})",
                            applied.0, applied.1
                        ),
                    ));
                }
            }
            match surface.frame_cad(logical, rect_scale) {
                Ok(Some(stats)) => {
                    session.note_frame(stats.frame_index);
                    Ok(Some((stats.frame_index, stats.timings)))
                }
                // No new frame and no reusable retained frame: explicit
                // waiting; no blank/fake grid is presented.
                Ok(None) => Ok(None),
                Err(error) => Err(error),
            }
        }))
    });
    let (backend, adapter) = SURFACE.with(|cell| {
        let borrowed = cell.borrow();
        borrowed
            .as_ref()
            .and_then(|surface| surface.adapter())
            .map(|info| (Some(info.backend.clone()), Some(info.name.clone())))
            .unwrap_or((None, None))
    });
    match &frame_result {
        Some(Ok(Some((frames, timings)))) => {
            // A good present clears the marker latch so a later recurrence
            // is reported again.
            lock_telemetry(telemetry).last_present_error_text = None;
            let mut state = lock(shared);
            state.shell.status.frames = *frames;
            state.shell.status.error = None;
            // A good present clears only a previous present error (never a
            // bind error, and never the CadSession business error).
            clear_host_error(&mut state.shell, HostErrorKind::Present);
            // The native presenter's real CAD stage timings make the periodic
            // `status … stages_us[…]` line meaningful in CAD mode.
            lock_telemetry(telemetry).last_timings = Some(*timings);
        }
        // Explicit waiting: no present happened, so nothing is cleared.
        Some(Ok(None)) => {}
        Some(Err(error)) => {
            // Evidence-first: a stable marker BEFORE the status note, with a
            // class derived from the typed ProbeError/RenderError
            // discriminants (never from the text), so a run can group the
            // failure mechanically and a sticky error is self-describing.
            log_present_error(telemetry, error);
            let mut state = lock(shared);
            note_host_error(
                &mut state.shell,
                HostErrorKind::Present,
                format!("cad present failed: {error}"),
            );
        }
        None => {}
    }
    // Observable state of the accelerated pulled organisation (evidence for
    // `cad_status`); consumed once per real renderer invocation only.
    let actual = CAD.with(|cell| {
        cell.borrow()
            .as_ref()
            .and_then(|session| session.render_session().take_render_stats_observation())
    });
    if let Some(actual) = actual {
        // Per-render marker: emitted only when the renderer really executed
        // (a retained re-present never produces an observation), so a frozen
        // `frames_rendered` is directly comparable to these lines. `rev` is
        // the scene revision committed at render time, `size` the render
        // target (the size authority), `batches`/`instances` what was drawn.
        let render_size = SURFACE.with(|cell| {
            cell.borrow()
                .as_ref()
                .map(|surface| surface.desired_size())
                .unwrap_or((0, 0))
        });
        eprintln!(
            "[probe] render-exec rev={:?} size={}x{} batches={} instances={}",
            actual.applied_revision,
            render_size.0,
            render_size.1,
            actual.instanced_batches,
            actual.instanced_draws,
        );
        let mut telemetry = lock_telemetry(telemetry);
        telemetry.last_pulled_state = Some(actual.pulled_state.clone());
        // Kept for the 1 Hz `[probe] actual-render` line: what the renderer
        // really drew (never replayed — the observation is taken once).
        telemetry.last_actual_render = Some(crate::host::ActualRenderSnapshot {
            instanced_batches: actual.instanced_batches,
            instanced_draws: actual.instanced_draws,
            pulled: actual.pulled_state,
        });
    }
    // Session counters sampled every CAD tick (cheap bookkeeping reads, no
    // render): they show a stalled engine (frames_rendered flat) even while a
    // stale retained texture is re-presented, and they separate the retained
    // texture's revision (`rendered_rev`) from the scene's latest commit.
    let counters = CAD.with(|cell| {
        cell.borrow().as_ref().map(|session| {
            let render = session.render_session();
            crate::host::SessionCounters {
                frames_rendered: render.frames_rendered(),
                dirty: render.cad_frame_dirty(),
                rendered_revision: render.rendered_revision(),
                committed_revision: render.committed_revision(),
            }
        })
    });
    if let Some(counters) = counters {
        lock_telemetry(telemetry).last_session_counters = Some(counters);
    }
    let snapshot = CAD.with(|cell| {
        cell.borrow()
            .as_ref()
            .map(|session| session.snapshot(backend, adapter, 0))
    });
    // The settings snapshot, the runtime `ALIASEDIT` rows and the reflected
    // plugin-API snapshot are owner-thread mirrors for the IPC reads (the
    // command gate admits user aliases from them).
    let settings = CAD.with(|c| c.borrow().as_ref().map(|session| session.owner_mirror()));
    // `None` = no session yet (`cad_waiting`); a snapshot with no document is
    // `Some(..)` and answers `{"document": null}`.
    let api_snapshot =
        CAD.with(|cell| cell.borrow().as_ref().map(|session| session.api_snapshot()));
    {
        let mut state = lock(shared);
        if let Some(snapshot) = &snapshot {
            state.shell.cad_status = Some(snapshot.clone());
        }
        if let Some((settings, command_aliases)) = settings {
            state.cad_settings = Some(settings);
            state.shell.command_aliases = command_aliases;
        }
        state.cad_api_snapshot = api_snapshot;
    }
    // One cad-event flush per owner tick, outside the `Some(snapshot)` arm:
    // the lazy-session window and a creation failure have no snapshot but
    // still owe the chrome the same `cad_status` payload. This carrier has no
    // `canvasSession`.
    let _ = cad_desktop_shell::events::flush_events_current(
        shared,
        &cad_ui_core::session::HostProfile::native_below(),
        None::<String>,
    );
    // The layer panel's own mirror (see `super::layers`).
    super::layers::mirror(shared);
    // The Font Manager's own mirror (see `super::fonts`).
    super::fonts::mirror(shared);
}

/// Present the probe marker frame (`--probe` mode only, no CAD session).
pub(super) fn probe(
    shared: &Arc<Mutex<Shared>>,
    telemetry: &Arc<Mutex<RenderTelemetry>>,
    size: tauri::PhysicalSize<u32>,
    marker: f32,
    surface_size: Option<(u32, u32)>,
) {
    let outcome = SURFACE.with(|cell| {
        let mut slot = cell.borrow_mut();
        let surface = slot.as_mut()?;
        if surface.failure().is_some() {
            return None;
        }
        let (width, height) = surface.desired_size();
        if width == 0 || height == 0 {
            return None;
        }
        if let Err(error) = surface.resize_to(width, height) {
            // The marker path has no present-error class vocabulary; the
            // text still surfaces the reconfigure failure verbatim.
            return Some(Err(error.text));
        }
        surface.frame(marker)
    });
    if let Some(outcome) = outcome {
        let mut state = lock(shared);
        match outcome {
            Ok((frames, timings)) => {
                state.shell.status.frames = frames;
                // Report the actual child-surface size when the surface
                // exists, otherwise the window size (top-level).
                if let Some((width, height)) = surface_size {
                    state.shell.status.width = width;
                    state.shell.status.height = height;
                } else {
                    state.shell.status.width = size.width;
                    state.shell.status.height = size.height;
                }
                lock_telemetry(telemetry).last_timings = Some(timings);
                state.shell.status.error = None;
            }
            Err(error) => {
                state.shell.status.error = Some(error);
            }
        }
    }
    // Probe mode has no CAD session, but the host still owns the popup state
    // `cad_status` reports: flush the same projection so an open modal is not
    // stranded behind the push channel.
    let _ = cad_desktop_shell::events::flush_events_current(
        shared,
        &cad_ui_core::session::HostProfile::native_below(),
        None::<String>,
    );
}
