// Pure width arithmetic for the mechanical Task Pane's drawer separator.
//
// The Task Pane is docked to the right of the workspace and its content
// drawer sits to the right of the icon rail. The separator lives on the
// drawer's non-docked (left) edge, so dragging it left widens the drawer; the
// pointer delta is inverted relative to the left manager's right-edge splitter
// in `tray-resize.ts`. This module only maps pointer/keyboard numbers to a
// clamped CSS width. It is deliberately free of DOM, React, storage, transport,
// commands and document data so the boundaries can be tested without a browser
// or host.
//
// The default keeps the shipped 350px drawer, so the first render is
// pixel-identical to the accepted content panel geometry.

/** Default Task Pane drawer width in CSS pixels. */
export const TASK_PANE_WIDTH_DEFAULT = 350;
/** Smallest width the separator may produce. */
export const TASK_PANE_WIDTH_MIN = 240;
/** Largest width the separator may produce. */
export const TASK_PANE_WIDTH_MAX = 620;
/** One ArrowLeft/ArrowRight keyboard resize step in CSS pixels. */
export const TASK_PANE_WIDTH_STEP = 16;

/**
 * Clamp a requested width to the inclusive legal range and round it to whole
 * pixels. A non-finite input (NaN, ±Infinity, a non-number at runtime) falls
 * back to `TASK_PANE_WIDTH_DEFAULT` rather than reaching the layout.
 */
export function clampTaskPaneWidth(width: number): number {
  if (!Number.isFinite(width)) return TASK_PANE_WIDTH_DEFAULT;
  return Math.min(TASK_PANE_WIDTH_MAX, Math.max(TASK_PANE_WIDTH_MIN, Math.round(width)));
}

/**
 * Width while dragging the separator from `startX` to `currentX`. The drawer is
 * docked right, so moving the separator left (a smaller `currentX`) widens it:
 * the drag delta is `startX - currentX`, added to the width captured on
 * pointer-down and clamped. Non-finite coordinates keep the (clamped) width the
 * drag started from; a non-finite start width falls back to the default.
 */
export function resizeTaskPaneWidth(startWidth: number, startX: number, currentX: number): number {
  const base = clampTaskPaneWidth(startWidth);
  if (!Number.isFinite(startX) || !Number.isFinite(currentX)) return base;
  return clampTaskPaneWidth(base + (startX - currentX));
}

/**
 * Width after one keyboard step (or a Home/End jump expressed as a delta). A
 * non-finite delta keeps the (clamped) current width; a non-finite width falls
 * back to the default.
 */
export function stepTaskPaneWidth(width: number, delta: number): number {
  const base = clampTaskPaneWidth(width);
  if (!Number.isFinite(delta)) return base;
  return clampTaskPaneWidth(base + delta);
}
