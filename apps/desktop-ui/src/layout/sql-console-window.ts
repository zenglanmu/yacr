// The SQL console's placement preset on top of the shared floating-window
// arithmetic (`layout/floating-window.ts`).
//
// Only the console's own numbers live here: the lower-right default that
// matches the old docked card, the 760px/70%-of-viewport opening size, and the
// two-axis resize limits. Drag, resize, clamping and the pointer session are
// the shared container's job (`components/FloatingWindow.tsx`); the console
// never owns window logic.
import {
  clampFloatingGeometry,
  moveFloatingGeometry,
  resizeFloatingGeometry,
} from './floating-window.ts';
import type { FloatingLayerSize, FloatingLimits } from './floating-window.ts';

/** A console placement in CSS px, relative to the viewport. */
export interface SqlConsoleGeometry {
  readonly left: number;
  readonly top: number;
  readonly width: number;
  readonly height: number;
}

/**
 * The width the console opens at. It matches the old fixed `min(760px,
 * calc(100vw - 48px))` rule, so an existing user sees the same card until they
 * drag it.
 */
export const SQL_CONSOLE_DEFAULT_WIDTH = 760;

/** The default height is 70% of the viewport, capped at the old 720px ceiling. */
export const SQL_CONSOLE_DEFAULT_HEIGHT_SHARE = 0.7;
export const SQL_CONSOLE_MAX_DEFAULT_HEIGHT = 720;

/** The narrowest/shortest the console may be resized to and still be usable. */
export const SQL_CONSOLE_MIN_WIDTH = 360;
export const SQL_CONSOLE_MIN_HEIGHT = 220;

/**
 * The widest a resize drag may ask for, whatever the viewport is. The layer is
 * still the hard limit on top of this, so a 4K window cannot turn the console
 * into a full-screen overlay.
 */
export const SQL_CONSOLE_MAX_WIDTH = 1160;

/** The gutter kept between the console and the viewport edges, as before. */
export const SQL_CONSOLE_EDGE_MARGIN = 24;

/** The gap the old `bottom: 64px` rule kept below the console. */
export const SQL_CONSOLE_BOTTOM_MARGIN = 64;

/** One keyboard resize step (arrow keys on the corner grip). */
export const SQL_CONSOLE_RESIZE_STEP = 16;

const SQL_CONSOLE_LIMITS: FloatingLimits = {
  minWidth: SQL_CONSOLE_MIN_WIDTH,
  maxWidth: SQL_CONSOLE_MAX_WIDTH,
  minHeight: SQL_CONSOLE_MIN_HEIGHT,
};

/** Clamp a placement to `[min, min(layer, max)]` on both axes. */
export function clampSqlConsoleGeometry(
  geometry: SqlConsoleGeometry,
  layer: FloatingLayerSize,
): SqlConsoleGeometry {
  return clampFloatingGeometry(geometry, layer, SQL_CONSOLE_LIMITS, 'both') as SqlConsoleGeometry;
}

/** Move a placement by a pointer delta without changing its size. */
export function moveSqlConsoleGeometry(
  start: SqlConsoleGeometry,
  deltaX: number,
  deltaY: number,
  layer: FloatingLayerSize,
): SqlConsoleGeometry {
  return moveFloatingGeometry(start, deltaX, deltaY, layer, SQL_CONSOLE_LIMITS, 'both') as SqlConsoleGeometry;
}

/** Resize a placement to a requested size and re-clamp its position. */
export function resizeSqlConsoleGeometry(
  start: SqlConsoleGeometry,
  width: number,
  height: number,
  layer: FloatingLayerSize,
): SqlConsoleGeometry {
  return resizeFloatingGeometry(
    start,
    width,
    height,
    layer,
    SQL_CONSOLE_LIMITS,
    'both',
  ) as SqlConsoleGeometry;
}

/**
 * The first placement: the lower-right corner, matching the old docked card.
 *
 * The left edge is measured from the right margin with the clamped width, and
 * the top edge from the bottom margin with the clamped height, so a viewport
 * barely larger than the console still leaves the promised gutters.
 * `clampSqlConsoleGeometry` makes the final call (a short viewport pulls it up
 * so the header stays reachable).
 */
export function defaultSqlConsoleGeometry(viewport: FloatingLayerSize): SqlConsoleGeometry {
  const width = Math.min(
    SQL_CONSOLE_DEFAULT_WIDTH,
    Math.max(0, viewport.width) - SQL_CONSOLE_EDGE_MARGIN * 2,
  );
  const nominalHeight = Math.min(
    SQL_CONSOLE_MAX_DEFAULT_HEIGHT,
    Math.round(viewport.height * SQL_CONSOLE_DEFAULT_HEIGHT_SHARE),
  );
  return clampSqlConsoleGeometry(
    {
      left: viewport.width - SQL_CONSOLE_EDGE_MARGIN - width,
      top: viewport.height - SQL_CONSOLE_BOTTOM_MARGIN - nominalHeight,
      width,
      height: nominalHeight,
    },
    viewport,
  );
}
