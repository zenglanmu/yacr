#![allow(unused_imports, unused_macros)]
use super::*;

/// Stable stderr marker of the **historical** X11/XWayland refusal.
///
/// Evidence collection classifies this line **first**; the exit code is only
/// supporting information (an evidence driver may override the process exit
/// code). Keep the literal byte-for-byte stable.
///
/// **Not emitted**: X11 starts the `native-below` path again. The
/// constant is retained as the recorded historical contract (exit code `4`) and
/// is pinned by a unit test; evidence scripts that still classify on it must be
/// updated by their owner rather than have the string changed here.
pub const UNSUPPORTED_BACKEND_MARKER: &str = "yacr: unsupported-backend: x11";
/// Process exit code of the **historical** X11/XWayland refusal (`4`).
///
/// Registry: `0` success, `1` generic failure (incl. the Windows/macOS stubs),
/// `2` display-backend policy error, `3` postload-pan driver failure, `4` the
/// historical unsupported backend (no longer produced), `5` Windows WebView2
/// missing, `6` `dom-canvas` runtime missing WebGL2. The marker line — not the
/// code — is the primary classification key.
pub const UNSUPPORTED_BACKEND_EXIT_CODE: i32 = 4;
/// Why [`prepare_backend`] refused to start.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BackendRefusal {
    /// **Historical (ADR 0023 D3, 2026-10-22 – 2026-10-24).** X11/XWayland was
    /// refused because the native-surface arrangement failed on XWayland.
    ///
    /// Nothing constructs this variant any more: since ADR 0024 stage ④ X11
    /// resolves to [`SurfaceMode::DomCanvas`]. It is kept so the exit-code-4 /
    /// marker contract stays expressible and testable; a new refusal must not
    /// reuse it without an ADR.
    Unsupported(ResolvedBackend),
    /// The policy/session input was invalid or ambiguous (exit code `2`).
    Invalid(String),
}
impl BackendRefusal {
    /// The stable machine marker line for a refusal.
    ///
    /// Only the historical unsupported-backend case has one; an invalid policy is
    /// an ordinary startup error and must not be classified as an unsupported
    /// backend. Kept with [`BackendRefusal::Unsupported`].
    pub fn marker(self) -> Option<&'static str> {
        match self {
            BackendRefusal::Unsupported(ResolvedBackend::X11) => Some(UNSUPPORTED_BACKEND_MARKER),
            BackendRefusal::Unsupported(ResolvedBackend::Wayland) | BackendRefusal::Invalid(_) => {
                None
            }
        }
    }
}
/// The **pixel carrier** this process runs on (ADR 0024 D1).
///
/// Two carriers are modelled and neither is inferred at runtime by the UI: the
/// host reports the mode as a data flag and the React tree renders the carrier it
/// names (never a platform check).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SurfaceMode {
    /// The host's own wgpu presenter composites a native surface **below** the
    /// WebView (Linux native Wayland, Linux X11/XWayland, Windows, Android, iOS).
    NativeBelow,
    /// The wasm CAD session inside the WebView draws into a DOM `<canvas>`
    /// (browser host). **No second native surface exists**, so the native shell
    /// must not create a CAD session, a GTK drawing area or a presenter (iron
    /// rule 8 / ADR 0024 D2).
    DomCanvas,
}
/// Wire value of [`SurfaceMode::NativeBelow`] (`cad_status.hostProfile.surfaceMode`).
pub const NATIVE_BELOW: &str = "native-below";
/// Wire value of [`SurfaceMode::DomCanvas`] (`cad_status.hostProfile.surfaceMode`).
pub const DOM_CANVAS: &str = "dom-canvas";
impl SurfaceMode {
    /// The exact string the host reports to the UI for this carrier.
    pub fn wire_name(self) -> &'static str {
        match self {
            SurfaceMode::NativeBelow => NATIVE_BELOW,
            SurfaceMode::DomCanvas => DOM_CANVAS,
        }
    }
}
/// Requested display backend policy, parsed from `GDK_BACKEND`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BackendPolicy {
    /// `GDK_BACKEND` was unset: derive the backend from the available session.
    Auto,
    /// `GDK_BACKEND=x11` was requested explicitly (X11 or XWayland).
    X11,
    /// `GDK_BACKEND=wayland` was requested explicitly (native Wayland).
    Wayland,
}
/// Effective backend the process will run on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ResolvedBackend {
    /// X11 or XWayland (an X11 server, possibly nested under a Wayland session).
    X11,
    /// Native Wayland (never XWayland).
    Wayland,
}
impl ResolvedBackend {
    /// The `GDK_BACKEND` string that selects this backend.
    pub fn gdk_backend(self) -> &'static str {
        match self {
            ResolvedBackend::X11 => "x11",
            ResolvedBackend::Wayland => "wayland",
        }
    }

    /// The pixel carrier this backend runs.
    ///
    /// Both native Wayland and X11/XWayland keep the native wgpu CAD surface
    /// below the React WebView: Wayland uses an app-owned `wl_subsurface`, X11
    /// an app-owned override-redirect top-level window stacked directly below
    /// the transparent GTK toplevel. `dom-canvas` remains the browser/host
    /// carrier but is no longer selected by the Linux X11 desktop host.
    pub fn surface_mode(self) -> SurfaceMode {
        match self {
            ResolvedBackend::Wayland | ResolvedBackend::X11 => SurfaceMode::NativeBelow,
        }
    }
}
/// The outcome of [`resolve_backend`] / [`prepare_backend`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BackendPlan {
    /// The policy that was requested (explicit or `Auto`).
    pub policy: BackendPolicy,
    /// The effective backend the process runs on.
    pub resolved: ResolvedBackend,
    /// `true` when the host must export `GDK_BACKEND` for [`Self::resolved`]
    /// (i.e. the policy was `Auto`); `false` when an explicit user value is
    /// preserved unchanged.
    pub exports_gdk_backend: bool,
}
impl BackendPlan {
    /// The pixel carrier this plan runs (see [`SurfaceMode`]).
    pub fn surface_mode(self) -> SurfaceMode {
        self.resolved.surface_mode()
    }
}
/// The one surface mode this process installed (ADR 0024 D4: no hot switching).
///
/// The carrier is decided together with the backend, before GTK initializes, and
/// never changes for the life of the process: there is no runtime switch between
/// `native-below` and `dom-canvas` in either direction.
pub(crate) static SURFACE_MODE: OnceLock<SurfaceMode> = OnceLock::new();
/// Install the process-wide surface mode (called once, from `run`, before GTK).
///
/// A second call never changes the installed mode: it is logged as a programming
/// error on stderr and ignored, because a mid-run carrier change would mean two
/// presenters could own the same pixels (ADR 0024 D1).
pub fn install_surface_mode(mode: SurfaceMode) {
    if SURFACE_MODE.set(mode).is_err() && surface_mode() != mode {
        eprintln!(
            "[probe] surface mode already installed as {:?}; ignoring {:?}",
            surface_mode(),
            mode
        );
    }
}
/// The installed surface mode.
///
/// Defaults to [`SurfaceMode::NativeBelow`] only because that is the carrier of
/// every code path that does not go through [`install_surface_mode`] (unit tests,
/// and the Windows host's own copy of this policy). The Linux host always
/// installs the resolved mode from `run` before any webview or command exists.
pub fn surface_mode() -> SurfaceMode {
    SURFACE_MODE
        .get()
        .copied()
        .unwrap_or(SurfaceMode::NativeBelow)
}
/// Parse an explicit `GDK_BACKEND` value into a policy.
///
/// `None` (unset) is [`BackendPolicy::Auto`]. The value must be **exactly** `x11`
/// or `wayland`: it is matched verbatim (case-sensitive, no trimming), so a value
/// with surrounding whitespace, an empty/whitespace-only value, an ordered
/// multi-backend list such as `wayland,x11`, or any other name is rejected with a
/// user-facing message. The original value is never silently normalized, so the
/// host never falls back between backends silently.
pub fn parse_backend_policy(current: Option<&str>) -> Result<BackendPolicy, String> {
    let Some(value) = current else {
        return Ok(BackendPolicy::Auto);
    };
    if value.is_empty() {
        return Err(
            "GDK_BACKEND is set but empty; set GDK_BACKEND=x11 or GDK_BACKEND=wayland.".to_string(),
        );
    }
    if value != value.trim() {
        return Err(format!(
            "GDK_BACKEND={value:?} has surrounding whitespace; set it to exactly GDK_BACKEND=x11 \
             or GDK_BACKEND=wayland with no padding. Refusing to start rather than fall back \
             silently."
        ));
    }
    if value.contains(',') || value.split_whitespace().count() > 1 {
        return Err(format!(
            "GDK_BACKEND={value} is an ambiguous multi-backend list; this host does not fall back \
             between backends. Set exactly one of GDK_BACKEND=x11 or GDK_BACKEND=wayland."
        ));
    }
    match value {
        "x11" => Ok(BackendPolicy::X11),
        "wayland" => Ok(BackendPolicy::Wayland),
        other => Err(format!(
            "GDK_BACKEND={other} is not supported; set GDK_BACKEND=x11 or GDK_BACKEND=wayland. \
             Refusing to start rather than fall back silently."
        )),
    }
}
/// `true` when a session variable is present and non-empty.
pub(crate) fn present(value: Option<&str>) -> bool {
    value.is_some_and(|value| !value.is_empty())
}
/// Resolve the effective backend from the requested policy and the session.
///
/// This is pure (no environment access) so the exact choices are unit-testable
/// without mutating the process environment.
///
/// - [`BackendPolicy::Auto`]: native Wayland when both `WAYLAND_DISPLAY` and
///   `XDG_RUNTIME_DIR` are present, else X11 when `DISPLAY` is present, else a
///   precise error (no headless success).
/// - [`BackendPolicy::Wayland`]: requires the native Wayland session; if it is
///   unavailable the call fails rather than silently falling back to X11.
/// - [`BackendPolicy::X11`]: resolved as-is here; X11 selects the
///   `native-below` carrier, not a refusal.
pub fn resolve_backend(
    policy: BackendPolicy,
    wayland_display: Option<&str>,
    xdg_runtime_dir: Option<&str>,
    display: Option<&str>,
) -> Result<BackendPlan, String> {
    let native_wayland = present(wayland_display) && present(xdg_runtime_dir);
    let resolved = match policy {
        BackendPolicy::X11 => ResolvedBackend::X11,
        BackendPolicy::Wayland => {
            if native_wayland {
                ResolvedBackend::Wayland
            } else {
                return Err(
                    "GDK_BACKEND=wayland was requested but no native Wayland session is available \
                     (WAYLAND_DISPLAY and/or XDG_RUNTIME_DIR is unset); refusing to fall back to X11."
                        .to_string(),
                );
            }
        }
        BackendPolicy::Auto => {
            if native_wayland {
                ResolvedBackend::Wayland
            } else if present(display) {
                ResolvedBackend::X11
            } else {
                return Err(
                    "no display session detected: set WAYLAND_DISPLAY (with XDG_RUNTIME_DIR) for \
                     native Wayland, or DISPLAY for X11/XWayland. This host does not run headless."
                        .to_string(),
                );
            }
        }
    };
    Ok(BackendPlan {
        policy,
        resolved,
        exports_gdk_backend: policy == BackendPolicy::Auto,
    })
}
/// Read an environment variable, rejecting a non-Unicode value explicitly.
///
/// Kept separate from [`resolve_backend`] so the non-Unicode diagnostic is
/// testable without touching the process environment.
pub(crate) fn os_to_utf8(key: &str, value: OsString) -> Result<String, String> {
    value.into_string().map_err(|_| {
        format!("{key} is set but is not valid Unicode; refusing to start with an ambiguous display backend.")
    })
}
pub(crate) fn read_env(key: &str) -> Result<Option<String>, String> {
    match std::env::var_os(key) {
        None => Ok(None),
        Some(value) => os_to_utf8(key, value).map(Some),
    }
}
/// Decide and apply the display backend policy.
///
/// Reads the real environment, resolves the [`BackendPlan`] (both backends are
/// supported; the difference is the carrier the plan names) and — only for an
/// `Auto` policy — exports the resolved `GDK_BACKEND` so GTK cannot fall back on
/// its own. Returns [`BackendRefusal::Invalid`] with a user-facing message when
/// the input is unsupported/ambiguous or the selected session is unavailable
/// (caller exits `2`). Must run before any GTK/Tauri initialization.
///
/// The caller must then install the plan's [`BackendPlan::surface_mode`] with
/// [`install_surface_mode`] before building the Tauri app.
pub fn prepare_backend() -> Result<BackendPlan, BackendRefusal> {
    let gdk_backend = read_env("GDK_BACKEND").map_err(BackendRefusal::Invalid)?;
    let policy = parse_backend_policy(gdk_backend.as_deref()).map_err(BackendRefusal::Invalid)?;
    let wayland_display = read_env("WAYLAND_DISPLAY").map_err(BackendRefusal::Invalid)?;
    let xdg_runtime_dir = read_env("XDG_RUNTIME_DIR").map_err(BackendRefusal::Invalid)?;
    let display = read_env("DISPLAY").map_err(BackendRefusal::Invalid)?;

    let plan = resolve_backend(
        policy,
        wayland_display.as_deref(),
        xdg_runtime_dir.as_deref(),
        display.as_deref(),
    )
    .map_err(BackendRefusal::Invalid)?;

    if plan.exports_gdk_backend {
        // SAFETY: called from `main` before the GTK event loop starts and before
        // any other thread exists, so there is no concurrent environment reader.
        unsafe {
            std::env::set_var("GDK_BACKEND", plan.resolved.gdk_backend());
        }
    }
    Ok(plan)
}
