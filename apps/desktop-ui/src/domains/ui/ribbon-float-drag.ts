// Pure viewport geometry for dragging the floating mechanical CommandManager.
//
// The float store keeps only the numeric session position; the band hands in
// the viewport and its own measured rectangle so the drag can clamp to the
// visible viewport. Keeping this arithmetic framework-free lets the Node
// contract tests execute the delta/clamp behaviour directly. No DOM, storage,
// IPC, React or CAD command is referenced here.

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
