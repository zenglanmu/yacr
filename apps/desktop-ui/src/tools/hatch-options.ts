// Which active tool owns the shared floating HATCH options panel.
//
// HATCH and HATCHPOINT read the **same** ten tool parameters (one fill model,
// two ways to pick the boundary), so they share one panel instead of two. The
// status bar deliberately does not render those ten rows: a 26px strip cannot
// present them readably and the hidden horizontal scroller made the later rows
// unreachable. The panel is the one surface for the fill settings.
import type { CadTool } from '../cad/cad-status.ts';

/** The two tool keys whose fill parameters belong to the HATCH options panel. */
export const HATCH_OPTION_TOOL_KEYS: readonly string[] = Object.freeze([
  'draw.hatch',
  'draw.hatchpoint',
]);

/** Whether `tool` is one of the HATCH family captures. */
export function hatchOptionsActive(tool: CadTool | null | undefined): boolean {
  return typeof tool?.key === 'string' && HATCH_OPTION_TOOL_KEYS.includes(tool.key);
}
