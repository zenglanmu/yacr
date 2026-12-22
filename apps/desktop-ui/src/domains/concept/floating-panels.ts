// Pure viewport geometry for the concept profile's floating tray windows.
//
// `ConceptFloatingTrays` renders each floated panel in a fixed-position window
// (340px wide, like the default tray) and keeps it inside the browser viewport.
// The clamping is a pure function so the Node tests can pin the edges
// without a DOM: x stays in [edge, viewport - width - edge] and y stays in
// [edge, viewport - height - edge], keeping at least the title row visible on
// very small viewports. The floating window itself comes from the one
// chrome-local store in `tray-layout.ts`.
import type { ConceptTrayFloatingPosition } from './tray-layout.ts';

/** Nominal floating-window width, matching the default tray's density. */
export const CONCEPT_FLOATING_TRAY_WIDTH = 340;

/** Breathing room between a floating window and the viewport edges. */
export const CONCEPT_FLOATING_TRAY_EDGE = 8;

/** The title row stays reachable even when the body is taller than the viewport. */
export const CONCEPT_FLOATING_TRAY_MIN_VISIBLE = 48;

/** The viewport the floating windows are clamped into. */
export interface ConceptFloatingTrayViewport {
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
 * Clamp a floating window position into the viewport. A missing/zero size
 * falls back to the nominal width and keeps only the title row visible.
 */
export function clampConceptFloatingTrayPosition(
  position: ConceptTrayFloatingPosition,
  viewport: ConceptFloatingTrayViewport,
  width: number = CONCEPT_FLOATING_TRAY_WIDTH,
  height: number = 0,
): ConceptTrayFloatingPosition {
  const viewWidth = finite(viewport.width) && viewport.width > 0 ? viewport.width : 0;
  const viewHeight = finite(viewport.height) && viewport.height > 0 ? viewport.height : 0;
  const trayWidth = finite(width) && width > 0
    ? Math.min(width, CONCEPT_FLOATING_TRAY_WIDTH)
    : CONCEPT_FLOATING_TRAY_WIDTH;
  const effectiveWidth = viewWidth > 0 ? Math.min(trayWidth, Math.max(0, viewWidth - CONCEPT_FLOATING_TRAY_EDGE * 2)) : trayWidth;
  const maxX = Math.max(0, viewWidth - effectiveWidth - CONCEPT_FLOATING_TRAY_EDGE);
  const trayHeight = finite(height) && height > 0 ? Math.min(height, viewHeight || height) : 0;
  const visibleHeight = Math.max(trayHeight, CONCEPT_FLOATING_TRAY_MIN_VISIBLE);
  const maxY = Math.max(0, viewHeight - visibleHeight - CONCEPT_FLOATING_TRAY_EDGE);
  return Object.freeze({
    x: clamp(finite(position.x) ? position.x : 0, CONCEPT_FLOATING_TRAY_EDGE, maxX),
    y: clamp(finite(position.y) ? position.y : 0, CONCEPT_FLOATING_TRAY_EDGE, maxY),
  });
}

/** Where a newly floated panel starts when the drag gave no release point. */
export function defaultConceptFloatingTrayPosition(
  viewport: ConceptFloatingTrayViewport,
  width: number = CONCEPT_FLOATING_TRAY_WIDTH,
): ConceptTrayFloatingPosition {
  const viewWidth = finite(viewport.width) && viewport.width > 0 ? viewport.width : 0;
  const viewHeight = finite(viewport.height) && viewport.height > 0 ? viewport.height : 0;
  const trayWidth = finite(width) && width > 0
    ? Math.min(width, CONCEPT_FLOATING_TRAY_WIDTH)
    : CONCEPT_FLOATING_TRAY_WIDTH;
  const startX = Math.max(0, viewWidth - trayWidth - 24);
  const startY = Math.min(96, Math.max(0, viewHeight - 160));
  return clampConceptFloatingTrayPosition({ x: startX, y: startY }, viewport, trayWidth, 0);
}
