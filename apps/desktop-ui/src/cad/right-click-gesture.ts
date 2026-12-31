// Right-click classification for the drawing-area shortcut menu.
//
// A secondary press is ambiguous on a CAD canvas: a quick click opens the
// shortcut menu, while a drag is already the host's navigation gesture (a 2D
// pan or a 3D orbit). The browser tells us about the click through
// `contextmenu`, but it may fire that event before OR after the button is
// released, and it fires it for a drag too. This module is the pure decision
// table between the pointer stream and that event:
//
//   * a press starts "armed" with the press position;
//   * a move of at least the same 4-pixel threshold the host uses for its own
//     drag classification marks the gesture as dragged;
//   * a release after a drag leaves `suppressNextMenu` set, which swallows the
//     `contextmenu` that some browsers deliver only after `pointerup`;
//   * a release without a drag leaves no suppression, so the quick click opens
//     the menu on whichever side of the release the `contextmenu` arrives.
//
// The module is DOM-free and deterministic: `bindBrowserDefaults` owns the
// listeners, this file owns only the state transitions and the threshold.
// Nothing here cancels a pointer event, so the host keeps receiving the same
// pan/orbit stream it received before.

/** The host's own drag threshold (`DRAG_THRESHOLD_LOGICAL_PX`), in CSS px. */
export const RIGHT_CLICK_DRAG_THRESHOLD = 4;

/** One secondary-button gesture: idle, armed, dragged, or suppressing its menu. */
export interface RightClickState {
  /** A secondary press is down and has not been released yet. */
  readonly active: boolean;
  /** The active press has moved at least the threshold away from its start. */
  readonly dragged: boolean;
  readonly startX: number;
  readonly startY: number;
  /** The menu event that follows this released drag must not open the menu. */
  readonly suppressNextMenu: boolean;
}

/** Nothing armed and no drag waiting to swallow a late `contextmenu`. */
export const IDLE_RIGHT_CLICK: RightClickState = Object.freeze({
  active: false,
  dragged: false,
  startX: 0,
  startY: 0,
  suppressNextMenu: false,
});

/**
 * Start tracking one secondary press at the viewport point it landed on.
 *
 * A non-finite coordinate cannot describe a drag, so it is stored as the origin
 * and never crosses the threshold by itself.
 */
export function beginRightClick(
  _state: RightClickState = IDLE_RIGHT_CLICK,
  x = 0,
  y = 0,
): RightClickState {
  const startX = Number.isFinite(x) ? x : 0;
  const startY = Number.isFinite(y) ? y : 0;
  return { active: true, dragged: false, startX, startY, suppressNextMenu: false };
}

/**
 * Record a pointer move during the active secondary press.
 *
 * Only the first crossing of the threshold changes the state; later moves of an
 * already-dragged press keep the same object (and never accumulate distance
 * from the last sample, which would misclassify a slow drag).
 */
export function moveRightClick(
  state: RightClickState,
  x: number,
  y: number,
  threshold: number = RIGHT_CLICK_DRAG_THRESHOLD,
): RightClickState {
  if (!state.active || state.dragged) return state;
  if (!Number.isFinite(x) || !Number.isFinite(y)) return state;
  const limit = Number.isFinite(threshold) ? Math.max(0, threshold) : RIGHT_CLICK_DRAG_THRESHOLD;
  const dx = x - state.startX;
  const dy = y - state.startY;
  if (Math.hypot(dx, dy) < limit) return state;
  return { ...state, dragged: true };
}

/**
 * Release the active secondary press.
 *
 * A click clears the state with no pending suppression (the menu may open on
 * either side of the release). A drag keeps `suppressNextMenu` set for a
 * `contextmenu` that arrives after the release; the next press or any keyboard
 * event clears it.
 */
export function endRightClick(state: RightClickState): RightClickState {
  if (!state.active) return state;
  return {
    active: false,
    dragged: false,
    startX: 0,
    startY: 0,
    suppressNextMenu: state.dragged,
  };
}

/**
 * A cancelled press (pointer cancel / window blur): never open a late menu.
 *
 * A still-active press arms the same one-shot suppression a drag leaves behind,
 * because a browser may still deliver `contextmenu` after the cancellation.
 */
export function cancelRightClick(state: RightClickState): RightClickState {
  if (!state.active && !state.suppressNextMenu) return state;
  if (!state.active) return state;
  return { active: false, dragged: false, startX: 0, startY: 0, suppressNextMenu: true };
}

/** Clear the released-drag suppression (a real key event or a new press owns it). */
export function clearRightClickMenuSuppression(state: RightClickState): RightClickState {
  if (!state.suppressNextMenu) return state;
  return { ...state, suppressNextMenu: false };
}
