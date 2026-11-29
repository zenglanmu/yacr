// The timing constants and monotonic clock the pointer binding schedules on.

// Upper bound (ms) on how long a coalesced `pointermove` may wait for the
// animation frame. `requestAnimationFrame` is throttled or suspended in an
// occluded/unfocused webview — exactly the last evidence runs — so relying on
// the frame alone can buffer a move forever (until a press/release/leave forces
// a flush). A short timer guarantees delivery within this bound while the rAF
// path stays the preferred flush.
export const MOVE_FLUSH_FALLBACK_MS = 8;
// Upper bound (ms) on how long a resize report may wait for the animation frame.
// The same rAF throttling applies; a resize report that never runs leaves the
// host's native CAD surface at its previous rect, which a transparent
// `native-below` window exposes as the desktop showing through the canvas.
export const RESIZE_FLUSH_FALLBACK_MS = 120;
// Delay before the one reconciliation re-report of a changed partition rect.
//
// A native host applies the composited surface geometry only for an **accepted**
// report, so one lost report (a throttled frame, a refused IPC, a rejected rect)
// would leave the surface at the old rect forever — and a transparent window
// then shows the desktop through the uncovered canvas. Every real geometry change
// schedules exactly one delayed re-send of the then-current rect, so the steady
// state costs nothing.
export const RESIZE_RECONCILE_DELAY_MS = 1500;
// How long after `gestureend` a `ctrl`+wheel is still read as part of the same
// WebKit pinch. WebKit 15+ (macOS Safari/WKWebView) reports one trackpad pinch
// as **both** the `gesturestart/change/end` sequence and `ctrl`+wheel; the
// gesture is authoritative, and this tail covers a wheel that arrives just
// after `gestureend` (the two signals are not ordered). A wheel in that window
// still cancels the page zoom; it just does not zoom CAD a second time.
export const GESTURE_WHEEL_GUARD_MS = 500;

/**
 * A monotonic timestamp for the gesture/wheel dedupe window.
 *
 * `performance.now()` is the browser's clock; the fallbacks keep the binding
 * usable in a fake harness (and any non-browser test environment) without
 * changing behaviour, since only elapsed milliseconds matter.
 */
export function eventNow(): number {
  return typeof performance !== 'undefined' ? performance.now() : Date.now();
}
