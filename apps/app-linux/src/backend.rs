//! Display backend policy (`GDK_BACKEND`) selection.
//!
//! The host supports two GTK backends: **X11/XWayland** and **native Wayland**.
//! GTK silently falls back between backends, which would make a "real GPU X11"
//! or "native Wayland" result ambiguous, so the effective backend is chosen
//! explicitly here — before any GTK/Tauri initialization — and never left to
//! GDK's own fallback:
//!
//! - `GDK_BACKEND=x11` / `GDK_BACKEND=wayland` → accepted intentionally and
//!   **not** rewritten (the user's explicit backend is preserved);
//! - unset (`Auto`) → derived from the available session:
//!   `WAYLAND_DISPLAY` + `XDG_RUNTIME_DIR` → native Wayland (preferred),
//!   otherwise `DISPLAY`-only → X11; with neither there is **no headless
//!   success** — startup aborts with a precise error;
//! - unsupported or ambiguous values (unknown names, `broadway`, an ordered
//!   `wayland,x11` list, empty) → a hard error, never a silent fallback.
//!
//! **X11/XWayland selects the `native-below` carrier:** the native wgpu CAD
//! surface is an app-owned managed top-level X11 window stacked below the
//! transparent GTK/React toplevel (see `gtk_bridge/x11_surface.rs`), so both
//! supported Linux backends use [`SurfaceMode::NativeBelow`]. This module still
//! decides the backend once, before GTK; it no longer refuses X11. (`dom-canvas`
//! remains the browser carrier used by `app-web`.)
//!
//! **Historical contract (kept, not reused).** Between 2026-10-22 and 2026-10-24
//! X11/XWayland was refused here with [`UNSUPPORTED_BACKEND_MARKER`] and
//! [`UNSUPPORTED_BACKEND_EXIT_CODE`] (ADR 0023 D3). That refusal is no longer
//! produced: the constants, the [`BackendRefusal::Unsupported`] variant and
//! [`BackendRefusal::marker`] stay so the recorded exit-code-4 contract is still
//! documented in code and pinned by tests, and so a future host that has to
//! refuse a backend again does not invent a new code or marker. Code 4 must
//! **not** be reused for anything else.
//!
//! **The `dom-canvas` path can still fail at runtime** (no usable WebGL2 in the
//! WebView). That is a different fault domain with its own marker and exit code
//! (`crate::canvas_runtime`: `yacr: unsupported-runtime: webgl2`, exit code `6`);
//! it can only be detected after the WebView exists, so it is deliberately not
//! part of this pre-GTK policy decision.
//!
//! When the policy is `Auto`, the resolved backend is exported as
//! `GDK_BACKEND` so GTK cannot fall back on its own. An explicit user value is
//! never touched. `prepare_backend` must run from `main` before the GTK event
//! loop starts (and before any other thread exists).

#![allow(unused_imports, unused_macros)]
use std::ffi::OsString;
use std::sync::OnceLock;

#[cfg(test)]
mod tests {
    use super::*;

    // --- parse_backend_policy -------------------------------------------------

    #[test]
    fn unset_gdk_backend_is_auto() {
        assert_eq!(parse_backend_policy(None), Ok(BackendPolicy::Auto));
    }

    #[test]
    fn explicit_x11_and_wayland_are_accepted() {
        assert_eq!(parse_backend_policy(Some("x11")), Ok(BackendPolicy::X11));
        assert_eq!(
            parse_backend_policy(Some("wayland")),
            Ok(BackendPolicy::Wayland)
        );
    }

    #[test]
    fn matching_is_exact_and_case_sensitive() {
        assert!(parse_backend_policy(Some("X11")).is_err());
        assert!(parse_backend_policy(Some("Wayland")).is_err());
    }

    #[test]
    fn unsupported_backend_is_a_hard_error() {
        let error = parse_backend_policy(Some("broadway")).expect_err("broadway must be rejected");
        assert!(error.contains("GDK_BACKEND=broadway"));
        assert!(error.contains("x11"));
        assert!(error.contains("wayland"));
    }

    #[test]
    fn empty_backend_is_rejected() {
        assert!(parse_backend_policy(Some("")).is_err());
        assert!(parse_backend_policy(Some("   ")).is_err());
    }

    #[test]
    fn surrounding_whitespace_is_rejected_not_trimmed() {
        // The value is matched verbatim: leading/trailing spaces or tabs must not
        // be silently trimmed (the untrimmed value would otherwise reach GDK).
        for value in [
            " x11",
            "x11 ",
            " x11 ",
            "\tx11",
            "x11\t",
            "\tx11\t",
            " wayland",
            "wayland ",
            "wayland\t",
            "\twayland",
            "x11 \t",
            "\t x11",
        ] {
            let error = parse_backend_policy(Some(value))
                .expect_err("surrounding whitespace must be rejected");
            assert!(
                error.contains("whitespace"),
                "diagnostic must mention whitespace for {value:?}, got: {error}"
            );
        }
    }

    #[test]
    fn ambiguous_multi_backend_list_is_rejected() {
        // GDK accepts an ordered list, but that would silently fall back.
        for value in ["wayland,x11", "x11,wayland", "wayland x11"] {
            let error = parse_backend_policy(Some(value)).expect_err("list must be rejected");
            assert!(error.contains(value), "diagnostic must quote {value}");
            assert!(error.contains("multi-backend"));
        }
    }

    // --- resolve_backend ------------------------------------------------------

    #[test]
    fn auto_prefers_native_wayland_when_session_is_complete() {
        let plan = resolve_backend(
            BackendPolicy::Auto,
            Some("wayland-0"),
            Some("/run/user/1"),
            None,
        )
        .expect("complete Wayland session must resolve");
        assert_eq!(plan.resolved, ResolvedBackend::Wayland);
        assert!(plan.exports_gdk_backend, "Auto must export GDK_BACKEND");
    }

    #[test]
    fn auto_prefers_wayland_over_a_coexisting_display() {
        let plan = resolve_backend(
            BackendPolicy::Auto,
            Some("wayland-0"),
            Some("/run/user/1"),
            Some(":0"),
        )
        .expect("Wayland is preferred even with DISPLAY set");
        assert_eq!(plan.resolved, ResolvedBackend::Wayland);
    }

    #[test]
    fn auto_without_xdg_runtime_dir_falls_back_to_displays_x11() {
        // libwayland cannot connect without XDG_RUNTIME_DIR, so an X11 display
        // is the only usable session here.
        let plan = resolve_backend(BackendPolicy::Auto, Some("wayland-0"), None, Some(":0"))
            .expect("X11 fallback with a display");
        assert_eq!(plan.resolved, ResolvedBackend::X11);
    }

    #[test]
    fn auto_display_only_is_x11() {
        let plan =
            resolve_backend(BackendPolicy::Auto, None, None, Some(":0")).expect("X11 session");
        assert_eq!(plan.resolved, ResolvedBackend::X11);
        assert!(plan.exports_gdk_backend);
    }

    #[test]
    fn auto_with_empty_env_values_is_not_a_session() {
        assert!(resolve_backend(BackendPolicy::Auto, Some(""), Some(""), Some("")).is_err());
    }

    #[test]
    fn auto_with_no_session_is_a_precise_error_no_headless_success() {
        let error =
            resolve_backend(BackendPolicy::Auto, None, None, None).expect_err("headless must fail");
        assert!(error.contains("WAYLAND_DISPLAY"));
        assert!(error.contains("DISPLAY"));
        assert!(error.contains("headless"));
    }

    #[test]
    fn explicit_wayland_requires_a_native_session() {
        let plan = resolve_backend(
            BackendPolicy::Wayland,
            Some("wayland-0"),
            Some("/run/user/1"),
            None,
        )
        .expect("native Wayland session");
        assert_eq!(plan.resolved, ResolvedBackend::Wayland);
        assert!(
            !plan.exports_gdk_backend,
            "explicit policy is not rewritten"
        );

        let error = resolve_backend(BackendPolicy::Wayland, Some("wayland-0"), None, Some(":0"))
            .expect_err("no silent fallback to X11");
        assert!(error.contains("GDK_BACKEND=wayland"));
        assert!(error.contains("X11"));
    }

    #[test]
    fn explicit_x11_resolves_to_the_native_below_carrier() {
        // X11/XWayland keeps the native wgpu CAD surface below the React DOM
        // (app-owned top-level X11 window stacked below the transparent GTK
        // toplevel), matching the Wayland `native-below` carrier.
        let plan =
            resolve_backend(BackendPolicy::X11, None, None, None).expect("explicit X11 resolves");
        assert_eq!(plan.resolved, ResolvedBackend::X11);
        assert!(!plan.exports_gdk_backend);
        assert_eq!(plan.surface_mode(), SurfaceMode::NativeBelow);
    }

    #[test]
    fn gdk_backend_strings_are_stable() {
        assert_eq!(ResolvedBackend::X11.gdk_backend(), "x11");
        assert_eq!(ResolvedBackend::Wayland.gdk_backend(), "wayland");
    }

    // --- surface mode (ADR 0024 D1): the resolution table ---------------------

    #[test]
    fn backend_resolution_table_maps_every_backend_to_its_carrier() {
        // The complete table, in one place: the two supported backends and the
        // two refusals. Nothing here may be inferred from a platform probe at
        // runtime — the carrier is a decision, made once.
        let wayland = resolve_backend(
            BackendPolicy::Wayland,
            Some("wayland-0"),
            Some("/run/user/1"),
            None,
        )
        .expect("native Wayland session");
        assert_eq!(wayland.surface_mode(), SurfaceMode::NativeBelow);
        assert_eq!(wayland.surface_mode().wire_name(), "native-below");

        let x11 =
            resolve_backend(BackendPolicy::Auto, None, None, Some(":0")).expect("X11 session");
        assert_eq!(x11.resolved, ResolvedBackend::X11);
        assert_eq!(x11.surface_mode(), SurfaceMode::NativeBelow);
        assert_eq!(x11.surface_mode().wire_name(), "native-below");

        // Unknown policy value → explicit refusal (`Invalid`, caller exits 2).
        let unknown = parse_backend_policy(Some("broadway"))
            .map_err(BackendRefusal::Invalid)
            .expect_err("unknown backend must be refused");
        assert_eq!(unknown.marker(), None);

        // Absent session (no WAYLAND_DISPLAY+XDG_RUNTIME_DIR, no DISPLAY) →
        // explicit refusal, never a headless success.
        let absent = resolve_backend(BackendPolicy::Auto, None, None, None)
            .map_err(BackendRefusal::Invalid)
            .expect_err("no session must be refused");
        assert_eq!(absent.marker(), None);
    }

    #[test]
    fn surface_mode_wire_names_are_the_frontend_contract() {
        // `apps/desktop-ui/src/surface.ts` reads exactly these strings, and only
        // the exact `dom-canvas` value selects the in-DOM carrier.
        assert_eq!(SurfaceMode::NativeBelow.wire_name(), NATIVE_BELOW);
        assert_eq!(SurfaceMode::DomCanvas.wire_name(), DOM_CANVAS);
        assert_eq!(NATIVE_BELOW, "native-below");
        assert_eq!(DOM_CANVAS, "dom-canvas");
    }

    // --- historical unsupported-backend refusal (exit 4) ---------------------

    #[test]
    fn x11_is_no_longer_refused_but_the_historical_contract_is_intact() {
        // Behaviour: X11 starts on `native-below` (native wgpu below DOM). The
        // historical refusal is *not* produced by any resolution path.
        for policy in [BackendPolicy::X11, BackendPolicy::Auto] {
            let plan = resolve_backend(policy, None, None, Some(":0"))
                .expect("X11 resolves instead of being refused");
            assert_eq!(plan.surface_mode(), SurfaceMode::NativeBelow);
        }
        // The recorded exit-code-4 contract stays byte-stable and documented.
        assert_eq!(UNSUPPORTED_BACKEND_MARKER, "yacr: unsupported-backend: x11");
        assert_eq!(UNSUPPORTED_BACKEND_EXIT_CODE, 4);
        assert_eq!(
            BackendRefusal::Unsupported(ResolvedBackend::X11).marker(),
            Some(UNSUPPORTED_BACKEND_MARKER)
        );
    }

    #[test]
    fn native_wayland_plan_is_accepted_unchanged() {
        let plan = resolve_backend(
            BackendPolicy::Wayland,
            Some("wayland-0"),
            Some("/run/user/1"),
            Some(":0"),
        )
        .expect("native Wayland session");
        assert_eq!(plan.resolved, ResolvedBackend::Wayland);
        assert_eq!(plan.surface_mode(), SurfaceMode::NativeBelow);
    }

    #[test]
    fn invalid_policy_is_not_classified_as_unsupported_backend() {
        // Exit code 2 errors must never be reported as an unsupported backend:
        // the marker is what evidence collection classifies on.
        let refusal = parse_backend_policy(Some("broadway"))
            .map_err(BackendRefusal::Invalid)
            .expect_err("invalid policy must be refused");
        assert_eq!(refusal.clone().marker(), None);
        assert!(matches!(refusal, BackendRefusal::Invalid(_)));
    }

    #[test]
    fn historical_refusal_reports_readable_x11_identity() {
        // The historical variant is not constructed by the host any more; when an
        // evidence script (or a future host) reports it, the diagnostic can still
        // name the backend.
        let refusal = BackendRefusal::Unsupported(ResolvedBackend::X11);
        assert_eq!(refusal.clone().marker(), Some(UNSUPPORTED_BACKEND_MARKER));
        let BackendRefusal::Unsupported(backend) = refusal else {
            panic!("expected Unsupported");
        };
        assert_eq!(backend, ResolvedBackend::X11);
        assert_eq!(backend.gdk_backend(), "x11");
    }

    // --- non-Unicode env value ------------------------------------------------

    #[cfg(unix)]
    #[test]
    fn non_unicode_env_value_is_rejected() {
        use std::os::unix::ffi::OsStringExt;
        let value = OsString::from_vec(vec![0xff, 0xfe]);
        let error = os_to_utf8("GDK_BACKEND", value).expect_err("non-Unicode must be rejected");
        assert!(error.contains("GDK_BACKEND"));
        assert!(error.contains("Unicode"));
    }
}
mod unsupported_backend_marker;
pub use unsupported_backend_marker::{
    install_surface_mode, parse_backend_policy, prepare_backend, resolve_backend, surface_mode,
    BackendPlan, BackendPolicy, BackendRefusal, ResolvedBackend, SurfaceMode, DOM_CANVAS,
    NATIVE_BELOW, UNSUPPORTED_BACKEND_EXIT_CODE, UNSUPPORTED_BACKEND_MARKER,
};
pub(crate) use unsupported_backend_marker::{os_to_utf8, present, read_env, SURFACE_MODE};
