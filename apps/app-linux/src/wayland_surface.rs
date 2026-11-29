//! Native Wayland subsurface bridge (app-owned child `wl_surface`).
//!
//! **Why this exists:** the GPU-rendered CAD partition lives *below* the React
//! chrome, but the GDK toplevel `wl_surface` is owned and committed by GDK, so a
//! Vulkan swapchain must never target it. Instead this module owns a
//! **child `wl_surface` + `wl_subsurface`** whose parent is the GDK toplevel
//! surface, and hands the child surface to the renderer as a generic
//! raw-window-handle pair.
//!
//! **Stacking is unconditional:** the child is always placed below the parent
//! (`wl_subsurface.place_below`), so the DOM/WebView chrome is the top layer on
//! every native Wayland generation. The request is re-applied whenever the child
//! is created (including after a parent replacement), and takes effect on the
//! next GTK-owned parent commit — which is why creation also requests a GDK
//! invalidation. There is no probe/env switch and no dual arrangement.
//!
//! Everything protocol-level lives in the private C shim
//! (`native/wayland_shim.c`); this module:
//! - borrows the GDK Wayland `wl_display` and toplevel `wl_surface` (via
//!   `gdkwayland-sys`) and holds strong GDK refs;
//! - turns the shim's raw facts into an explicit readiness/health decision (the
//!   decision itself is [pure](classify_readiness) and unit-tested without a live
//!   protocol connection);
//! - creates/updates/destroys the child surface with an explicit lifecycle.
//!
//! Safety/lifetime invariants:
//! - [`WaylandSurface`] is `!Send`/`!Sync` (`PhantomData<Rc<()>>` plus raw
//!   pointers): it is created, used and dropped only on the GTK main thread.
//! - Strong GDK refs keep the borrowed `GdkWindow`/`GdkDisplay` **objects** alive,
//!   but they do **not** stop an explicit GTK `unrealize`/destroy from replacing
//!   or tearing down the native `wl_surface`. That case is detected by identity
//!   ([`WaylandSurface::health`]) and handled by an ordered release, never by
//!   destroying a live child underneath a presenter.
//! - The child surface pointer is distinct from the parent's; the C shim fails
//!   explicitly if they would alias.
//! - teardown order is fixed: the GPU presenter is released **first**, then
//!   [`WaylandSurface::release_child`] destroys the child surface/subsurface, and
//!   only then is the GDK parent allowed to unrealize.
//!
//! Protocol behavior (stacking order, parent-commit timing) is only proven by a
//! real compositor run; see `docs/validation-*.md` for the bounded evidence that
//! was actually executed and its limits.

#![allow(unused_imports, unused_macros)]
use std::ffi::{c_char, CStr};
use std::marker::PhantomData;
use std::ptr::NonNull;
use std::rc::Rc;

use gdk::glib::translate::{FromGlib, ToGlibPtr};
use gdk::prelude::*;

extern "C" {
    fn yacr_wl_shim_new(display: *mut wl_display) -> *mut yacr_wl_shim;
    fn yacr_wl_shim_free(shim: *mut yacr_wl_shim);
    fn yacr_wl_shim_hard_failed(shim: *const yacr_wl_shim) -> i32;
    fn yacr_wl_shim_failure(shim: *const yacr_wl_shim) -> *const c_char;
    fn yacr_wl_shim_discovery_done(shim: *const yacr_wl_shim) -> i32;
    fn yacr_wl_shim_display_error(shim: *const yacr_wl_shim) -> i32;
    fn yacr_wl_shim_has_compositor(shim: *const yacr_wl_shim) -> i32;
    fn yacr_wl_shim_has_subcompositor(shim: *const yacr_wl_shim) -> i32;
    fn yacr_wl_shim_compositor_version(shim: *const yacr_wl_shim) -> u32;
    fn yacr_wl_shim_subcompositor_version(shim: *const yacr_wl_shim) -> u32;
    fn yacr_wl_shim_create_child(
        shim: *mut yacr_wl_shim,
        parent: *mut wl_surface,
        x: i32,
        y: i32,
        buffer_scale: i32,
    ) -> i32;
    fn yacr_wl_shim_child_surface(shim: *const yacr_wl_shim) -> *mut wl_surface;
    fn yacr_wl_shim_destroy_child(shim: *mut yacr_wl_shim);
    fn yacr_wl_shim_set_position(shim: *mut yacr_wl_shim, x: i32, y: i32) -> i32;
    fn yacr_wl_shim_set_buffer_scale(shim: *mut yacr_wl_shim, scale: i32) -> i32;
    fn yacr_wl_shim_set_empty_input(shim: *mut yacr_wl_shim) -> i32;
}

#[cfg(test)]
mod tests {
    use super::{
        classify_health, classify_readiness, is_wayland_display, NativeHealth, ShimFacts,
        SubsurfaceReadiness, WaylandHandleError,
    };

    fn base_facts() -> ShimFacts {
        ShimFacts {
            hard_failed: false,
            failure: String::new(),
            discovery_done: true,
            display_error: 0,
            has_compositor: true,
            has_subcompositor: true,
            compositor_version: 4,
            subcompositor_version: 1,
        }
    }

    #[test]
    fn not_wayland_error_is_explicit() {
        // The Wayland attach path must fail explicitly on a non-Wayland display,
        // never silently succeed.
        assert_eq!(
            WaylandHandleError::NotWayland.to_string(),
            "GDK display is not the Wayland backend"
        );
        assert!(WaylandHandleError::NoSurface
            .to_string()
            .contains("wl_surface"));
    }

    #[test]
    fn readiness_is_pending_until_discovery_completes() {
        let facts = ShimFacts {
            discovery_done: false,
            ..base_facts()
        };
        assert_eq!(classify_readiness(&facts), SubsurfaceReadiness::Pending);
    }

    #[test]
    fn hard_failure_reason_is_surfaced() {
        let facts = ShimFacts {
            hard_failed: true,
            failure: "wl_registry_bind(wl_compositor) failed".into(),
            discovery_done: false,
            ..base_facts()
        };
        assert_eq!(
            classify_readiness(&facts),
            SubsurfaceReadiness::Failed("wl_registry_bind(wl_compositor) failed".into())
        );
    }

    #[test]
    fn display_error_is_explicit_failure() {
        let facts = ShimFacts {
            display_error: 71, // EPROTO
            ..base_facts()
        };
        match classify_readiness(&facts) {
            SubsurfaceReadiness::Failed(message) => assert!(message.contains("errno 71")),
            other => panic!("expected explicit failure, got {other:?}"),
        }
        // A display error also fails the pre-presentation health check.
        assert!(matches!(
            classify_health(&classify_readiness(&facts), Some(1), Some(1)),
            NativeHealth::ShimFailed(_)
        ));
    }

    #[test]
    fn missing_globals_after_discovery_are_explicit_failure() {
        // The pre-remediation bug: a compositor without a subcompositor stayed
        // Pending forever. It must be an explicit failure once discovery is done.
        let no_compositor = ShimFacts {
            has_compositor: false,
            ..base_facts()
        };
        match classify_readiness(&no_compositor) {
            SubsurfaceReadiness::Failed(message) => assert!(message.contains("wl_compositor")),
            other => panic!("expected explicit failure, got {other:?}"),
        }
        let no_subcompositor = ShimFacts {
            has_subcompositor: false,
            ..base_facts()
        };
        match classify_readiness(&no_subcompositor) {
            SubsurfaceReadiness::Failed(message) => assert!(message.contains("wl_subcompositor")),
            other => panic!("expected explicit failure, got {other:?}"),
        }
    }

    #[test]
    fn old_compositor_is_explicit_failure() {
        let facts = ShimFacts {
            compositor_version: 2,
            ..base_facts()
        };
        match classify_readiness(&facts) {
            SubsurfaceReadiness::Failed(message) => assert!(message.contains("version 2")),
            other => panic!("expected explicit failure, got {other:?}"),
        }
    }

    #[test]
    fn ready_requires_both_globals_and_v3() {
        assert_eq!(
            classify_readiness(&base_facts()),
            SubsurfaceReadiness::Ready {
                compositor_version: 4,
                subcompositor_version: 1,
            }
        );
    }

    #[test]
    fn health_flags_parent_replacement_when_ready() {
        let ready = SubsurfaceReadiness::Ready {
            compositor_version: 4,
            subcompositor_version: 1,
        };
        assert_eq!(
            classify_health(&ready, Some(1), Some(2)),
            NativeHealth::ParentReplaced
        );
        // A vanished current parent (unrealized) is also a replacement.
        assert_eq!(
            classify_health(&ready, Some(1), None),
            NativeHealth::ParentReplaced
        );
        // Same parent (or no child yet) is healthy.
        assert_eq!(
            classify_health(&ready, Some(1), Some(1)),
            NativeHealth::Healthy
        );
        assert_eq!(classify_health(&ready, None, None), NativeHealth::Healthy);
    }

    #[test]
    fn health_shim_failure_is_terminal() {
        assert_eq!(
            classify_health(
                &SubsurfaceReadiness::Failed("boom".into()),
                Some(1),
                Some(1)
            ),
            NativeHealth::ShimFailed("boom".into())
        );
        assert_eq!(
            classify_health(&SubsurfaceReadiness::Pending, Some(1), Some(1)),
            NativeHealth::ShimFailed("wayland globals not ready".into())
        );
    }

    #[test]
    fn wayland_marker_function_is_available() {
        // A pure function item: no display is created, so this cannot touch GTK.
        let _marker: fn(&gdk::Display) -> bool = is_wayland_display;
    }
}
mod attach;
mod min_compositor_version;
pub(crate) use attach::shim_failure;
pub(crate) use min_compositor_version::{
    borrowed_wl_display, borrowed_wl_surface, classify_health, classify_readiness, ChildSurface,
    MIN_COMPOSITOR_VERSION,
};
pub use min_compositor_version::{
    is_wayland_display, toplevel_surface_ptr, wl_display, wl_surface, yacr_wl_shim, EnsureChild,
    NativeHealth, ShimFacts, SubsurfaceReadiness, WaylandHandleError, WaylandSurface,
};
