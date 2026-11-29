//! Deferred GPU init plus CAD session creation and binding for one host tick.

use std::sync::{Arc, Mutex};

use cad_engine::render::{BackendPreference, RenderSessionHandle};
use cad_host::HostPlatform;
use cad_platform::HostCapabilities;
use cad_ui_core::layout::surface_metrics;
use cad_ui_core::session::CadSession;
use cad_ui_core::shell::{bind_allowed, clear_host_error, note_host_error, HostErrorKind};
use cad_ui_core::unsupported_status;

use super::{lock, Shared, CAD, CAD_ENV, SURFACE};
use crate::win32_surface::BridgeState;

/// One bind step for the CAD render session (explicit admission table).
enum BindStep {
    /// No CAD child surface exists (deferred, not a failure).
    NoSurface,
    /// Skipped: the surface is closing/failed, or this generation already failed.
    Skipped,
    /// A bind was attempted for `generation` with `result`.
    Attempted(u64, Result<(), String>),
}

/// Run the deferred GPU init. Returns `true` when the tick must stop here.
///
/// `LayoutTracker::confirmed` is the single source of truth for the CAD-rect
/// gate; the surface keeps no second copy.
pub(super) fn deferred_gpu_init(shared: &Arc<Mutex<Shared>>) -> bool {
    let layout_confirmed = lock(shared).layout.confirmed();
    let init_result = SURFACE.with(|cell| {
        cell.borrow_mut()
            .as_mut()
            .and_then(|surface| surface.try_init_gpu(layout_confirmed))
    });
    let Some(result) = init_result else {
        return false;
    };
    let mut state = lock(shared);
    match result {
        Ok(()) => {
            let mut surface_size = None;
            SURFACE.with(|cell| {
                if let Some(surface) = cell.borrow().as_ref() {
                    if let Some(adapter) = surface.adapter() {
                        state.shell.status.backend = Some(adapter.backend.clone());
                        state.shell.status.adapter = Some(adapter.name.clone());
                    }
                    if let Some(mode) = surface.present_mode() {
                        state.shell.present_mode = Some(format!("{mode:?}"));
                    }
                    surface_size = surface.surface_size();
                }
            });
            // A new GPU generation: keep the DOM input sequence monotonic and
            // re-validate the cached CAD rect against the current geometry.
            state.layout.note_generation();
            state.layout_revalidate = true;
            if let Some((width, height)) = surface_size {
                state.shell.status.width = width;
                state.shell.status.height = height;
            }
        }
        Err(error) => {
            state.shell.status.error = Some(error);
        }
    }
    true
}

/// Lazily create the CAD session once the DOM rect is confirmed.
pub(super) fn ensure_session(shared: &Arc<Mutex<Shared>>, cad_mode: bool, scale: f64) {
    if cad_mode && CAD.with(|cell| cell.borrow().is_none()) {
        let rect = lock(shared).shell.input.last_rect();
        if let Some(rect) = rect {
            let created = CAD_ENV.with(|cell| {
                let env = cell.borrow();
                let env = env.as_ref()?;
                // The surface must report before `CadSession::new` (the open
                // funnel validates canvas metrics against it).
                env.surface.set_metrics(surface_metrics(&rect, scale));
                let platform = HostPlatform {
                    files: env.files.clone(),
                    config_store: env.config.clone(),
                    surface: std::rc::Rc::new(env.surface.clone()),
                    resources: std::rc::Rc::new(cad_host::DesktopResources),
                    capabilities: HostCapabilities {
                        open: true,
                        new: true,
                        // ADR-0041: SAVE writes the native `.ymodel` through the
                        // carrier's archive + atomic write, and EXPORT/PLOT use
                        // the same `IFileSaveDialog` chooser.
                        save: true,
                        plot: true,
                        import_worker: true,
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
                    // The native document format. `cad-store-zip` may only be
                    // linked by a carrier app (`scripts/check-architecture.py`),
                    // so the shared layers see it exclusively through
                    // `cad_platform::DocumentArchive`. Without this line every
                    // `.ymodel` open/save refuses with `unsupported-runtime:
                    // ymodel` — the explicit refusal, not a silent DXF export
                    // under a `.ymodel` name.
                    session.set_document_archive(Some(crate::ymodel_archive::ZipArchive::new()
                        as std::sync::Arc<dyn cad_platform::DocumentArchive>));
                    // ADR-0061 P-MESH-1a/1b: the mesh modeler is carrier
                    // composition exactly like the archive. The shared layers
                    // never link the kernel, so without this line every mesh
                    // boolean/repair refuses with `unsupported-runtime:
                    // mesh-modeler` instead of silently approximating.
                    session.set_mesh_modeler(Some(std::sync::Arc::new(
                        cad_kernel_manifold::ManifoldMeshModeler::new(),
                    )));
                    // The recovery snapshot (ADR-0037 D12): the same archive
                    // encoder, written to `%APPDATA%\yacr\recovery` while the
                    // document is dirty, so a crash costs at most a minute of
                    // edits. No resolvable config directory means no durable
                    // private place, so nothing is installed and the host writes
                    // no snapshot — it never invents a path.
                    if let Some(dir) = crate::platform::recovery_dir() {
                        session.set_persistence(Some(crate::recovery_store::FsRecoveryStore::new(
                            dir,
                        )
                            as std::sync::Arc<dyn cad_platform::Persistence>));
                    }
                    CAD.with(|cell| *cell.borrow_mut() = Some(session));
                    eprintln!("[probe] cad session created");
                }
                Some(Err(error)) => {
                    let text = format!("{error:?}");
                    eprintln!("[probe] cad session creation FAILED: {text}");
                    // A CadSession-level (core/open) failure lives in the
                    // snapshot, never in the host transient error.
                    lock(shared).shell.cad_status = Some(unsupported_status(Some(text)));
                }
                None => {}
            }
        }
    }
}

/// Bind the render session (at most once per presenter generation).
///
/// A failure is recorded against the generation, kept visible, and the session
/// stays not-ready (waiting) until the generation changes — no per-tick loop.
pub(super) fn bind(shared: &Arc<Mutex<Shared>>, cad_mode: bool) {
    if !cad_mode || lock(shared).shell.cad_ready {
        return;
    }
    let render = CAD.with(|cell| cell.borrow().as_ref().map(|s| s.render_session()));
    let Some(render) = render else {
        return;
    };
    let failed_generation = lock(shared).shell.cad_bind_failed_generation;
    let step = SURFACE.with(|cell| {
        let mut slot = cell.borrow_mut();
        let Some(surface) = slot.as_mut() else {
            return BindStep::NoSurface;
        };
        if surface.failure().is_some() || matches!(surface.state(), BridgeState::Closing) {
            return BindStep::Skipped;
        }
        let generation = surface.generation();
        if !bind_allowed(false, failed_generation, generation) {
            return BindStep::Skipped;
        }
        BindStep::Attempted(generation, surface.set_render_session(Some(render)))
    });
    match step {
        BindStep::Attempted(generation, Ok(())) => {
            let mut state = lock(shared);
            state.shell.cad_ready = true;
            state.shell.cad_bind_failed_generation = None;
            clear_host_error(&mut state.shell, HostErrorKind::Bind);
            eprintln!("[probe] cad render session bound (generation {generation})");
        }
        BindStep::Attempted(generation, Err(error)) => {
            let mut state = lock(shared);
            state.shell.cad_bind_failed_generation = Some(generation);
            note_host_error(
                &mut state.shell,
                HostErrorKind::Bind,
                format!("cad bind failed: {error}"),
            );
            eprintln!(
                "[probe] cad bind FAILED (generation {generation}); fail-stop until a new generation: {error}"
            );
        }
        BindStep::NoSurface | BindStep::Skipped => {}
    }
}
