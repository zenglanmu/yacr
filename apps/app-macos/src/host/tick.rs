//! One host tick: main-thread bookkeeping, deferred GPU init, React CAD layout,
//! the CAD session bind/commands and the CAD/probe frame paths.
//!
//! Port of `apps/app-windows/src/host/tick.rs`: the flow, the frozen lock order,
//! the admission tables and every `[probe] …` / `cad-present-error …` evidence
//! line are kept identical so the evidence tooling keeps **one** vocabulary
//! across hosts.
//!
//! The shared lock is held only for bookkeeping and queue copies; it is never
//! held across GPU or `CadSession` work.
//!
//! # Platform substitutions (Windows -> macOS)
//!
//! - `crate::win32_surface::*` -> `crate::macos_surface::*`; the item names
//!   (`BridgeState`, `CadPresentClass`, `CadPresentError`,
//!   `size_authority_verdict`) are unchanged.
//! - `MacosCadSurface::ensure_order` re-asserts the CAD child `NSView` **below**
//!   its siblings (`addSubview:positioned:relativeTo:` `.below`) where Windows
//!   repairs the `WS_CHILD`/`HWND_TOP` z-order; both call sites are idempotent
//!   and state the same invariant ("the CAD child is directly below the
//!   container, never above it").
//! - DirectComposition has no macOS counterpart and **no step is dropped here**:
//!   the Windows tick contains no composition commit either, and the macOS
//!   presenter presents straight to the `CAMetalLayer`-backed swapchain.
//! - The child-placement failure status text says `macos CAD child placement
//!   failed` instead of `win32 …`. That string is a host diagnostic (it lands in
//!   `status.error`), not a `[probe]` marker; the typed class marker is byte
//!   identical.
//! - The CAD frame admission table is stated positively ("only `Ready`
//!   presents") because the terminal variant set belongs to
//!   `macos_surface::BridgeState`; the behaviour equals the Windows
//!   `Ready` / `AwaitingMap | Suspended` / `Closing | Failed(_)` split exactly.
//!
//! The phases live in sibling modules (`tick_layout`, `tick_session`,
//! `tick_batch`, `tick_frame`, `tick_support`) so this function stays the
//! readable orchestrator; the call order below is the frozen order.

use std::sync::atomic::Ordering;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use cad_ui_core::shell::frame_interval;

use super::{
    lock, lock_telemetry, release_presenter, tick_batch, tick_frame, tick_layout, tick_session,
    RenderTelemetry, Shared, ANIMATION_STEP, SURFACE,
};

/// One host tick. Runs on the main thread.
pub fn tick(shared: &Arc<Mutex<Shared>>, telemetry: &Arc<Mutex<RenderTelemetry>>) {
    // ---- short critical section: bookkeeping only ----
    let (size, marker) = {
        let mut state = lock(shared);
        // Lock order (frozen): Shared -> RenderTelemetry, never the reverse.
        let mut telemetry = lock_telemetry(telemetry);
        telemetry.wake_pending.store(false, Ordering::SeqCst);

        if state.shell.stopped {
            return;
        }
        if state.shell.stop_requested {
            drop(telemetry);
            drop(state);
            release_presenter();
            let mut state = lock(shared);
            state.shell.stopped = true;
            state.shell.status.stopped = true;
            return;
        }

        let now = Instant::now();
        if let Some(last) = telemetry.last_frame {
            if now.duration_since(last) < frame_interval(state.shell.input_active(now)) {
                return;
            }
        }
        telemetry.last_frame = Some(now);
        state.shell.ticks += 1;

        // Periodic (~1 Hz) status line for evidence. Default-OFF: gated by the
        // shared `YACR_PROBE_CAD_LOG` evidence switch, so a normal session's
        // stderr stays quiet.
        if cad_desktop_shell::probe_log::evidence_log_enabled()
            && telemetry
                .last_log
                .is_none_or(|last| now.duration_since(last) >= Duration::from_secs(1))
        {
            telemetry.last_log = Some(now);
            let stages = telemetry
                .last_timings
                .map(|t| {
                    format!(
                        "write={} acquire={} configure={} submit={} scope={} present={} total={}",
                        t.write_buffer_us,
                        t.acquire_us,
                        t.configure_us,
                        t.submit_us,
                        t.scope_pop_us,
                        t.present_us,
                        t.total_us
                    )
                })
                .unwrap_or_else(|| "none".to_string());
            eprintln!(
                "[probe] status backend={:?} adapter={:?} size={}x{} frames={} ticks={} present_mode={:?} stopped={} marker={:.3} stages_us[{}] error={:?}",
                state.shell.status.backend,
                state.shell.status.adapter,
                state.shell.status.width,
                state.shell.status.height,
                state.shell.status.frames,
                state.shell.ticks,
                state.shell.present_mode,
                state.shell.status.stopped,
                state.shell.input.marker_offset(),
                stages,
                state.shell.status.error,
            );
            // Sibling 1 Hz evidence line: did real CAD rendering happen at all,
            // and is a stale retained texture being re-presented? `frames_rendered`
            // is the engine's own counter, so `frames>` (present attempts) with a
            // flat `frames_rendered` is the "re-present only" signature.
            //
            // The two revisions settle the remaining ambiguity:
            //   rendered_rev  = scene revision baked into the retained texture
            //                   (`None` until a complete render has been presented)
            //   committed_rev = scene revision the GPU has committed (latest)
            // `committed_rev > rendered_rev` with `dirty=false` = the dirty/commit
            // bookkeeping never re-armed a render; `committed_rev == rendered_rev`
            // with a render executing = the pixels are a rasterization/clip issue
            // (a different investigation).
            let (batches, instances, pulled) = telemetry
                .last_actual_render
                .as_ref()
                .map(|actual| {
                    (
                        actual.instanced_batches,
                        actual.instanced_draws,
                        actual.pulled.to_string(),
                    )
                })
                .unwrap_or((0, 0, "-".to_string()));
            let counters = telemetry.last_session_counters.as_ref();
            eprintln!(
                "[probe] actual-render batches={} instances={} pulled={} frames_rendered={} dirty={} rendered_rev={:?} committed_rev={:?}",
                batches,
                instances,
                pulled,
                counters.map(|c| c.frames_rendered).unwrap_or(0),
                counters.map(|c| c.dirty).unwrap_or(false),
                counters.and_then(|c| c.rendered_revision),
                counters.and_then(|c| c.committed_revision),
            );
        }

        let Some(window) = state.window.clone() else {
            return;
        };
        let minimized = window.is_minimized().unwrap_or(false);
        let size = window
            .inner_size()
            .unwrap_or(tauri::PhysicalSize::new(0, 0));

        if minimized || size.width == 0 || size.height == 0 {
            // Zero/occluded surface: pause instead of reconfiguring to zero.
            if !state.shell.paused {
                eprintln!(
                    "[probe] paused (minimized={minimized}) size={}x{}",
                    size.width, size.height
                );
                state.shell.paused = true;
            }
            state.shell.status.width = size.width;
            state.shell.status.height = size.height;
            return;
        }
        if state.shell.paused {
            eprintln!("[probe] resumed size={}x{}", size.width, size.height);
            state.shell.paused = false;
        }
        // Report the live size even when no GPU presenter is active.
        state.shell.status.width = size.width;
        state.shell.status.height = size.height;

        // Input wins over the fixed animation on the frame it arrives.
        let marker = if state.shell.input.take_dirty() {
            state.shell.input.marker_offset()
        } else {
            state.shell.input.advance_animation(ANIMATION_STEP);
            state.shell.input.marker_offset()
        };
        (size, marker)
    };

    // ---- window scale, z-order re-assertion (main thread, no shared lock) ----
    let scale = lock(shared)
        .window
        .as_ref()
        .and_then(|window| window.scale_factor().ok())
        .unwrap_or(1.0)
        .max(0.1);
    // The DOM/CSS viewport is the window client area at the current scale: the
    // child webview fills it (`.auto_resize()`), so it is the reference bounds
    // the LayoutTracker validates the React CAD rect against.
    let container_bounds = (
        (f64::from(size.width) / scale) as f32,
        (f64::from(size.height) / scale) as f32,
    );
    SURFACE.with(|cell| {
        if let Some(surface) = cell.borrow_mut().as_mut() {
            // Idempotent: the WKWebView may re-order its siblings on show,
            // theme or backing-scale changes; the CAD child view must stay
            // below the container (it never receives input).
            surface.ensure_order();
        }
    });

    // ---- deferred GPU init (main thread, no shared lock held) ----
    if tick_session::deferred_gpu_init(shared) {
        return;
    }

    // ---- React CAD layout -> native child placement ----
    tick_layout::place_child(shared, telemetry, size, container_bounds, scale);

    // ---- CAD session: lazy creation once the DOM rect is confirmed ----
    let cad_mode = lock(shared).shell.cad_mode;
    tick_session::ensure_session(shared, cad_mode, scale);

    // ---- OS "open with" paths queued before the session/file slot ----
    //
    // macOS may deliver `RunEvent::Opened` during launch, before the session
    // exists, and a second open while a load is running is `Busy`. The host
    // queues those paths (bounded, ordered) instead of dropping the user's file;
    // draining every tick picks them up as soon as the slot frees.
    if cad_mode {
        super::open_event::drain();
    }

    // ---- CAD session bind (main thread): only a successful bind marks ready ----
    tick_session::bind(shared, cad_mode);

    // ---- CAD commands + ordered inputs, then the vendor lane ----
    tick_batch::drive(shared, cad_mode);

    let surface_size = SURFACE.with(|cell| cell.borrow().as_ref().and_then(|s| s.surface_size()));

    if cad_mode {
        // ---- CAD frame (main thread, no shared lock held across GPU work) ----
        tick_frame::present(shared, telemetry, scale);
    } else {
        // ---- probe frame (marker path; `--probe` mode only) ----
        tick_frame::probe(shared, telemetry, size, marker, surface_size);
    }
}
