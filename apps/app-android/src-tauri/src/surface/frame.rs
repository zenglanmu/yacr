#![allow(unused_imports, unused_macros)]
use super::*;

/// Present one CAD frame through the bound session, at the platform surface size.
///
/// Tick thread only (the presenter and the session both live there).
///
/// The drawable is the `SurfaceView`, so the **render target** is its own logical
/// size (`physical / scale`), never a DOM-derived guess: the platform surface is
/// the pixel authority and the renderer refuses to stretch a mismatched texture.
/// The **camera viewport** is the visible CAD rect (published by the tick through
/// `SurfaceMetrics.origin/logical` and `ViewSnapshot.canvas_origin`), so fit and
/// picking use the area the chrome does not cover while the presented pixels stay
/// 1:1 with the swapchain.
pub fn frame(scale: f64) -> FrameOutcome {
    let scale = scale.max(0.1);
    LIVE.with(|cell| {
        let mut slot = cell.borrow_mut();
        let Some(live) = slot.as_mut() else {
            return FrameOutcome::Wait;
        };
        let Some(session) = live.session.clone() else {
            return FrameOutcome::Wait;
        };
        let (width, height) = live.presenter.surface_size();
        if width == 0 || height == 0 {
            return FrameOutcome::Wait;
        }
        let logical = [f64::from(width) / scale, f64::from(height) / scale];
        if let Err(error) = session.apply_ready_updates() {
            // A GPU-memory refusal keeps the device (the resident scene is
            // intact); every other failure fails the device so no clean frame can
            // follow. Either way the presenter's cached binding is stale.
            let refused_for_memory = session.gpu_budget_refusal().is_some();
            if !refused_for_memory {
                session.fail_device(format!("apply_ready_updates: {error:?}"), false);
            }
            live.presenter.clear_binding_cache();
            let class = if refused_for_memory {
                PresentClass::GpuMemory
            } else {
                PresentClass::Render
            };
            return FrameOutcome::Failed {
                class,
                text: format!("apply_ready_updates failed: {error:?}"),
            };
        }
        let presented = match session.render(logical, scale) {
            Ok(presented) => presented,
            Err(error) => {
                if error.is_device_loss() {
                    session.fail_device(format!("render device lost: {error}"), true);
                    return FrameOutcome::Rebuild {
                        reason: format!("render device lost: {}", error.message()),
                    };
                }
                live.presenter.clear_binding_cache();
                return FrameOutcome::Failed {
                    class: PresentClass::Render,
                    text: format!("render failed: {error}"),
                };
            }
        };
        let Some(frame) = presented else {
            // No new frame and no reusable retained frame: wait. Never replay a
            // stale frame and never draw a blank/fake grid.
            return FrameOutcome::Wait;
        };
        let key = NativeTextureKey {
            device_epoch: frame.binding.device_epoch,
            texture_revision: frame.binding.texture_revision,
            size: frame.binding.size,
        };
        match live.presenter.present_texture(&frame.texture, key) {
            Ok(stats) => FrameOutcome::Presented {
                frame_index: stats.frame_index,
                timings: stats.timings,
            },
            // A bounded size disagreement (a mid-resize tick): wait, never stretch.
            Err(ProbeError::TextureNotReady(_)) => FrameOutcome::Wait,
            Err(ProbeError::DeviceLost(message)) => FrameOutcome::Rebuild {
                reason: format!("surface lost: {message}"),
            },
            // The platform extent moved under the presenter. The `surfaceChanged`
            // callback carries the new size; reconfigure to it now (a no-op when it
            // already matches) and wait for the next tick.
            Err(ProbeError::Acquire(kind @ ("outdated" | "validation"))) => {
                let (platform_width, platform_height) = {
                    let surface = platform_lock();
                    (surface.width, surface.height)
                };
                if platform_width != 0 && platform_height != 0 {
                    let _ = live.presenter.resize(platform_width, platform_height);
                }
                FrameOutcome::Failed {
                    class: PresentClass::Acquire,
                    text: format!("surface acquire failed: {kind} (waiting for the platform size)"),
                }
            }
            // A hidden/occluded surface or a transient timeout is not an error: the
            // next tick retries once the platform reports a frame.
            Err(ProbeError::Acquire("timeout" | "occluded")) => FrameOutcome::Wait,
            Err(error) => FrameOutcome::Failed {
                class: PresentClass::Present,
                text: format!("present_texture failed: {error}"),
            },
        }
    })
}
pub(crate) fn remember_refusal(handle: i64, created: u64, reason: &str) {
    REFUSED.with(|cell| *cell.borrow_mut() = Some((handle, created, reason.to_string())));
}
/// Allocate the next JNI handle and its surface creation counter (UI thread).
pub(crate) fn next_handle() -> (i64, u64) {
    let mut counters = COUNTERS
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    counters.handle = counters.handle.wrapping_add(1).max(1);
    counters.created = counters.created.wrapping_add(1);
    (counters.handle, counters.created)
}
/// Allocate the next presenter generation (tick thread).
pub(crate) fn next_generation() -> u64 {
    let mut counters = COUNTERS
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    counters.generation = counters.generation.wrapping_add(1);
    counters.generation
}

// ---------------------------------------------------------------------------
// Frozen JNI surface contract (Kotlin `io.github.zenglanmu.yacr.MainActivity`)
//
// All four symbols are defined once, with the exact names the Kotlin lane links;
// `policy::JNI_SYMBOLS` is the tested copy of that list. These three arrive on the
// **Android UI thread** (the `SurfaceHolder` callbacks), so they only acquire/release
// the platform object and publish one small `Mutex<PlatformSurface>`; no GPU object
// and no `CadSession` is touched here. The tick thread does that.
// ---------------------------------------------------------------------------
/// `nativeSurfaceCreated(surface, width, height): Long` — publish a new `Surface`.
///
/// Returns the opaque handle (`0` = failure: no `ANativeWindow`, or an empty
/// frame). Kotlin destroys the previous surface first when it re-creates one; a
/// replacement without a destroy simply supersedes the slot, and the tick thread
/// then releases the old presenter before building the new one.
#[no_mangle]
pub extern "system" fn Java_io_github_zenglanmu_yacr_MainActivity_nativeSurfaceCreated<'local>(
    mut env: jni::JNIEnv<'local>,
    _this: jni::objects::JObject<'local>,
    surface: jni::objects::JObject<'local>,
    width: jni::sys::jint,
    height: jni::sys::jint,
) -> jni::sys::jlong {
    // The Activity object is only available as the implicit `this` of a frozen
    // callback; capture it here so the SAF bridge has a target for its
    // `document*` methods. Idempotent and panic-free.
    crate::saf::capture(&mut env, &_this);
    if width <= 0 || height <= 0 {
        log::error!(
            "nativeSurfaceCreated: unusable surface frame {width}x{height}; no handle returned"
        );
        return 0;
    }
    // SAFETY: `env` is a valid JNI environment and `surface` a live
    // `android.view.Surface` (the holder callback guarantees both); the resulting
    // `NativeWindow` owns a reference, so it stays valid after the call returns
    // and is released only after the presenter that targets it is dropped.
    let window = unsafe {
        ndk::native_window::NativeWindow::from_surface(env.get_native_interface(), surface.as_raw())
    };
    let Some(window) = window else {
        log::error!("nativeSurfaceCreated: ANativeWindow_fromSurface returned null");
        return 0;
    };
    // Publish the new surface. A re-created surface without an intervening destroy
    // simply replaces the slot: the tick thread sees the new `created` id, releases
    // the old presenter (its own `ANativeWindow` reference keeps this window valid)
    // and builds a new one. No GPU object is touched on this thread.
    let (handle, created) = next_handle();
    {
        let mut surface = platform_lock();
        surface.handle = handle;
        surface.window = Some(window);
        surface.width = width as u32;
        surface.height = height as u32;
        surface.created = created;
    }
    log::info!("nativeSurfaceCreated {width}x{height} handle={handle}");
    handle
}
/// `nativeSurfaceResized(handle, width, height)` — record the new buffer size.
///
/// A handle mismatch is an explicit `logcat` warning and changes nothing: the tick
/// resizes the presenter from the platform size on the next frame.
#[no_mangle]
pub extern "system" fn Java_io_github_zenglanmu_yacr_MainActivity_nativeSurfaceResized<'local>(
    _env: jni::JNIEnv<'local>,
    _this: jni::objects::JObject<'local>,
    handle: jni::sys::jlong,
    width: jni::sys::jint,
    height: jni::sys::jint,
) {
    if width <= 0 || height <= 0 {
        log::warn!("nativeSurfaceResized: ignoring unusable frame {width}x{height}");
        return;
    }
    {
        let mut surface = platform_lock();
        if surface.handle != handle || surface.window.is_none() {
            log::warn!(
                "nativeSurfaceResized: handle={handle} does not match the live surface ({}); ignored",
                surface.handle
            );
            return;
        }
        surface.width = width as u32;
        surface.height = height as u32;
    }
    log::info!("nativeSurfaceResized {width}x{height} handle={handle}");
}
/// `nativeSurfaceDestroyed(handle)` — mark the surface gone; the tick stops.
///
/// This runs on the Android UI thread and must not touch the presenter (which
/// lives on the tick thread and is `!Send`). It clears the platform slot; the next
/// tick sees "no surface", detaches the session and drops the presenter — with the
/// presenter's own `ANativeWindow` reference still alive until it is dropped, which
/// is the frozen presenter-before-window order.
#[no_mangle]
pub extern "system" fn Java_io_github_zenglanmu_yacr_MainActivity_nativeSurfaceDestroyed<'local>(
    _env: jni::JNIEnv<'local>,
    _this: jni::objects::JObject<'local>,
    handle: jni::sys::jlong,
) {
    {
        let mut surface = platform_lock();
        if surface.handle == handle {
            // Drop this thread's `ANativeWindow` reference (the presenter keeps its
            // own until the tick releases it).
            surface.handle = 0;
            surface.window = None;
            surface.width = 0;
            surface.height = 0;
        } else {
            log::warn!(
                "nativeSurfaceDestroyed: handle={handle} does not match the live surface ({}); ignored",
                surface.handle
            );
        }
    }
    log::info!("nativeSurfaceDestroyed handle={handle}");
}
