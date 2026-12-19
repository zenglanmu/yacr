// Which active tool owns the shared floating tool-options panel.
//
// The status bar's parameter strip is a single 26px row: it shows the drafting
// aids, the coordinate readout, the tool chip and the right-hand utilities first,
// so only a couple of parameter chips fit beside them, and the strip's horizontal
// scroller has no visible scrollbar. A command with three or more parameter rows
// (HATCH's ten fill settings, ARRAYRECT's four grid values, ARRAYPOLAR's three,
// MOVE's distance + array rows, DIVIDE's three, MTEXT's three, WELDSYMBOL's
// three) is therefore not reliably operable there: later rows sit outside the
// visible area and a mouse wheel cannot reach them.
//
// Those tools put their whole parameter set in one contextual panel instead. It
// opens with the capture and closes when the capture ends. The panel renders the
// same host-projected `cad_status.tool.params` values through the same
// `cad_set_tool_parameter` channel, so it is a presentation move only: no new
// state, no second write path.
//
// Two rows stay in the status bar: they fit at the desktop's supported minimum
// width (labels are dropped below 1180px), and keeping them there avoids opening
// a window for every LINE/CIRCLE/RECTANG. This is a *layout* threshold, not a
// capability claim: every parameter remains readable from the panel once a tool
// crosses it.
import type { CadTool } from '../cad/cad-status.ts';
import { TOOL_PARAMETERS } from './tool-parameter-specs.ts';

/** The smallest parameter count whose rows no longer fit the status strip. */
export const TOOL_OPTIONS_PANEL_MIN_ROWS = 3;

/** The HATCH family, whose panel copy is fill-specific. */
export const HATCH_OPTION_TOOL_KEYS: readonly string[] = Object.freeze([
  'draw.hatch',
  // Bare HATCH's official *Pick points* capture: the same fill family, so the
  // panel shows the fill-specific copy for it too.
  'draw.hatchpick',
  'draw.hatchpoint',
]);

/** Whether the active tool is one of the HATCH family captures. */
export function hatchOptionsActive(tool: CadTool | null | undefined): boolean {
  return typeof tool?.key === 'string' && HATCH_OPTION_TOOL_KEYS.includes(tool.key);
}

/**
 * Whether the active tool's parameters belong in the floating panel instead of
 * the 26px status strip.
 *
 * Derived from the **host's own ownership table** (`TOOL_PARAMETERS`), not a
 * copied key list, so a future tool with three or more projected rows inherits
 * the panel with no second registry to keep in sync. A tool with no entry owns
 * no parameters and therefore no panel.
 */
export function toolOptionsActive(tool: CadTool | null | undefined): boolean {
  const key = tool?.key;
  if (typeof key !== 'string') return false;
  const owner = TOOL_PARAMETERS[key];
  return (owner?.keys.length ?? 0) >= TOOL_OPTIONS_PANEL_MIN_ROWS;
}
