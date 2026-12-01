#![allow(unused_imports, unused_macros)]
use super::*;

/// Whether a presenter written for surface `created` was refused (and why).
///
/// Keyed by the creation counter, so a refusal is reported once per surface and a
/// new `surfaceCreated` gets a fresh attempt (a new device may be a real GPU).
pub(crate) type Refusal = Option<(i64, u64, String)>;
/// The surface the platform currently reports (`surfaceCreated`/`surfaceResized`).
#[derive(Default)]
pub(crate) struct PlatformSurface {
    /// Opaque handle returned to Kotlin; `0` means "no live surface".
    pub(super) handle: i64,
    /// The owning `ANativeWindow` for `handle`.
    pub(super) window: Option<ndk::native_window::NativeWindow>,
    /// Current buffer size (physical pixels) as reported by the platform.
    pub(super) width: u32,
    pub(super) height: u32,
    /// Monotonic creation counter (distinguishes two surfaces that happen to
    /// reuse the same JNI handle value after a wrap).
    pub(super) created: u64,
}
/// The live presenter for one platform surface.
///
/// Field order is load-bearing: `presenter` is dropped before `window`, so the
/// swapchain goes before the buffer queue it targets. The attached session is
/// detached **first** by [`LiveSurface`]'s `Drop`, before any field is dropped —
/// that covers the explicit release paths *and* the tick thread's exit, where the
/// thread-local is dropped by the TLS destructor with no `release()` call.
pub(crate) struct LiveSurface {
    pub(super) presenter: SurfaceProbePresenter,
    pub(super) window: ndk::native_window::NativeWindow,
    /// The render session attached to this presenter's device (cheap `Rc` clone).
    pub(super) session: Option<RenderSessionHandle>,
    pub(super) handle: i64,
    pub(super) created: u64,
    /// Presenter generation (incremented on every successful creation).
    pub(super) generation: u64,
    /// The measurement-only GPU frame-time opt-in of this generation.
    pub(super) gpu_time: GpuTimeConfig,
}
impl Drop for LiveSurface {
    /// Detach the borrowed device, then drop the fields (`presenter`, `window`).
    ///
    /// The session holds a device/queue borrowed from the presenter's wgpu device,
    /// so it must be detached while that device still exists. Doing it in `Drop`
    /// (instead of only in an explicit `release`) is what makes the thread-exit
    /// path correct: `LIVE` is a thread-local, and the last tick thread's exit drops
    /// it without calling [`release`].
    fn drop(&mut self) {
        if let Some(session) = self.session.take() {
            session.detach_device();
        }
    }
}
/// Monotonic counters: the JNI handle, the surface creation id and the presenter
/// generation. The first two are allocated by the UI thread (JNI), the generation by
/// the tick thread, hence one small mutex instead of two thread-locals.
#[derive(Default)]
pub(crate) struct Counters {
    pub(super) handle: i64,
    pub(super) created: u64,
    pub(super) generation: u64,
}
/// What the platform currently reports (`surfaceCreated`/`surfaceResized`/
/// `surfaceDestroyed`). Written on the Android UI thread, read on the tick thread.
pub(crate) static PLATFORM: Mutex<PlatformSurface> = Mutex::new(PlatformSurface {
    handle: 0,
    window: None,
    width: 0,
    height: 0,
    created: 0,
});
/// The shared counters (see [`Counters`]).
pub(crate) static COUNTERS: Mutex<Counters> = Mutex::new(Counters {
    handle: 0,
    created: 0,
    generation: 0,
});
/// Lock the platform slot, recovering from a poisoned mutex.
pub(crate) fn platform_lock() -> std::sync::MutexGuard<'static, PlatformSurface> {
    PLATFORM
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}
/// Result of the tick's "make sure a presenter exists" step.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SurfaceStep {
    /// No live platform surface: nothing can be presented (paused, not an error).
    Awaiting,
    /// A presenter is ready for `generation` at `width`x`height` (physical px).
    Ready {
        width: u32,
        height: u32,
        generation: u64,
    },
    /// The surface exists but no presenter may draw into it: explicit refusal.
    Refused { reason: String },
}
/// Result of one frame attempt.
#[derive(Debug)]
pub enum FrameOutcome {
    /// Nothing was presented this tick: no surface, no bound session, no new
    /// frame, or a transient acquire failure. Never a fabricated frame.
    Wait,
    /// A CAD frame was presented.
    Presented {
        frame_index: u64,
        timings: cad_render_wgpu::ProbeStageTimings,
    },
    /// The presenter/device must be rebuilt (device or surface lost). The session
    /// stays authoritative; the next tick builds a new presenter and re-attaches.
    Rebuild { reason: String },
    /// Explicit frame failure; `class` is the stable evidence class.
    Failed { class: PresentClass, text: String },
}
/// The size the JNI layer last reported, if a surface is live.
pub fn surface_size() -> Option<(u32, u32)> {
    LIVE.with(|cell| {
        cell.borrow()
            .as_ref()
            .map(|live| live.presenter.surface_size())
    })
}
/// The live presenter generation (changes on every successful creation).
pub fn generation() -> Option<u64> {
    LIVE.with(|cell| cell.borrow().as_ref().map(|live| live.generation))
}
/// The generation whose device the session is attached to, if any.
pub fn bound_generation() -> Option<u64> {
    LIVE.with(|cell| {
        cell.borrow()
            .as_ref()
            .and_then(|live| live.session.as_ref().map(|_| live.generation))
    })
}
/// The adapter description of the live presenter (`backend`, `adapter`).
pub fn adapter_info() -> Option<(String, String)> {
    LIVE.with(|cell| {
        cell.borrow().as_ref().map(|live| {
            let info = live.presenter.adapter();
            (info.backend.clone(), info.name.clone())
        })
    })
}
/// The present mode the live presenter chose (evidence token).
pub fn present_mode() -> Option<String> {
    LIVE.with(|cell| {
        cell.borrow()
            .as_ref()
            .map(|live| format!("{:?}", live.presenter.present_mode()))
    })
}
/// Release the presenter (and detach the session) without forgetting the surface.
///
/// Idempotent. Called by `surfaceDestroyed`, by the exit handlers and whenever a
/// new surface replaces the old one — always on the tick thread.
pub fn release() {
    let taken = LIVE.with(|cell| cell.borrow_mut().take());
    if let Some(live) = taken {
        let generation = live.generation;
        // The `ANativeWindow`'s own buffer size is read before it is released: it is
        // the extent the swapchain was targeting (evidence for the released line).
        let window_size = (live.window.width(), live.window.height());
        // `Drop` detaches the session, then releases the presenter before the window.
        drop(live);
        log::info!(
            "native CAD surface released (presenter generation {generation}, window={}x{})",
            window_size.0,
            window_size.1
        );
    }
}
/// Make sure a presenter exists for the current platform surface.
///
/// Creates (or rebuilds) one when the surface is new, resizes it to the current
/// extent, and returns its size on the way back. A refusal is emitted **once** per
/// surface creation with the stable marker, never repeated every tick.
///
/// Must be called on the **tick thread**: the presenter is thread-local (`!Send`
/// through the render session), and only the tick owns the GPU objects.
pub fn ensure_presenter(gpu_time: GpuTimeConfig) -> SurfaceStep {
    let platform = {
        let surface = platform_lock();
        match (surface.handle, surface.window.clone()) {
            (0, _) | (_, None) => None,
            (handle, Some(window)) => Some((
                handle,
                surface.created,
                window,
                surface.width,
                surface.height,
            )),
        }
    };
    let Some((handle, created, window, width, height)) = platform else {
        // No platform surface: pause. There is nothing to refuse — the carrier is
        // simply waiting for the `SurfaceView` (a state, not an error).
        release();
        return SurfaceStep::Awaiting;
    };
    if width == 0 || height == 0 {
        // A zero-size frame is not presentable (and Vulkan refuses it): wait for
        // the next `surfaceChanged`, exactly like a minimized desktop window.
        release();
        return SurfaceStep::Awaiting;
    }
    // A refusal already recorded for this exact surface is reported unchanged.
    if let Some((refused_handle, refused_created, reason)) =
        REFUSED.with(|cell| cell.borrow().clone())
    {
        if refused_handle == handle && refused_created == created {
            return SurfaceStep::Refused { reason };
        }
    }

    let existing = LIVE.with(|cell| {
        cell.borrow()
            .as_ref()
            .map(|live| (live.handle, live.created, live.generation))
    });
    if let Some((live_handle, live_created, generation)) = existing {
        if live_handle == handle && live_created == created {
            let resized = LIVE.with(|cell| {
                let mut slot = cell.borrow_mut();
                let Some(live) = slot.as_mut() else {
                    return Ok(());
                };
                if live.presenter.surface_size() == (width, height) {
                    return Ok(());
                }
                live.presenter.resize(width, height).map_err(|error| {
                    format!("surface reconfigure to {width}x{height} failed: {error}")
                })
            });
            return match resized {
                Ok(()) => SurfaceStep::Ready {
                    width,
                    height,
                    generation,
                },
                Err(reason) => SurfaceStep::Refused { reason },
            };
        }
    }

    // A new surface: release the old presenter (session detach first) before the
    // old `NativeWindow` reference goes away.
    release();

    let display = RawDisplayHandle::Android(AndroidDisplayHandle::new());
    let window_handle =
        RawWindowHandle::AndroidNdk(AndroidNdkWindowHandle::new(window.ptr().cast::<c_void>()));
    // SAFETY: the `NativeWindow` is alive and owned by this thread-local (and the
    // `LiveSurface` keeps its own reference), the surface identifies this view's
    // buffer queue, and presenter creation/destruction happen on the tick thread
    // (see the module docs). The renderer is the single presentation owner.
    let presenter = match unsafe {
        SurfaceProbePresenter::new_from_raw_handles(
            display,
            window_handle,
            width,
            height,
            // `Fifo` is the only mode wgpu guarantees on every backend and the
            // only v-synced product mode on Android (no mailbox/tearing).
            ProbePresentMode::Fifo,
            gpu_time,
            // Vulkan only: there is no GLES fallback and no `auto` relaxation on
            // this carrier.
            ProbeBackendPolicy::Vulkan,
        )
    } {
        Ok(presenter) => presenter,
        Err(error) => {
            let reason =
                format!("no Vulkan presenter could be created for {width}x{height}: {error}");
            // Stable evidence marker first (same prefix as the software-adapter
            // refusal): `logcat` tooling classifies GPU refusals on this line, and a
            // free-form line alone is not machine-readable.
            log::error!("{}", policy::unsupported_gpu_marker("no-vulkan-adapter"));
            log::error!("[probe] android surface presenter FAILED: {reason}");
            remember_refusal(handle, created, &reason);
            return SurfaceStep::Refused { reason };
        }
    };

    // Hardware-only contract: a software Vulkan adapter (emulator SwiftShader or
    // lavapipe) is a refusal with its own stable marker, never a result.
    let info = presenter.adapter().clone();
    if policy::is_software_adapter(&info.device_type, &info.name) {
        log::error!("{}", policy::SOFTWARE_VULKAN_MARKER);
        log::error!(
            "[probe] android surface refused: adapter={} device_type={} backend={} is software rendering",
            info.name,
            info.device_type,
            info.backend
        );
        drop(presenter);
        let reason = format!(
            "software Vulkan adapter refused ({}, device_type={}): Android v1 requires a hardware \
             Vulkan GPU",
            info.name, info.device_type
        );
        remember_refusal(handle, created, &reason);
        return SurfaceStep::Refused { reason };
    }

    let generation = next_generation();
    log::info!(
        "[probe] android surface presenter ready generation={generation} backend={} adapter={} device_type={} present_mode=fifo size={width}x{height}",
        info.backend,
        info.name,
        info.device_type,
    );
    LIVE.with(|cell| {
        *cell.borrow_mut() = Some(LiveSurface {
            presenter,
            window,
            session: None,
            handle,
            created,
            generation,
            gpu_time,
        });
    });
    REFUSED.with(|cell| *cell.borrow_mut() = None);
    SurfaceStep::Ready {
        width,
        height,
        generation,
    }
}
/// Attach `session` to the live presenter's device (one exact generation).
///
/// A failed attach fails the render session's device (no clean frame can follow)
/// and is returned verbatim; the tick records it against this generation, so the
/// bind is not retried every tick. Tick thread only.
pub fn bind_session(session: &RenderSessionHandle) -> Result<u64, String> {
    LIVE.with(|cell| {
        let mut slot = cell.borrow_mut();
        let Some(live) = slot.as_mut() else {
            return Err("no native surface is live".into());
        };
        if let Some(previous) = live.session.take() {
            previous.detach_device();
        }
        live.presenter.clear_binding_cache();
        let (device, queue) = live.presenter.device_queue();
        session.set_msaa_supported_samples(live.presenter.supported_msaa_samples());
        match session.attach_device_with_gpu_time(device, queue, live.gpu_time) {
            Ok(()) => {
                live.session = Some(session.clone());
                Ok(live.generation)
            }
            Err(error) => {
                session.fail_device(format!("attach_device: {error}"), false);
                Err(format!("render session attach failed: {error}"))
            }
        }
    })
}
