#![allow(unused_imports, unused_macros)]
use super::*;

/// Minimum `wl_compositor` version (`wl_surface.set_buffer_scale` needs v3).
pub(crate) const MIN_COMPOSITOR_VERSION: u32 = 3;
/// Opaque `struct wl_display` (borrowed from GDK; never created/destroyed here).
#[repr(C)]
pub struct wl_display {
    _private: [u8; 0],
}
/// Opaque `struct wl_surface`.
#[repr(C)]
pub struct wl_surface {
    _private: [u8; 0],
}
/// Opaque C shim state (`yacr_wl_shim` in `native/wayland_shim.h`).
#[repr(C)]
pub struct yacr_wl_shim {
    _private: [u8; 0],
}
/// The raw facts the C shim reports. The readiness/health decision is made here,
/// not in C, so it can be unit-tested without a live protocol connection.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShimFacts {
    /// A C/protocol-level failure was recorded (bind/listener/global removed).
    pub hard_failed: bool,
    /// The shim's failure reason (empty while not failed).
    pub failure: String,
    /// The initial global burst has been delivered (the discovery sync fired).
    pub discovery_done: bool,
    /// The borrowed `wl_display`'s error state (`wl_display_get_error`); 0 when
    /// fine, nonzero after a fatal protocol/display error.
    pub display_error: i32,
    /// `wl_compositor` was bound.
    pub has_compositor: bool,
    /// `wl_subcompositor` was bound.
    pub has_subcompositor: bool,
    /// Bound `wl_compositor` version (0 while unbound).
    pub compositor_version: u32,
    /// Bound `wl_subcompositor` version (0 while unbound).
    pub subcompositor_version: u32,
}
/// Readiness of the borrowed Wayland display for the app-owned child surface.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SubsurfaceReadiness {
    /// Discovery has not completed yet (GTK has not dispatched the registry/sync
    /// events): the owner must defer.
    Pending,
    /// Both globals are bound with the negotiated versions.
    Ready {
        /// Bound `wl_compositor` version (>= 3 for `set_buffer_scale`).
        compositor_version: u32,
        /// Bound `wl_subcompositor` version (1).
        subcompositor_version: u32,
    },
    /// A terminal global/protocol failure; never retried on this shim.
    Failed(String),
}
/// Result of the pre-presentation native-health check.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NativeHealth {
    /// Safe to present another frame.
    Healthy,
    /// The shim/protocol failed: release (ordered) and do not retry.
    ShimFailed(String),
    /// The GDK parent `wl_surface` was replaced: release (ordered) and re-create
    /// on the next tick.
    ParentReplaced,
}
/// Outcome of [`WaylandSurface::ensure_child`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EnsureChild {
    /// A child already exists for the current GDK parent.
    Current,
    /// A new child surface was created.
    Created,
    /// A child exists for a **different** (replaced) parent; nothing was destroyed.
    ParentReplaced,
}
/// Why a Wayland parent surface could not be read from the GDK window.
#[derive(Debug)]
pub enum WaylandHandleError {
    /// The GDK display is not the Wayland backend.
    NotWayland,
    /// The GDK toplevel `GdkWindow` has no `wl_surface` yet (transient).
    NoSurface,
}
impl std::fmt::Display for WaylandHandleError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            WaylandHandleError::NotWayland => {
                write!(f, "GDK display is not the Wayland backend")
            }
            WaylandHandleError::NoSurface => {
                write!(f, "GDK toplevel has no wl_surface yet")
            }
        }
    }
}
impl std::error::Error for WaylandHandleError {}
/// Whether `display` is the GDK Wayland backend (`GDK_IS_WAYLAND_DISPLAY`).
pub fn is_wayland_display(display: &gdk::Display) -> bool {
    // SAFETY: `gdk_wayland_display_get_type` is a pure type getter; it only
    // registers/returns the GType and touches no instance state.
    let wayland_type = unsafe {
        gdk::glib::types::Type::from_glib(gdk_wayland_sys::gdk_wayland_display_get_type())
    };
    display.type_().is_a(wayland_type)
}
/// The borrowed `wl_display` behind a GDK Wayland display.
///
/// # Safety
/// `display` must be a live GDK Wayland display; the returned pointer is owned by
/// GDK and is only valid while that display is alive.
pub(crate) unsafe fn borrowed_wl_display(display: &gdk::Display) -> Option<NonNull<wl_display>> {
    // A fully-qualified target type is required: `to_glib_none` is generic over
    // the pointer type and the raw `as` cast below would leave it ambiguous.
    let display_ptr: *mut gdk::ffi::GdkDisplay = display.to_glib_none().0;
    let raw = gdk_wayland_sys::gdk_wayland_display_get_wl_display(
        display_ptr as *mut gdk_wayland_sys::GdkWaylandDisplay,
    );
    NonNull::new(raw as *mut wl_display)
}
/// The borrowed `wl_surface` behind a GDK Wayland window.
///
/// # Safety
/// `window` must be a live GDK Wayland window; the returned pointer is owned by
/// GDK and is only valid while that window (and its display) are alive.
pub(crate) unsafe fn borrowed_wl_surface(window: &gdk::Window) -> Option<NonNull<wl_surface>> {
    let window_ptr: *mut gdk::ffi::GdkWindow = window.to_glib_none().0;
    let raw = gdk_wayland_sys::gdk_wayland_window_get_wl_surface(
        window_ptr as *mut gdk_wayland_sys::GdkWaylandWindow,
    );
    NonNull::new(raw as *mut wl_surface)
}
/// The borrowed toplevel `wl_surface` for a GDK window, if it is Wayland.
///
/// Diagnostic/telemetry and identity helper (the bridge compares this against the
/// retained child parent). Returns `None` on a non-Wayland display or before the
/// surface exists; never panics and never creates anything.
pub fn toplevel_surface_ptr(window: &gdk::Window) -> Option<NonNull<wl_surface>> {
    if !is_wayland_display(&window.display()) {
        return None;
    }
    // SAFETY: `window` is a live GDK Wayland window (checked just above).
    unsafe { borrowed_wl_surface(window) }
}
/// Decide readiness from the shim's raw facts (pure; unit-tested).
pub(crate) fn classify_readiness(facts: &ShimFacts) -> SubsurfaceReadiness {
    if facts.hard_failed {
        return SubsurfaceReadiness::Failed(facts.failure.clone());
    }
    if facts.display_error != 0 {
        return SubsurfaceReadiness::Failed(format!(
            "wayland display error (errno {})",
            facts.display_error
        ));
    }
    if !facts.discovery_done {
        return SubsurfaceReadiness::Pending;
    }
    if !facts.has_compositor {
        return SubsurfaceReadiness::Failed(
            "wl_compositor was not advertised before discovery completed".into(),
        );
    }
    if !facts.has_subcompositor {
        return SubsurfaceReadiness::Failed(
            "wl_subcompositor was not advertised before discovery completed".into(),
        );
    }
    if facts.compositor_version < MIN_COMPOSITOR_VERSION {
        return SubsurfaceReadiness::Failed(format!(
            "wl_compositor version {} < {} (no wl_surface.set_buffer_scale)",
            facts.compositor_version, MIN_COMPOSITOR_VERSION
        ));
    }
    SubsurfaceReadiness::Ready {
        compositor_version: facts.compositor_version,
        subcompositor_version: facts.subcompositor_version,
    }
}
/// Decide whether another frame may be presented on the native surface (pure).
///
/// Compares the retained child parent address against the **current** GDK parent
/// surface address; a mismatch (including a vanished parent) means the GDK surface
/// was replaced, so a fresh child must be created after an ordered release.
pub(crate) fn classify_health(
    readiness: &SubsurfaceReadiness,
    retained_parent: Option<usize>,
    current_parent: Option<usize>,
) -> NativeHealth {
    match readiness {
        SubsurfaceReadiness::Ready { .. } => match retained_parent {
            Some(retained) if Some(retained) != current_parent => NativeHealth::ParentReplaced,
            _ => NativeHealth::Healthy,
        },
        SubsurfaceReadiness::Failed(reason) => NativeHealth::ShimFailed(reason.clone()),
        SubsurfaceReadiness::Pending => {
            NativeHealth::ShimFailed("wayland globals not ready".into())
        }
    }
}
/// The child `wl_surface`/`wl_subsurface` tree and the GDK parent it borrows.
pub(crate) struct ChildSurface {
    /// Borrowed GDK toplevel `wl_surface` at creation time (identity captured so a
    /// later replacement can be detected).
    pub(crate) parent: NonNull<wl_surface>,
    pub(crate) surface: NonNull<wl_surface>,
    pub(crate) position: (i32, i32),
    pub(crate) buffer_scale: i32,
    /// Keeps the borrowed parent's GDK window **object** alive. It does not stop
    /// an explicit GTK unrealize from replacing the native `wl_surface`; that is
    /// detected via [`WaylandSurface::health`].
    pub(crate) _window: gdk::Window,
}
/// Main-thread-only owner of the app's own child `wl_surface`/`wl_subsurface`
/// over a borrowed GDK Wayland toplevel surface.
pub struct WaylandSurface {
    pub(crate) _not_send_sync: PhantomData<Rc<()>>,
    pub(crate) shim: NonNull<yacr_wl_shim>,
    pub(crate) display: NonNull<wl_display>,
    /// Keeps the borrowed `wl_display`'s GDK display **object** alive. It does not
    /// prevent an explicit teardown of the native display/surface.
    pub(crate) _display: gdk::Display,
    pub(crate) child: Option<ChildSurface>,
}
