//! One owner tick of the Android `native-below` carrier.
//!
//! Mirrors the native path of `apps/app-linux/src/host/tick.rs` /
//! `apps/app-macos/src/host/tick.rs` with the platform substitutions this carrier
//! needs, and nothing else:
//!
//! 1. main-thread bookkeeping (stop request, ~60 fps throttle, 1 Hz evidence line);
//! 2. ensure the presenter for the live platform surface ([`crate::surface`]);
//! 3. feed the surface source from the platform surface extent and compare it with
//!    the accepted `probe_input` layout (one is the pixel authority, the other the
//!    layout signal; a disagreement is logged, never silently rescaled);
//! 4. lazily create the native [`CadSession`], attach it to the presenter's device
//!    and drain the shell queues into it;
//! 5. one `CadSession::tick`;
//! 6. draw/present one CAD frame (or explicitly wait);
//! 7. mirror the status/settings/layers/fonts into [`Shared`] and push one event batch
//!    with the shared `native-below` profile.
//!
//! # Honest limits of v1
//!
//! * **Documents arrive through the platform picker, never `--open`.** There is
//!   no `--open` argument and no fixture funnel, so the session is created with
//!   `HostOptions.drawing = None`: it starts from the **shared host core's
//!   built-in starting document** (`HostCore::new` always builds it; every
//!   desktop host launched without `--open` shows the same one). After startup,
//!   `OPEN` and an external VIEW intent are served by the SAF picker
//!   ([`crate::platform::AndroidFiles`] + [`crate::saf`]); those bytes come from
//!   a real user choice, and Kotlin holds no document state. `canOpen` is
//!   advertised because that funnel exists; `NEW`/`PLOT` remain explicitly
//!   unsupported. Creating a session without a document is not an available API;
//!   if a no-document-at-all carrier is required, that is a `cad-host` change,
//!   not something this host may fake.
//! * **Popups are in-DOM overlays.** The host registers a real
//!   `ShellPopupHost` ([`crate::popup`]) that marshals the shared lifecycle onto
//!   this thread and derives the `textEdit` payload from the live session, so
//!   Options/About/text-edit work here with the same modal gate as the desktop.
//! * **Preferences persist in the app's private `filesDir`** once the
//!   `nativeAssetsReady` handshake has announced it (`config.json` /
//!   `preference.json`, atomic replace). Before that handshake the store keeps the
//!   honest non-persistent behaviour; no path is invented.
//! * **No probe marker path.** `YACR_PROBE_ONLY` disables CAD entirely (the same
//!   "CAD is disabled" status as the desktop hosts) and presents nothing; the
//!   desktop grid marker is not a product path and is not ported.
//! * **Pixels are the `SurfaceView`'s; the CAD rect lives inside it.** The Kotlin
//!   lane inserts a `MATCH_PARENT` `SurfaceView` behind the WebView, so the native
//!   surface is the full window and its extent is the only size an Android Vulkan
//!   swapchain may take (the spec requires `imageExtent == currentExtent`). The
//!   render target therefore stays `surface / scale`; the **visible CAD rect**
//!   comes from the accepted React `.native-input` rect and crosses the contract
//!   as `SurfaceMetrics { origin, logical }`. Fit/zoom use the rect, and the
//!   engine places the orthographic camera centre on the rect centre
//!   (`crates/cad-engine/src/render/camera.rs::place_canvas_camera2d`), so a
//!   fitted drawing no longer sits under the chrome and text keeps the desktop
//!   size. The layout diagnostic still logs a DOM/surface size disagreement;
//!   converting a disagreement into a stretch is never an option (the renderer
//!   refuses a mismatched texture, and a stretch would distort the image).
//! * **Input is partition-local and must be moved exactly once.** The chrome
//!   reports pointer and wheel positions relative to the `.native-input` rect,
//!   while the canvas rect keeps its origin in the canvas metrics. The input drain
//!   adds the rect origin before the session sees the event ([`crate::input`]),
//!   and `ViewMetrics` subtracts it again when mapping to world
//!   (`CanvasMetrics.origin`). A pick, hover, crosshair or wheel-zoom anchor
//!   therefore lands under the drawn geometry. `resize` (the rect itself) and the
//!   coordinate-free kinds pass through unchanged — never rescaled, and never
//!   "fixed" with `safe_insets` (the rect origin is not a safe-area inset).
//! * **3D placement remains partial.** Perspective renders are not translated
//!   here: off-axis projection or a renderer viewport would be required. 2D is
//!   exact; a 3D view on this carrier is an explicit, documented gap rather than a
//!   silently offset camera (see `docs/compatibility.md`).
//!
//! # Pause / resume
//!
//! `surfaceDestroyed` releases the presenter (see [`crate::surface`]); this tick
//! then reports `paused` and presents nothing. A new `surfaceCreated` produces a new
//! generation, the next tick rebuilds the presenter and re-attaches the **same**
//! session, so the drawing survives a rotation or a background/foreground cycle.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use cad_engine::render::{BackendPreference, RenderSessionHandle};
use cad_host::HostPlatform;
use cad_platform::HostCapabilities;
use cad_ui_core::session::CadSession;
use cad_ui_core::shell::{frame_interval, note_host_error, HostErrorKind};
use cad_ui_core::unsupported_status;

use crate::policy;
use crate::surface::SurfaceStep;

use super::{
    lock, lock_telemetry, tick_assets, tick_commands, tick_evidence, tick_frame, tick_presenter,
    tick_session, tick_status, RenderTelemetry, Shared, CAD, CAD_ENV,
};

/// One owner tick. Runs on the Tauri/tao loop thread (not the Android UI thread).
pub fn tick(shared: &Arc<Mutex<Shared>>, telemetry: &Arc<Mutex<RenderTelemetry>>) {
    // ---- short critical section: bookkeeping only ----
    let scale = {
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
            crate::surface::release();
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

        if telemetry
            .last_log
            .is_none_or(|last| now.duration_since(last) >= Duration::from_secs(1))
        {
            telemetry.last_log = Some(now);
            tick_evidence::log_status_line(&state, telemetry.last_timings);
        }

        let window_scale = state
            .window
            .as_ref()
            .and_then(|window| window.scale_factor().ok())
            .unwrap_or(1.0);
        // The chrome measured every wire position with `devicePixelRatio`, so that
        // ratio — not `tao`'s separately-reported density — is the physical/logical
        // scale the camera and input must share. A disagreement here scales the
        // whole input space and puts a pinch anchor away from the fingers.
        let dom_dpr = state.shell.input.last_rect().map(|rect| rect.dpr);
        let scale = crate::input::canvas_scale(window_scale, dom_dpr);
        static SCALE_LOGGED: AtomicBool = AtomicBool::new(false);
        if dom_dpr.is_some() && !SCALE_LOGGED.swap(true, Ordering::Relaxed) {
            log::info!(
                "[probe] canvas scale: window.scale_factor={window_scale:.4} \
                 webview.dpr={dom_dpr:?} using={scale:.4}"
            );
        }
        scale
    };

    if !lock(shared).shell.cad_mode {
        // Evidence-only `YACR_PROBE_ONLY`: CAD is off, nothing is presented, and the
        // shared "CAD is disabled" snapshot is pushed so the chrome can show it.
        tick_evidence::flush(shared);
        return;
    }

    // ---- presenter for the live platform surface (create / rebuild / resize) ----
    let gpu_time = cad_render_wgpu::gpu_time::GpuTimeConfig {
        enabled: std::env::var_os("YACR_PROBE_GPU_TIME").is_some(),
    };
    let (width, height, generation) = match crate::surface::ensure_presenter(gpu_time) {
        SurfaceStep::Ready {
            width,
            height,
            generation,
        } => (width, height, generation),
        SurfaceStep::Awaiting => {
            let paused = {
                let mut state = lock(shared);
                let was = state.shell.paused;
                state.shell.paused = true;
                // A hidden surface is not an error: keep any real session error.
                was
            };
            if !paused {
                log::info!("[probe] paused: no native surface (surfaceMode=native-below)");
            }
            tick_evidence::flush(shared);
            return;
        }
        SurfaceStep::Refused { reason } => {
            let mut state = lock(shared);
            state.shell.paused = true;
            // The refusal is a present-side host error, not only a `ProbeStatus`
            // field: `cad_status.error` is what the chrome can say out loud about
            // an area that is dark, so it must carry the exact refusal text. The
            // stable marker line itself was logged once by `surface` when the
            // refusal was created (a software adapter, or no Vulkan presenter).
            let text = format!("native surface refused: {reason}");
            state.shell.status.error = Some(text.clone());
            note_host_error(&mut state.shell, HostErrorKind::Present, text);
            // Before the first snapshot there is no `cad_status` for the shared
            // projection to fold the host error into, and a refusal returns before the
            // session is ever created — so on a software/absent Vulkan adapter the
            // chrome would read `cad_status.error = null` forever. Publish the
            // explicit unsupported status (no error of its own: the host error above
            // provides the text exactly once) so the refusal is readable.
            if state.shell.cad_status.is_none() {
                state.shell.cad_status = Some(unsupported_status(None));
            }
            drop(state);
            tick_evidence::flush(shared);
            return;
        }
    };

    tick_presenter::apply_ready(shared, telemetry, width, height, generation);

    // ---- surface source: the platform surface is the pixel authority ----
    //
    // The Vulkan swapchain extent must equal the native window, so the render
    // target stays the whole surface. The **visible** CAD area, however, is the
    // React `.native-input` rect: the chrome (app bar, command bar) is layered
    // over the surface. The surface contract therefore reports the rect's
    // logical size **and its origin**, so fit/zoom frame the visible region and
    // the renderer centres the camera there instead of under the chrome. Input
    // does not follow for free: the chrome reports positions relative to its
    // rect, so the input drain below adds that rect's origin before the batched
    // `session.handle_inputs` (see `crate::input`); the canvas origin then
    // subtracts exactly once in `ViewMetrics`.
    //
    // A rect that does not fit the current surface is refused here (no silent
    // rescue): the previous metrics stay in force and no session is created
    // from an invalid layout.
    let window_logical = [f64::from(width) / scale, f64::from(height) / scale];
    let dom_rect = lock(shared).shell.input.last_rect();
    let metrics = dom_rect.and_then(|rect| {
        let physical = cad_ui_core::layout::physical_content_size(&rect, scale);
        if physical != (width, height) {
            // One line per geometry change, deduplicated: never per tick.
            tick_evidence::log_dom_surface_disagreement(telemetry, physical, (width, height));
        }
        match cad_ui_core::layout::window_surface_metrics(&rect, window_logical, scale) {
            Ok(metrics) => Some(metrics),
            Err(error) => {
                tick_evidence::log_layout_refusal(telemetry, error);
                None
            }
        }
    });
    if let Some(metrics) = metrics {
        CAD_ENV.with(|cell| {
            if let Some(env) = cell.borrow().as_ref() {
                env.surface.set_metrics(metrics);
            }
        });
    }

    // ---- recovery store: install as soon as `filesDir` is announced ----
    //
    // `nativeAssetsReady` is posted from the Android UI thread and may land after
    // this session was built. Its `HostOptions` are fixed once built, but the
    // persistence slot is a carrier-owned setter, so a late announcement still
    // installs the store exactly once. No announcement = no durable private
    // location: nothing is installed and the host writes no snapshot.
    CAD.with(|cell| {
        if let Some(session) = cell.borrow().as_ref() {
            install_recovery_store(session);
        }
    });

    // ---- refresh the announced assets while no session exists yet ----
    tick_assets::refresh_option_dirs();

    // ---- CAD session: lazy creation (the owner thread owns the document) ----
    let cad_mode = lock(shared).shell.cad_mode;
    if cad_mode && metrics.is_some() && CAD.with(|cell| cell.borrow().is_none()) {
        let created = CAD_ENV.with(|cell| {
            let env = cell.borrow();
            let env = env.as_ref()?;
            // The surface must report before `CadSession::new`: the open funnel
            // validates canvas metrics against it.
            env.surface.set_metrics(metrics?);
            let platform = HostPlatform {
                files: env.files.clone(),
                config_store: env.config.clone(),
                surface: std::rc::Rc::new(env.surface.clone()),
                // The desktop resource strategy reads `HostOptions.fonts_dir` /
                // `images_dir`, which point at the directories the Kotlin lane
                // extracted and announced (`nativeAssetsReady`). A resource that
                // cannot be resolved is reported by the session, never dropped
                // silently.
                resources: std::rc::Rc::new(cad_host::DesktopResources),
                capabilities: HostCapabilities {
                    open: policy::CAN_OPEN,
                    new: policy::CAN_NEW,
                    save: policy::CAN_SAVE,
                    plot: policy::CAN_PLOT,
                    import_worker: policy::IMPORT_WORKER,
                },
            };
            Some(CadSession::new(
                env.options.clone(),
                platform,
                RenderSessionHandle::new(BackendPreference::WebGpu),
            ))
        });
        match created {
            Some(Ok(session)) => {
                // The native document format (ADR-0037/ADR-0041). `cad-store-zip`
                // may only be linked by a carrier app
                // (`scripts/check-architecture.py`), so the shared layers see it
                // exclusively through `cad_platform::DocumentArchive`. Without this
                // line every `.ymodel` open/save refuses with
                // `unsupported-runtime: ymodel`, and since `SAVE` writes only
                // `.ymodel` the carrier could not save anything at all.
                session.set_document_archive(Some(crate::ymodel_archive::ZipArchive::new()
                    as std::sync::Arc<dyn cad_platform::DocumentArchive>));
                // ADR-0061 P-MESH-1a/1b: the mesh modeler is carrier
                // composition exactly like the archive. The shared layers never
                // link the kernel, so without this line every mesh
                // boolean/repair refuses with `unsupported-runtime:
                // mesh-modeler` instead of silently approximating.
                session.set_mesh_modeler(Some(std::sync::Arc::new(
                    cad_kernel_manifold::ManifoldMeshModeler::new(),
                )));
                // The recovery snapshot (ADR-0037 D12): the same archive encoder,
                // written to `filesDir/recovery` while the document is dirty. The
                // directory is derived from the `nativeAssetsReady` handshake, which
                // may land after this first tick; `install_recovery_store` below
                // installs it as soon as the announcement is known.
                install_recovery_store(&session);
                // The Options dialog's GPU budget is a renderer policy: install
                // the configured percentage before the first device attach (the
                // engine re-applies it on every re-attach).
                let percent = session.settings().gpu_budget_percent;
                if let Ok(percent) = u8::try_from(percent) {
                    session.render_session().set_gpu_budget_percent(percent);
                }
                CAD.with(|cell| *cell.borrow_mut() = Some(session));
                log::info!("[probe] cad session created (native document owner)");
            }
            Some(Err(error)) => {
                let text = format!("{error:?}");
                log::error!("[probe] cad session creation FAILED: {text}");
                // A CadSession-level (core/open) failure lives in the snapshot,
                // never in the host transient error.
                lock(shared).shell.cad_status = Some(unsupported_status(Some(text)));
            }
            None => {}
        }
    }

    // ---- bind the render session to this presenter generation (once) ----
    tick_session::bind(shared, cad_mode, generation);

    // ---- queued commands + ordered inputs (batches copied, lock released) ----
    if cad_mode {
        // The `.native-input` partition origin (CSS px) of the accepted layout
        // rect. Positions from the chrome are relative to that rect while the
        // canvas is the whole window, so the drain moves them by this origin. No
        // rect yet means no session either (creation is gated on `dom_rect`), and
        // a zero origin is then the honest identity.
        let partition_origin = dom_rect.map(|rect| (rect.x, rect.y)).unwrap_or((0.0, 0.0));
        tick_commands::apply_batch(shared, partition_origin);
    }
    // Vendor input (records for an import, semantics for a `.ymodel`), settled
    // snapshot/semantics application, and the real `documentReady` state
    // (ADR-0030 D9). Display-only: no `cad-db` write.
    CAD.with(|cell| {
        if let Some(session) = cell.borrow().as_ref() {
            cad_desktop_shell::vendor::tick(shared, session);
        }
    });

    // ---- one CAD frame (tick thread, no shared lock held across GPU work) ----
    tick_frame::present(shared, telemetry, scale, cad_mode);

    // ---- status mirror + one event batch (the exact `cad_status` payload) ----
    let (backend, adapter) = crate::surface::adapter_info()
        .map(|(backend, adapter)| (Some(backend), Some(adapter)))
        .unwrap_or((None, None));
    let mut snapshot = CAD.with(|cell| {
        cell.borrow()
            .as_ref()
            .map(|session| session.snapshot(backend, adapter, 0))
    });
    // The one free-text notice channel the chrome renders: `cad_status.error`
    // (the same channel `cad_ui_core::session::diagnostics` uses for
    // `recovery.available`). A completed overwrite on SAF could not keep a
    // previous copy (no atomic replace, and the provider refused the sibling
    // `.bak`), so the carrier publishes the `save.no_backup` key it was told to
    // publish. It never replaces a real session error, and the latch is retired by
    // the next admitted command / delivered document.
    if let Some(snapshot) = snapshot.as_mut() {
        if snapshot.error.is_none() && crate::platform::save_without_backup_notice() {
            snapshot.error = Some(crate::platform::SAVE_NO_BACKUP_STATUS.to_string());
        }
    }
    tick_status::publish(shared, snapshot);
    // The flush is outside the `Some(snapshot)` arm: the lazy-session window and a
    // creation failure have no snapshot but still owe the chrome the same status.
    // This carrier has no wasm `canvasSession`.
    tick_evidence::flush(shared);
}

/// Install the recovery-snapshot store once `filesDir` is known.
///
/// The `nativeAssetsReady` handshake may land after the session's first tick, so
/// this is called on every pass until it succeeds once. A refusal is impossible
/// here: the store only records a future directory, and the first snapshot creates
/// it. No announcement means no durable private location, so nothing is installed
/// and the host writes no snapshot (it never invents a path, ADR-0037 D12).
fn install_recovery_store(session: &CadSession) {
    static INSTALLED: AtomicBool = AtomicBool::new(false);
    if INSTALLED.load(Ordering::SeqCst) {
        return;
    }
    let Some(dir) = crate::platform::recovery_dir() else {
        return;
    };
    session.set_persistence(Some(crate::recovery_store::FsRecoveryStore::new(dir)
        as std::sync::Arc<dyn cad_platform::Persistence>));
    INSTALLED.store(true, Ordering::SeqCst);
    log::info!("[probe] recovery snapshots: filesDir/recovery installed");
}

#[cfg(test)]
mod tests {
    use super::*;

    // The source-structure assertions of this file live in `crate::contract`, which
    // is compiled on the development host (this module is `cfg(target_os =
    // "android")`, so tests here would never run on a gate).

    #[test]
    fn a_cad_disabled_tick_reports_the_shared_unsupported_status() {
        // Android-target only: `unsupported_status` comes from `cad-ui-core`, an
        // Android-only dependency of this crate. The shape is also pinned by
        // `cad-ui-core`'s own tests and the `cad-desktop-shell` wire goldens.
        //
        // `YACR_PROBE_ONLY` (cad_mode = false) has no session; the status the chrome
        // receives is `unsupported_status` with no document and no capabilities.
        let status = unsupported_status(None);
        assert!(status.document_label.is_none());
        assert!(status.entity_count.is_none());
        assert!(!status.can_open && !status.can_new && !status.can_save && !status.can_plot);
        assert!(status.camera.is_none());
    }
}
