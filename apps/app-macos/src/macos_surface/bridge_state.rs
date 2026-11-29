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
/// Main-thread-only owner of the CAD child `NSView` and its presenter.
pub struct MacosCadSurface {
    _not_send_sync: PhantomData<Rc<()>>,
    /// The window's content view (the WKWebView's superview).
    content: NonNull<NSView>,
    /// The WKWebView view, kept as the ordering anchor.
    webview: NonNull<NSView>,
    /// The display-only CAD child view (retained by the content view; one owned
    /// reference is kept here so the surface can remove it on teardown).
    cad: Retained<NSView>,
    presenter: Option<SurfaceProbePresenter>,
    /// Physical CAD size (the size authority).
    desired: (u32, u32),
    /// Logical frame last applied, in points `(x, y, width, height)`.
    frame: (f64, f64, f64, f64),
    state: BridgeState,
    /// Incremented on every successful presenter creation.
    generation: u64,
    /// The bound CAD render session (cheap `Rc` clone), if any.
    session: Option<RenderSessionHandle>,
    gpu_time: GpuTimeConfig,
    /// Last emitted z-order line, so a steady order does not log per tick.
    order_logged: bool,
    /// Whether a persistent `ensure_order` failure was already reported, so a
    /// broken re-assert does not flood the log every tick.
    order_failure_logged: bool,
}
