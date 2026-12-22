// Pure helpers for the Styles tray panel.
//
// The panel only offers the two real `VSCURRENT` tokens, so the Select tab has
// exactly two tiles and two tabs (Select and Edit; there is no third mixing
// collection). The Edit category strip names the official edge/face/background/
// watermark/modeling groups, but only the groups this build really backs are
// enabled: Edges (EDGES/EDGECOLOR) and Modeling (GUIDE STYLE). The rest stay
// disabled rather than showing invented values.
import { STYLE_TOKENS, isStyleToken, styleLabelKey } from './styles.ts';
import type { StyleToken } from './styles.ts';

/** The two tabs this build really provides, in panel order. */
export const STYLE_PANEL_TABS = Object.freeze(['select', 'edit'] as const);

/** One admitted tab id. */
export type StylePanelTab = (typeof STYLE_PANEL_TABS)[number];

/** The real number of styles in the model: the two built-in display styles. */
export const STYLE_IN_MODEL_COUNT = STYLE_TOKENS.length;

/** The token a host `visualStyle` value really names, or `null`. */
export function stylePanelToken(value: unknown): StyleToken | null {
  return isStyleToken(value) ? value : null;
}

/** The catalog label key for one tab. */
export function stylePanelTabLabelKey(tab: StylePanelTab): string {
  return tab === 'select' ? 'concept.styles.panel.tab.select' : 'concept.styles.panel.tab.edit';
}

/** The factual one-line description of what each real token changes. */
export function stylePanelDescriptionKey(token: StyleToken): string {
  return token === 'WIREFRAME'
    ? 'concept.styles.panel.description.wireframe'
    : 'concept.styles.panel.description.shaded';
}

/** One Edit category: the official group name and whether this build backs it. */
export interface StyleEditGroup {
  readonly id: 'edges' | 'faces' | 'background' | 'watermark' | 'modeling';
  readonly labelKey: string;
  readonly available: boolean;
}

/** The Edit category strip, in the official order. */
export const STYLE_EDIT_GROUPS: readonly StyleEditGroup[] = Object.freeze([
  Object.freeze({ id: 'edges', labelKey: 'concept.styles.panel.group.edges', available: true }),
  Object.freeze({ id: 'faces', labelKey: 'concept.styles.panel.group.faces', available: false }),
  Object.freeze({ id: 'background', labelKey: 'concept.styles.panel.group.background', available: false }),
  Object.freeze({ id: 'watermark', labelKey: 'concept.styles.panel.group.watermark', available: false }),
  Object.freeze({ id: 'modeling', labelKey: 'concept.styles.panel.group.modeling', available: true }),
] as const);

/** One Edit category id. */
export type StyleEditGroupId = StyleEditGroup['id'];

/** The real style tile label key (the same key the command-line selector uses). */
export function stylePanelTileLabelKey(token: StyleToken): string {
  return styleLabelKey(token);
}

function edgeChannel(value: number): number {
  if (!Number.isFinite(value)) return 0;
  return Math.max(0, Math.min(255, Math.round(value)));
}

/** The exact `EDGECOLOR <r> <g> <b>` line for one sRGB triplet. */
export function edgeColorCommand(color: readonly [number, number, number]): string {
  return `EDGECOLOR ${edgeChannel(color[0])} ${edgeChannel(color[1])} ${edgeChannel(color[2])}`;
}
