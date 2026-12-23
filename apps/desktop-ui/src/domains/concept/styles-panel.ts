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

/** The tile grid's column count; keep in step with the stylesheet's grid. */
export const STYLE_GALLERY_COLUMNS = 5;

/** The keys the tile gallery handles for focus movement, never activation. */
export const STYLE_GALLERY_KEYS = Object.freeze([
  'ArrowLeft',
  'ArrowRight',
  'ArrowUp',
  'ArrowDown',
  'Home',
  'End',
] as const);

/** One handled gallery key. */
export type StyleGalleryKey = (typeof STYLE_GALLERY_KEYS)[number];

/** Whether a key is one the tile gallery moves focus with. */
export function isStyleGalleryKey(key: string): key is StyleGalleryKey {
  return (STYLE_GALLERY_KEYS as readonly string[]).includes(key);
}

/** The outcome of one gallery key: whether it was handled and where focus goes. */
export interface StyleGalleryNavigation {
  readonly handled: boolean;
  /** The tile to focus, or `null` when the key stays on the current tile. */
  readonly target: StyleToken | null;
}

/**
 * Move focus between the real style tiles for one arrow/Home/End key.
 *
 * Movement follows the actual grid rows and columns, clamps at every edge
 * (no wrap), and never targets a token outside `tokens` (the caller passes the
 * real, enabled tiles). Enter/Space are not gallery keys, so the browser's
 * native button activation stays untouched.
 */
export function styleGalleryNavigation(
  tokens: readonly StyleToken[],
  current: StyleToken,
  key: string,
  columns: number = STYLE_GALLERY_COLUMNS,
): StyleGalleryNavigation {
  if (!isStyleGalleryKey(key)) return { handled: false, target: null };
  const count = tokens.length;
  const index = tokens.indexOf(current);
  if (count === 0 || index < 0) return { handled: true, target: null };
  const cols = Number.isFinite(columns) ? Math.max(1, Math.floor(columns)) : 1;
  const row = Math.floor(index / cols);
  const col = index % cols;
  let next = index;
  if (key === 'ArrowLeft') {
    if (col > 0) next = index - 1;
  } else if (key === 'ArrowRight') {
    if (col < cols - 1 && index + 1 < count) next = index + 1;
  } else if (key === 'ArrowUp') {
    if (row > 0) next = index - cols;
  } else if (key === 'ArrowDown') {
    if (index + cols < count) next = index + cols;
  } else if (key === 'Home') {
    next = 0;
  } else if (key === 'End') {
    next = count - 1;
  }
  return { handled: true, target: next === index ? null : tokens[next] };
}

function edgeChannel(value: number): number {
  if (!Number.isFinite(value)) return 0;
  return Math.max(0, Math.min(255, Math.round(value)));
}

/** The exact `EDGECOLOR <r> <g> <b>` line for one sRGB triplet. */
export function edgeColorCommand(color: readonly [number, number, number]): string {
  return `EDGECOLOR ${edgeChannel(color[0])} ${edgeChannel(color[1])} ${edgeChannel(color[2])}`;
}
