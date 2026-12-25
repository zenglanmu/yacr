// Pure geometry for the mechanical Task Pane's floating mode.
//
// The official Task Pane can be detached from its docked right-hand column and
// dragged around the window. This module only maps pointer numbers to a
// threshold decision and a clamped viewport position; it is deliberately free
// of DOM, React, storage, transport, commands and document data so the
// boundaries can be tested without a browser or host.
//
// A floating pane keeps at least its title row reachable on very small
// viewports (same rule as the concept profile's floating tray windows). The
// docked geometry stays the accepted default: these helpers never run unless a
// drag crosses the threshold or the title bar is double-clicked.

/** Pointer movement in CSS pixels before a docked drag becomes floating. */
export const TASK_PANE_DRAG_THRESHOLD = 5;

/** Breathing room between a floating pane and the viewport edges. */
export const TASK_PANE_FLOAT_EDGE = 8;

/** The title row stays reachable even when the pane is taller than the viewport. */
export const TASK_PANE_FLOAT_MIN_VISIBLE = 48;

/** Fallback width for a docked rail + separator + default 350px drawer. */
export const TASK_PANE_FLOAT_WIDTH_DEFAULT = 381;

/** One point in viewport coordinates. */
export interface TaskPaneFloatPoint {
  readonly x: number;
  readonly y: number;
}

/** The viewport the floating pane is clamped into. */
export interface TaskPaneFloatViewport {
  readonly width: number;
  readonly height: number;
}

function finite(value: number): boolean {
  return typeof value === 'number' && Number.isFinite(value);
}

function clamp(value: number, min: number, max: number): number {
  if (max < min) return min;
  return Math.min(max, Math.max(min, value));
}

/**
 * Whether a drag that started at `start` has moved far enough to count as a
 * real drag. A non-finite coordinate is never a drag.
 */
export function taskPaneDragExceeded(
  startX: number,
  startY: number,
  currentX: number,
  currentY: number,
): boolean {
  if (!finite(startX) || !finite(startY) || !finite(currentX) || !finite(currentY)) {
    return false;
  }
  return Math.hypot(currentX - startX, currentY - startY) >= TASK_PANE_DRAG_THRESHOLD;
}

/**
 * Clamp a floating pane position into the viewport. A missing or zero size
 * uses a zero height, which keeps only the title row visible. The returned
 * point is frozen and rounded to whole CSS pixels.
 */
export function clampTaskPaneFloatPosition(
  position: TaskPaneFloatPoint,
  viewport: TaskPaneFloatViewport,
  width: number = TASK_PANE_FLOAT_WIDTH_DEFAULT,
  height: number = 0,
): TaskPaneFloatPoint {
  const viewWidth = finite(viewport.width) && viewport.width > 0 ? viewport.width : 0;
  const viewHeight = finite(viewport.height) && viewport.height > 0 ? viewport.height : 0;
  const paneWidth = finite(width) && width > 0 ? width : TASK_PANE_FLOAT_WIDTH_DEFAULT;
  const effectiveWidth = viewWidth > 0
    ? Math.min(paneWidth, Math.max(0, viewWidth - TASK_PANE_FLOAT_EDGE * 2))
    : paneWidth;
  const maxX = viewWidth > 0
    ? Math.max(TASK_PANE_FLOAT_EDGE, viewWidth - effectiveWidth - TASK_PANE_FLOAT_EDGE)
    : 0;
  const paneHeight = finite(height) && height > 0
    ? Math.min(height, viewHeight || height)
    : 0;
  const visibleHeight = Math.max(paneHeight, TASK_PANE_FLOAT_MIN_VISIBLE);
  const maxY = viewHeight > 0
    ? Math.max(TASK_PANE_FLOAT_EDGE, viewHeight - visibleHeight - TASK_PANE_FLOAT_EDGE)
    : 0;
  const minX = viewWidth > 0 ? TASK_PANE_FLOAT_EDGE : 0;
  const minY = viewHeight > 0 ? TASK_PANE_FLOAT_EDGE : 0;
  return Object.freeze({
    x: Math.round(clamp(finite(position.x) ? position.x : 0, minX, Math.max(minX, maxX))),
    y: Math.round(clamp(finite(position.y) ? position.y : 0, minY, Math.max(minY, maxY))),
  });
}

/**
 * Position while dragging from `start` to `current`, anchored at `origin` and
 * clamped into the viewport. Non-finite drag coordinates keep the origin
 * position.
 */
export function dragTaskPaneFloatPosition(
  origin: TaskPaneFloatPoint,
  start: TaskPaneFloatPoint,
  current: TaskPaneFloatPoint,
  viewport: TaskPaneFloatViewport,
  width: number = TASK_PANE_FLOAT_WIDTH_DEFAULT,
  height: number = 0,
): TaskPaneFloatPoint {
  const originX = finite(origin.x) ? origin.x : 0;
  const originY = finite(origin.y) ? origin.y : 0;
  if (!finite(start.x) || !finite(start.y) || !finite(current.x) || !finite(current.y)) {
    return clampTaskPaneFloatPosition({ x: originX, y: originY }, viewport, width, height);
  }
  return clampTaskPaneFloatPosition(
    {
      x: originX + (current.x - start.x),
      y: originY + (current.y - start.y),
    },
    viewport,
    width,
    height,
  );
}
