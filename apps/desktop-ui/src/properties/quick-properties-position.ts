// Quick Properties placement for QPLOCATION (pure geometry + one passive
// pointer-position tracker).
//
// QPLOCATION has two modelled values: 0 (cursor-dependent) shows the Quick
// Properties palette in the configured quadrant at the configured pixel
// distance from the last pointer position, and 1 (static) keeps the existing
// fixed default placement. A missing/unknown value behaves like static so an
// older host never gets a surprise move.
//
// The palette is a width-only FloatingWindow whose height is content-sized, so
// the cursor placement reserves a nominal box height (QUICK_PROPERTIES_MAX_HEIGHT)
// and clamps the whole placement inside the viewport with a margin. FloatingWindow
// still caps the rendered height to the remaining space.
import { QP_LOCATION_CURSOR } from '../cad/cad-status-shape.ts';
import {
  DEFAULT_QUICK_PROPERTIES_CONFIG,
  type QuickPropertiesConfig,
} from '../cad/quick-properties-config.ts';
import {
  quickPropertiesGeometry,
  quickPropertiesWidth,
} from './quick-properties.ts';

export interface QuickPropertiesPointer {
  readonly x: number;
  readonly y: number;
}

export type QuickPropertiesPlacementMode = 'cursor' | 'static';

/** Minimum distance from every viewport edge, in CSS px. */
export const QUICK_PROPERTIES_VIEWPORT_MARGIN = 12;

/**
 * Nominal height reserved by the cursor placement clamp. The compact palette
 * body is capped at 340 px (`quick-properties.css`) plus its header/footer
 * chrome; a width-only FloatingWindow is content-sized, so this is the
 * conservative box used to decide whether to flip upward and to keep the top
 * inside the viewport. Larger content is capped by FloatingWindow itself.
 */
export const QUICK_PROPERTIES_CURSOR_HEIGHT = 380;

/** Whether `value` is a finite viewport pointer position. */
export function isQuickPropertiesPointer(value: unknown): value is QuickPropertiesPointer {
  if (!value || typeof value !== 'object') return false;
  const pointer = value as { readonly x?: unknown; readonly y?: unknown };
  return typeof pointer.x === 'number' && Number.isFinite(pointer.x)
    && typeof pointer.y === 'number' && Number.isFinite(pointer.y);
}

/** Map a reported QPLOCATION to the placement mode (missing => static). */
export function quickPropertiesPlacementMode(location: number | null): QuickPropertiesPlacementMode {
  return location === QP_LOCATION_CURSOR ? 'cursor' : 'static';
}

function viewportSize(layer: { readonly width?: number; readonly height?: number } | undefined): {
  width: number;
  height: number;
} {
  const width = typeof layer?.width === 'number' && Number.isFinite(layer.width) && layer.width > 0
    ? Math.round(layer.width)
    : 1280;
  const height = typeof layer?.height === 'number' && Number.isFinite(layer.height) && layer.height > 0
    ? Math.round(layer.height)
    : 800;
  return { width, height };
}

/**
 * Cursor-dependent placement near the pointer, fully clamped to the viewport.
 *
 * The palette is placed in the configured quadrant relative to the pointer, at
 * the configured distance in CSS pixels (default top-right at 50 px): `top-right`
 * puts the palette's bottom-left corner at `(x + d, y - d)`, `top-left` its
 * bottom-right at `(x - d, y - d)`, `bottom-right` its top-left at `(x + d,
 * y + d)` and `bottom-left` its top-right at `(x - d, y + d)`. The result is
 * clamped to `[margin, viewport - margin - box]`; the width is also capped at
 * the viewport width so a tiny window cannot overflow. A missing/invalid
 * pointer falls back to the static default placement.
 */
export function quickPropertiesCursorGeometry(
  pointer: QuickPropertiesPointer | null | undefined,
  layer: { readonly width?: number; readonly height?: number } | undefined,
  config?: QuickPropertiesConfig | null,
): { left: number; top: number; width: number } {
  const viewport = viewportSize(layer);
  if (!isQuickPropertiesPointer(pointer)) {
    return quickPropertiesGeometry(viewport.width);
  }
  const resolved = config ?? DEFAULT_QUICK_PROPERTIES_CONFIG;
  const width = Math.min(quickPropertiesWidth(viewport.width), viewport.width);
  const height = Math.min(QUICK_PROPERTIES_CURSOR_HEIGHT, viewport.height);
  const margin = QUICK_PROPERTIES_VIEWPORT_MARGIN;
  const distance = resolved.distancePx;
  const toRight = resolved.quadrant === 'top-right' || resolved.quadrant === 'bottom-right';
  const above = resolved.quadrant === 'top-right' || resolved.quadrant === 'top-left';
  const maxLeft = Math.max(margin, viewport.width - margin - width);
  const maxTop = Math.max(margin, viewport.height - margin - height);
  const left = toRight ? pointer.x + distance : pointer.x - distance - width;
  const top = above ? pointer.y - distance - height : pointer.y + distance;
  return {
    left: Math.round(Math.min(Math.max(left, margin), maxLeft)),
    top: Math.round(Math.min(Math.max(top, margin), maxTop)),
    width,
  };
}

/** Placement for a reported QPLOCATION and the last known pointer position. */
export function quickPropertiesGeometryForLocation(
  location: number | null,
  pointer: QuickPropertiesPointer | null | undefined,
  layer: { readonly width?: number; readonly height?: number } | undefined,
  config?: QuickPropertiesConfig | null,
): { left: number; top: number; width: number } {
  if (quickPropertiesPlacementMode(location) === 'cursor' && isQuickPropertiesPointer(pointer)) {
    return quickPropertiesCursorGeometry(pointer, layer, config);
  }
  const viewport = viewportSize(layer);
  return quickPropertiesGeometry(viewport.width);
}

// ---------------------------------------------------------------------------
// Passive pointer tracking.
//
// Tracking starts lazily when this module is loaded (and is re-checked before a
// position is read), so a pointermove that happens before the first automatic
// QuickProperties display is already recorded: the window does not have to be
// mounted to observe the cursor. One singleton listener is attached per window
// lifetime; `pointermove` only writes a plain variable (no React state, no
// notification), so it costs no renders and does not affect tests.
// ---------------------------------------------------------------------------

/** Minimal event shape the tracker reads. */
export interface QuickPropertiesPointerEvent {
  readonly clientX: number;
  readonly clientY: number;
}

/** Injectable target so tests can simulate a window without a DOM. */
export interface QuickPropertiesPointerTarget {
  addEventListener(
    type: 'pointermove',
    listener: (event: QuickPropertiesPointerEvent) => void,
    options?: { readonly passive?: boolean },
  ): void;
  removeEventListener(
    type: 'pointermove',
    listener: (event: QuickPropertiesPointerEvent) => void,
  ): void;
}

let lastPointer: QuickPropertiesPointer | null = null;
let attachedTarget: QuickPropertiesPointerTarget | null = null;
let attachedListener: ((event: QuickPropertiesPointerEvent) => void) | null = null;

/** Record one pointer event position (finite client coordinates only). */
export function recordQuickPropertiesPointer(event: { readonly clientX: number; readonly clientY: number }): void {
  const x = event.clientX;
  const y = event.clientY;
  if (!Number.isFinite(x) || !Number.isFinite(y)) return;
  lastPointer = { x, y };
}

/**
 * Start the singleton pointermove listener; returns an idempotent release.
 *
 * Called at module load in a browser (before any QuickPropertiesWindow mounts)
 * and re-checked when a position is read. In a non-browser environment (node
 * tests, SSR) no listener is attached unless a target is injected.
 */
export function startQuickPropertiesPointerTracking(
  target?: QuickPropertiesPointerTarget,
): () => void {
  if (attachedTarget !== null) return () => {};
  const resolved = target ?? (typeof window === 'undefined' || typeof window.addEventListener !== 'function'
    ? null
    : window as unknown as QuickPropertiesPointerTarget);
  if (resolved === null) return () => {};
  const listener = (event: QuickPropertiesPointerEvent) => {
    recordQuickPropertiesPointer(event);
  };
  resolved.addEventListener('pointermove', listener, { passive: true });
  attachedTarget = resolved;
  attachedListener = listener;
  return () => {
    if (attachedTarget !== resolved || attachedListener !== listener) return;
    resolved.removeEventListener('pointermove', listener);
    attachedTarget = null;
    attachedListener = null;
  };
}

/** Ensure the browser listener is attached (idempotent; lazy-start helper). */
export function ensureQuickPropertiesPointerTracking(): void {
  startQuickPropertiesPointerTracking();
}

/** Remove the singleton listener (tests / teardown). */
export function stopQuickPropertiesPointerTracking(): void {
  if (attachedTarget !== null && attachedListener !== null) {
    attachedTarget.removeEventListener('pointermove', attachedListener);
  }
  attachedTarget = null;
  attachedListener = null;
}

/** The most recent pointer position, or `null` before any pointer move. */
export function lastQuickPropertiesPointer(): QuickPropertiesPointer | null {
  ensureQuickPropertiesPointerTracking();
  return lastPointer;
}

/** Clear the stored pointer position (tests and fresh sessions). */
export function resetQuickPropertiesPointer(): void {
  lastPointer = null;
}

// Lazy module-level start: Workspace imports QuickPropertiesWindow statically,
// so this module loads at app startup and observes pointer moves even while the
// Quick Properties palette itself is not mounted. The guard inside
// `startQuickPropertiesPointerTracking` makes this a no-op in non-browser tests.
ensureQuickPropertiesPointerTracking();
