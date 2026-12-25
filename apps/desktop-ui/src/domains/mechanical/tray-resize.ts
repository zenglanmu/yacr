// Pure width arithmetic for the mechanical left manager's right-edge splitter.
//
// The manager width is chrome-local presentation state persisted by
// `manager-width-store` and rendered by `DomainTray`; this module only maps
// pointer/keyboard input numbers to a clamped CSS width. It is deliberately
// free of DOM, React, storage, transport, commands and document data so the
// boundaries can be tested without a browser or host.
//
// The default keeps the shipped 286px left manager, so the first render is
// pixel-identical to the shared tray geometry in `style.css`.

/** Default manager width in CSS pixels (the shared left-tray width). */
export const TRAY_WIDTH_DEFAULT = 286;
/** Smallest width the splitter may produce. */
export const TRAY_WIDTH_MIN = 220;
/** Largest width the splitter may produce. */
export const TRAY_WIDTH_MAX = 520;
/** One ArrowLeft/ArrowRight keyboard resize step in CSS pixels. */
export const TRAY_WIDTH_STEP = 16;

/**
 * Clamp a requested width to the inclusive legal range and round it to whole
 * pixels. A non-finite input (NaN, ±Infinity, a non-number at runtime) falls
 * back to `TRAY_WIDTH_DEFAULT` rather than reaching the layout.
 */
export function clampTrayWidth(width: number): number {
  if (!Number.isFinite(width)) return TRAY_WIDTH_DEFAULT;
  return Math.min(TRAY_WIDTH_MAX, Math.max(TRAY_WIDTH_MIN, Math.round(width)));
}

/**
 * Width while dragging the separator from `startX` to `currentX`: the pointer
 * delta is added to the width captured on pointer-down and clamped. Non-finite
 * coordinates keep the (clamped) width the drag started from; a non-finite
 * start width falls back to the default.
 */
export function resizeTrayWidth(startWidth: number, startX: number, currentX: number): number {
  const base = clampTrayWidth(startWidth);
  if (!Number.isFinite(startX) || !Number.isFinite(currentX)) return base;
  return clampTrayWidth(base + (currentX - startX));
}

/**
 * Width after one keyboard step (or a Home/End jump expressed as a delta). A
 * non-finite delta keeps the (clamped) current width; a non-finite width falls
 * back to the default.
 */
export function stepTrayWidth(width: number, delta: number): number {
  const base = clampTrayWidth(width);
  if (!Number.isFinite(delta)) return base;
  return clampTrayWidth(base + delta);
}
