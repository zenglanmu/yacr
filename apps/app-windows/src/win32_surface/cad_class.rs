#![allow(unused_imports, unused_macros)]
use super::*;

/// Class name of the CAD child window.
pub(crate) const CAD_CLASS: &str = "YACR_CAD_CHILD";
/// Class name of the host-process WebView2 container created by wry 0.55.
pub(crate) const WEBVIEW_CONTAINER_CLASS: &str = "WRY_WEBVIEW";
/// Explicit lifecycle state for the native surface.
///
/// GPU init is only allowed from [`BridgeState::AwaitingMap`] /
/// [`BridgeState::Suspended`]; `Closing`/`Failed` never re-init.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BridgeState {
    /// Waiting for a confirmed React CAD rect and a live presenter.
    AwaitingMap,
    /// The presenter is live.
    Ready,
    /// The presenter was released (teardown/re-create); re-init is allowed.
    Suspended,
    /// Shutting down; never init again.
    Closing,
    /// Terminal failure (explicit; there is no fallback).
    Failed(String),
}
/// Main-thread-only owner of the CAD child HWND and its presenter.
pub struct Win32CadSurface {
    pub(super) _not_send_sync: PhantomData<Rc<()>>,
    pub(super) top: HWND,
    pub(super) cad: HWND,
    /// The wry container the CAD window must stay below (discovered after the
    /// webview exists, so it may be `None` for the first ticks).
    pub(super) container: Option<HWND>,
    pub(super) presenter: Option<SurfaceProbePresenter>,
    /// Physical child-window rectangle `(x, y, width, height)` last applied.
    pub(super) rect: (i32, i32, i32, i32),
    pub(super) state: BridgeState,
    /// Incremented on every successful presenter creation.
    pub(super) generation: u64,
    /// The bound CAD render session (cheap `Rc` clone), if any.
    pub(super) session: Option<RenderSessionHandle>,
    pub(super) gpu_time: GpuTimeConfig,
    /// Last emitted z-order line, so a steady order does not log per tick.
    pub(super) order_logged: bool,
    /// Whether a persistent `ensure_order` failure was already reported, so a
    /// broken re-assert does not flood the log every tick.
    pub(super) order_failure_logged: bool,
    /// The DirectComposition device/target/visual that composites the CAD child.
    ///
    /// Required, not optional decoration: an HWND-targeted flip swapchain cannot
    /// composite a `WS_CHILD` under a transparent top-level window (see the
    /// module doc). `None` means composition creation failed and the surface
    /// deliberately stays uninitialised instead of falling back to that dead path.
    pub(super) dcomp: Option<CompositionSurface>,
    /// The presenter's `configure_generation` last committed to the composition
    /// tree. hal re-issues `IDCompositionVisual::SetContent` only on configure, so
    /// a generation change must be followed by `IDCompositionDevice::Commit`.
    pub(super) committed_generation: u64,
    /// A layout-driven visual offset/clip change that still needs a `Commit`.
    /// Layout changes commit even when the **size** (and therefore the presenter's
    /// configure generation) did not move.
    pub(super) pending_placement: Option<((f32, f32), (f32, f32))>,
}
