// The AI Agent floating window's placement preset on top of the shared
// floating-window arithmetic (`layout/floating-window.ts`).
//
// The window is a viewport float: the user drags its header to move it and
// resizes it in both axes from the edge/corner grips (or the keyboard on the
// corner grip). The default opens on the right side, leaving the floating
// navigation rail reachable, and never changes the `.native-input` rect.
//
// The default is responsive: a fraction of the viewport, floored at a width and
// height that comfortably fit the settings and chat surfaces, and capped so a
// large monitor does not turn it into a full-screen overlay. `FloatingWindow`
// re-solves this default while the user has not dragged or resized the window,
// so resizing the OS window reflows the float instead of leaving it tiny.
import { clampFloatingGeometry } from './floating-window.ts';
import type { FloatingLayerSize, FloatingLimits } from './floating-window.ts';

/** An agent-window placement in CSS px, relative to the viewport. */
export interface AgentWindowGeometry {
  readonly left: number;
  readonly top: number;
  readonly width: number;
  readonly height: number;
}

/** The smallest comfortable default width (the settings form needs room). */
export const AGENT_WINDOW_DEFAULT_WIDTH = 480;

/** Default width share of the viewport, bounded by the min/max below. */
export const AGENT_WINDOW_DEFAULT_WIDTH_SHARE = 0.38;

/** The widest the responsive default grows to on a wide viewport. */
export const AGENT_WINDOW_MAX_DEFAULT_WIDTH = 760;

/** Default height: most of the viewport, floored for settings and capped at 900. */
export const AGENT_WINDOW_DEFAULT_HEIGHT_SHARE = 0.86;
export const AGENT_WINDOW_MIN_DEFAULT_HEIGHT = 520;
export const AGENT_WINDOW_MAX_DEFAULT_HEIGHT = 900;

export const AGENT_WINDOW_MIN_WIDTH = 320;
export const AGENT_WINDOW_MIN_HEIGHT = 320;
export const AGENT_WINDOW_MAX_WIDTH = 900;

export const AGENT_WINDOW_RESIZE_STEP = 16;

/** Gutter from viewport edges; the right margin keeps the nav rail visible. */
export const AGENT_WINDOW_EDGE_MARGIN = 16;
export const AGENT_WINDOW_RIGHT_MARGIN = 68;
export const AGENT_WINDOW_TOP_MARGIN = 48;

const AGENT_WINDOW_LIMITS: FloatingLimits = {
  minWidth: AGENT_WINDOW_MIN_WIDTH,
  maxWidth: AGENT_WINDOW_MAX_WIDTH,
  minHeight: AGENT_WINDOW_MIN_HEIGHT,
};

function finiteSide(value: number): number {
  return Number.isFinite(value) ? Math.max(0, Math.round(value)) : 0;
}

/** First placement: right side, below the top chrome, resizable in both axes. */
export function defaultAgentWindowGeometry(viewport: FloatingLayerSize): AgentWindowGeometry {
  const viewportWidth = finiteSide(viewport?.width ?? 0);
  const viewportHeight = finiteSide(viewport?.height ?? 0);
  // A missing/zero measurement has no sensible placement; keep every value
  // non-negative instead of inventing an off-screen box.
  if (viewportWidth <= 0 || viewportHeight <= 0) {
    return { left: 0, top: 0, width: 0, height: 0 };
  }

  const availableWidth = Math.max(0, viewportWidth - AGENT_WINDOW_EDGE_MARGIN * 2);
  const preferredWidth = Math.round(Math.min(
    AGENT_WINDOW_MAX_DEFAULT_WIDTH,
    Math.max(AGENT_WINDOW_DEFAULT_WIDTH, viewportWidth * AGENT_WINDOW_DEFAULT_WIDTH_SHARE),
  ));
  const minWidth = Math.min(AGENT_WINDOW_MIN_WIDTH, viewportWidth);
  const width = Math.min(viewportWidth, Math.max(minWidth, Math.min(preferredWidth, availableWidth)));

  // Keep the nav rail clear on a normal window, but never let the reserved
  // margin push the opening off the left edge on a narrow one.
  const rightMargin = Math.min(
    AGENT_WINDOW_RIGHT_MARGIN,
    Math.max(0, viewportWidth - width - AGENT_WINDOW_EDGE_MARGIN),
  );
  const left = Math.max(0, viewportWidth - rightMargin - width);

  const topMargin = Math.min(
    AGENT_WINDOW_TOP_MARGIN,
    Math.max(0, viewportHeight - AGENT_WINDOW_EDGE_MARGIN),
  );
  const preferredHeight = Math.min(
    AGENT_WINDOW_MAX_DEFAULT_HEIGHT,
    Math.max(AGENT_WINDOW_MIN_DEFAULT_HEIGHT, Math.round(viewportHeight * AGENT_WINDOW_DEFAULT_HEIGHT_SHARE)),
  );
  const availableHeight = Math.max(0, viewportHeight - topMargin - AGENT_WINDOW_EDGE_MARGIN);
  const minHeight = Math.min(AGENT_WINDOW_MIN_HEIGHT, viewportHeight);
  const height = Math.min(
    viewportHeight,
    Math.max(minHeight, Math.min(preferredHeight, availableHeight)),
  );

  return clampFloatingGeometry(
    {
      left,
      top: topMargin,
      width,
      height,
    },
    { width: viewportWidth, height: viewportHeight },
    AGENT_WINDOW_LIMITS,
    'both',
  ) as AgentWindowGeometry;
}
