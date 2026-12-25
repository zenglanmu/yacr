// Pure viewport geometry for dragging the floating mechanical CommandManager.
//
// The float store keeps only the numeric session position; the band hands in
// the viewport and its own measured rectangle so the drag, keyboard move and
// window-resize clamp can all keep the band in the visible viewport. Keeping
// this arithmetic framework-free lets the Node contract tests execute the
// delta/step/clamp behaviour directly. No DOM, storage, IPC, React or CAD
// command is referenced here.

/** Viewport-relative CSS px origin of the floating rectangle. */
export interface RibbonFloatPoint {
  readonly x: number;
  readonly y: number;
}

/** A measured rectangle (viewport or floating band), in CSS px. */
export interface RibbonFloatSize {
  readonly width: number;
  readonly height: number;
}

/** One Arrow-key move step in CSS pixels. */
export const RIBBON_FLOAT_KEY_STEP = 16;
/** One Shift+Arrow move step in CSS pixels (four normal steps). */
export const RIBBON_FLOAT_KEY_FAST_STEP = 64;
/** Home target: the same 24/120 origin the store and floating CSS default to. */
export const RIBBON_FLOAT_HOME_POSITION: RibbonFloatPoint = Object.freeze({ x: 24, y: 120 });

function finite(value: number, fallback: number): number {
  return Number.isFinite(value) ? value : fallback;
}

/**
 * Clamp a floating rectangle origin so the whole band stays inside the
 * viewport. A band larger than the viewport pins to the top-left origin; bad
 * coordinates or measurements fall back instead of producing NaN/Infinity.
 */
export function clampRibbonFloatPosition(
  position: RibbonFloatPoint,
  viewport: RibbonFloatSize,
  band: RibbonFloatSize,
): RibbonFloatPoint {
  const viewportWidth = Math.max(0, finite(viewport.width, 0));
  const viewportHeight = Math.max(0, finite(viewport.height, 0));
  const bandWidth = Math.max(0, finite(band.width, 0));
  const bandHeight = Math.max(0, finite(band.height, 0));
  const maxX = Math.max(0, viewportWidth - bandWidth);
  const maxY = Math.max(0, viewportHeight - bandHeight);
  const x = Math.min(maxX, Math.max(0, finite(position.x, 0)));
  const y = Math.min(maxY, Math.max(0, finite(position.y, 0)));
  return Object.freeze({ x, y });
}

/**
 * Move the floating band by the pointer delta from its drag origin, then
 * clamp it to the viewport. A non-finite pointer sample keeps (the clamped)
 * drag origin instead of teleporting the band.
 */
export function dragRibbonFloatPosition(
  origin: RibbonFloatPoint,
  start: RibbonFloatPoint,
  current: RibbonFloatPoint,
  viewport: RibbonFloatSize,
  band: RibbonFloatSize,
): RibbonFloatPoint {
  const deltaX = current.x - start.x;
  const deltaY = current.y - start.y;
  if (!Number.isFinite(deltaX) || !Number.isFinite(deltaY)) {
    return clampRibbonFloatPosition(origin, viewport, band);
  }
  return clampRibbonFloatPosition(
    { x: origin.x + deltaX, y: origin.y + deltaY },
    viewport,
    band,
  );
}

/**
 * Move the floating band by one keyboard step on the move handle.
 *
 * Arrow keys move 16px, Shift+Arrow moves 64px and Home returns to the default
 * floating origin; all results are clamped to the viewport. Returns `null` for
 * every other key so the caller keeps that key for the browser. The starting
 * point is clamped first, so a stored off-screen position cannot turn one
 * arrow press into a teleport.
 */
export function keyboardRibbonFloatPosition(
  position: RibbonFloatPoint,
  key: string,
  shiftKey: boolean,
  viewport: RibbonFloatSize,
  band: RibbonFloatSize,
): RibbonFloatPoint | null {
  if (key === 'Home') {
    return clampRibbonFloatPosition(RIBBON_FLOAT_HOME_POSITION, viewport, band);
  }
  const base = clampRibbonFloatPosition(position, viewport, band);
  const step = shiftKey === true ? RIBBON_FLOAT_KEY_FAST_STEP : RIBBON_FLOAT_KEY_STEP;
  let x = base.x;
  let y = base.y;
  if (key === 'ArrowLeft') x -= step;
  else if (key === 'ArrowRight') x += step;
  else if (key === 'ArrowUp') y -= step;
  else if (key === 'ArrowDown') y += step;
  else return null;
  return clampRibbonFloatPosition({ x, y }, viewport, band);
}

/**
 * Clamp the stored floating origin after a window resize. Returns `null` when
 * it already fits, so the component only writes a real position change.
 */
export function resizeRibbonFloatPosition(
  position: RibbonFloatPoint,
  viewport: RibbonFloatSize,
  band: RibbonFloatSize,
): RibbonFloatPoint | null {
  const next = clampRibbonFloatPosition(position, viewport, band);
  return next.x === position.x && next.y === position.y ? null : next;
}
