// The AI Agent floating window's placement preset on top of the shared
// floating-window arithmetic (`layout/floating-window.ts`).
//
// The window is a viewport float: the user drags its header to move it and
// resizes it in both axes from the edge/corner grips (or the keyboard on the
// corner grip). The default opens on the right side, leaving the floating
// navigation rail reachable, and never changes the `.native-input` rect.
import { clampFloatingGeometry } from './floating-window.ts';
import type { FloatingLayerSize, FloatingLimits } from './floating-window.ts';

/** An agent-window placement in CSS px, relative to the viewport. */
export interface AgentWindowGeometry {
  readonly left: number;
  readonly top: number;
  readonly width: number;
  readonly height: number;
}

/** The width the window opens at (mirrors the former docked 380px card). */
export const AGENT_WINDOW_DEFAULT_WIDTH = 420;

/** Default height: most of the viewport, capped so a 4K window stays sane. */
export const AGENT_WINDOW_DEFAULT_HEIGHT_SHARE = 0.72;
export const AGENT_WINDOW_MAX_DEFAULT_HEIGHT = 820;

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

/** First placement: right side, below the top chrome, resizable in both axes. */
export function defaultAgentWindowGeometry(viewport: FloatingLayerSize): AgentWindowGeometry {
  const available = Math.max(0, viewport.width - AGENT_WINDOW_EDGE_MARGIN * 2);
  const width = Math.min(
    AGENT_WINDOW_DEFAULT_WIDTH,
    Math.max(AGENT_WINDOW_MIN_WIDTH, available),
  );
  // Keep the nav rail free on a normal window, but never let its reserved margin
  // push the default opening off the left edge on a narrow one.
  const maxRight = Math.max(
    AGENT_WINDOW_EDGE_MARGIN,
    viewport.width - width - AGENT_WINDOW_EDGE_MARGIN,
  );
  const rightMargin = Math.min(AGENT_WINDOW_RIGHT_MARGIN, maxRight);
  const height = Math.min(
    AGENT_WINDOW_MAX_DEFAULT_HEIGHT,
    Math.round(Math.max(0, viewport.height) * AGENT_WINDOW_DEFAULT_HEIGHT_SHARE),
  );
  return clampFloatingGeometry(
    {
      left: viewport.width - rightMargin - width,
      top: AGENT_WINDOW_TOP_MARGIN,
      width,
      height: Math.max(AGENT_WINDOW_MIN_HEIGHT, height),
    },
    viewport,
    AGENT_WINDOW_LIMITS,
    'both',
  ) as AgentWindowGeometry;
}
