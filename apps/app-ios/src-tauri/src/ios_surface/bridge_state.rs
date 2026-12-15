#![allow(unused_imports, unused_macros)]
use super::*;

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
/// Main-thread-only owner of the CAD child `UIView` and its presenter.
pub struct IosCadSurface {
    pub(super) _not_send_sync: PhantomData<Rc<()>>,
    /// The root view controller's view (the WKWebView's superview).
    pub(super) container: Retained<UIView>,
    /// The WKWebView view, kept as the ordering anchor.
    pub(super) webview: Retained<UIView>,
    /// The display-only CAD child view (retained by the container; one owned
    /// reference is kept here so the surface can remove it on teardown).
    pub(super) cad: Retained<UIView>,
    pub(super) presenter: Option<SurfaceProbePresenter>,
    /// Physical CAD size (the size authority).
    pub(super) desired: (u32, u32),
    /// Logical frame last applied, in points `(x, y, width, height)`.
    pub(super) frame: (f64, f64, f64, f64),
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
}
