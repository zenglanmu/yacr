// Pure geometry for every floating chrome window.
//
// One abstraction serves the left-column palettes (a width-only window inside
// `.palette-layer`) and the viewport floats (the SQL console, the agent sidebar,
// resizable in both axes). The container component in `components/FloatingWindow.tsx`
// owns the pointer session and the per-window store; this module owns only the
// arithmetic, so tests can pin every edge without a DOM.
//
// Coordinates are relative to the measurement layer: the parent element for a
// layer window, the viewport for a fixed window. Both are just a size to this
// module.
import { PALETTE_HEADER_HEIGHT, PALETTE_MIN_VISIBLE_WIDTH } from './palette-window.ts';

/** A placement in CSS px. `height` is only meaningful when the window resizes
 *  in both axes; a width-only palette leaves it undefined. */
export interface FloatingGeometry {
  readonly left: number;
  readonly top: number;
  readonly width: number;
  readonly height?: number;
}

/** The measured content box a window is clamped to. */
export interface FloatingLayerSize {
  readonly width: number;
  readonly height: number;
}

/** Which axes the resize grips change. */
export type FloatingResizeAxes = 'width' | 'both';

/** The size limits a window declares. */
export interface FloatingLimits {
  readonly minWidth: number;
  readonly maxWidth: number;
  readonly minHeight?: number;
}

/** A measured size, with missing/non-finite sides counted as `0`. */
export function normalizeLayer(layer: FloatingLayerSize): FloatingLayerSize {
  const width = layer && Number.isFinite(layer.width) ? Math.max(0, Math.round(layer.width)) : 0;
  const height = layer && Number.isFinite(layer.height) ? Math.max(0, Math.round(layer.height)) : 0;
  return { width, height };
}

/** A positive measured side, or `null` when the measurement is unknown. */
function measuredSide(value: number): number | null {
  return Number.isFinite(value) && value > 0 ? Math.round(value) : null;
}

/**
 * Clamp a width to `[minWidth, min(layerWidth, maxWidth)]`.
 *
 * A positive smaller layer wins over the declared minimum: a viewport shrink
 * must never leave a window wider than the surface that hosts it. When the
 * layer is unknown (0 / non-finite) the declared minimum is kept for
 * pre-measurement renders and tests.
 */
export function clampFloatingWidth(width: number, layerWidth: number, limits: FloatingLimits): number {
  const bound = measuredSide(layerWidth);
  const maximum = Math.min(bound ?? limits.maxWidth, limits.maxWidth);
  const minimum = bound === null ? limits.minWidth : Math.min(limits.minWidth, maximum);
  const requested = Number.isFinite(width) ? Math.round(width) : minimum;
  return Math.max(minimum, Math.min(requested, maximum));
}

/** Clamp a height to `[minHeight, layerHeight]`, letting a smaller layer win. */
export function clampFloatingHeight(height: number, layerHeight: number, limits: FloatingLimits): number {
  const declaredMin = limits.minHeight ?? 0;
  const bound = measuredSide(layerHeight);
  const maximum = bound ?? declaredMin;
  const minimum = bound === null ? declaredMin : Math.min(declaredMin, maximum);
  const requested = Number.isFinite(height) ? Math.round(height) : minimum;
  return Math.max(minimum, Math.min(requested, maximum));
}

/** Clamp a horizontal position so at least 80px of the window stays visible. */
export function clampFloatingLeft(left: number, width: number, layerWidth: number): number {
  const visible = Math.min(PALETTE_MIN_VISIBLE_WIDTH, width);
  const minimum = -(width - visible);
  const maximum = Math.max(minimum, Math.round(layerWidth) - visible);
  const requested = Number.isFinite(left) ? left : 0;
  return Math.round(Math.max(minimum, Math.min(requested, maximum)));
}

/** Clamp a vertical position so the whole title bar stays reachable. */
export function clampFloatingTop(top: number, layerHeight: number): number {
  const maximum = Math.max(0, Math.round(layerHeight) - PALETTE_HEADER_HEIGHT);
  const requested = Number.isFinite(top) ? top : 0;
  return Math.round(Math.max(0, Math.min(requested, maximum)));
}

/**
 * Clamp a vertical position for a both-axis window so its **whole** box stays
 * on-screen: the bottom edge (and the resize grips living there) must remain
 * reachable after the viewport shrinks, not just the title bar.
 */
export function clampFloatingWindowTop(top: number, layerHeight: number, windowHeight: number): number {
  const visible = Math.max(PALETTE_HEADER_HEIGHT, Math.round(windowHeight));
  const maximum = Math.max(0, Math.round(layerHeight) - visible);
  const requested = Number.isFinite(top) ? top : 0;
  return Math.round(Math.max(0, Math.min(requested, maximum)));
}

/** Clamp a whole placement to the layer. Size first: the edges use it. */
export function clampFloatingGeometry(
  geometry: FloatingGeometry,
  layer: FloatingLayerSize,
  limits: FloatingLimits,
  axes: FloatingResizeAxes = 'width',
): FloatingGeometry {
  const size = normalizeLayer(layer);
  const width = clampFloatingWidth(geometry.width, size.width, limits);
  const minimumHeight = limits.minHeight ?? 0;
  const desiredHeight = axes === 'both'
    ? clampFloatingHeight(geometry.height ?? minimumHeight, size.height, limits)
    : undefined;
  const top = desiredHeight === undefined
    ? clampFloatingTop(geometry.top, size.height)
    : clampFloatingWindowTop(geometry.top, size.height, desiredHeight);
  const effectiveMinimum = size.height > 0
    ? Math.min(minimumHeight, size.height)
    : minimumHeight;
  const height = desiredHeight === undefined
    ? undefined
    : Math.max(0, Math.min(desiredHeight, Math.max(effectiveMinimum, size.height - top)));
  const clamped: FloatingGeometry = {
    left: clampFloatingLeft(geometry.left, width, size.width),
    top,
    width,
  };
  return height === undefined ? clamped : { ...clamped, height };
}

/** Move a placement by a pointer delta and clamp it, without changing its size. */
export function moveFloatingGeometry(
  start: FloatingGeometry,
  deltaX: number,
  deltaY: number,
  layer: FloatingLayerSize,
  limits: FloatingLimits,
  axes: FloatingResizeAxes = 'width',
): FloatingGeometry {
  return clampFloatingGeometry(
    { ...start, left: start.left + deltaX, top: start.top + deltaY },
    layer,
    limits,
    axes,
  );
}

/** Resize a placement to a requested size and re-clamp its position. */
export function resizeFloatingGeometry(
  start: FloatingGeometry,
  width: number,
  height: number,
  layer: FloatingLayerSize,
  limits: FloatingLimits,
  axes: FloatingResizeAxes = 'width',
): FloatingGeometry {
  return clampFloatingGeometry(
    axes === 'both' ? { ...start, width, height } : { ...start, width },
    layer,
    limits,
    axes,
  );
}
