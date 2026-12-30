// Pure model for the Project Browser's single-tree interactions.
//
// Everything here is plain data: the flattened rendered row order used by
// keyboard navigation, expand/collapse-all state, the context menu rows and
// the Ctrl+wheel list zoom. The root groups themselves come from
// `buildBrowserTree` + `browserTreeForQuery` in `dock-model.ts`; no React, no
// DOM and no host calls live here, which is what lets the Node contract test
// exercise every interaction without a renderer.
//
// Search scope: a non-empty query filters **every root group** (the 2026
// behavior: search runs across the whole browser and highlights matches at
// every hierarchy level). Results keep the canonical group order and only
// groups with hits are rendered; while a query is active the result is shown
// fully expanded and the stored expand/collapse state is preserved for when
// the query is cleared. Matches are highlighted in the row label of every
// visible level.
//
// Top icon filter row (2025.2-style single-tree enhancement): `all` or one of
// the seven fixed root groups is active at a time. The filter narrows the root
// groups first and the search query then matches within the kept groups; an
// empty query keeps the selected group (and its real count/empty sentence),
// and a query with no hit yields an empty tree for the existing no-match text.
import type { BrowserNode, BrowserSection, BrowserTranslate } from './dock-model.ts';
import { filterBrowserTree, sortBrowserSections } from './dock-model.ts';
import type { IconName } from '../../icons.tsx';

/** One piece of a rendered label: a plain run or a match of the query. */
export interface BrowserHighlightPart {
  readonly text: string;
  readonly match: boolean;
}

/**
 * Split a row label into plain and matching runs for highlighting.
 *
 * Matching is case-insensitive and based on the trimmed query; every
 * occurrence is marked. An empty query (or an empty label) yields a single
 * plain run, so the renderer never wraps anything on an unfiltered list.
 */
export function splitBrowserHighlight(text: string, query: string): readonly BrowserHighlightPart[] {
  const needle = query.trim().toLowerCase();
  if (text === '') return [];
  if (needle === '') return [{ text, match: false }];
  const haystack = text.toLowerCase();
  const parts: BrowserHighlightPart[] = [];
  let cursor = 0;
  let index = haystack.indexOf(needle, cursor);
  while (index !== -1) {
    if (index > cursor) parts.push({ text: text.slice(cursor, index), match: false });
    parts.push({ text: text.slice(index, index + needle.length), match: true });
    cursor = index + needle.length;
    index = haystack.indexOf(needle, cursor);
  }
  if (cursor < text.length) parts.push({ text: text.slice(cursor), match: false });
  return parts.length === 0 ? [{ text, match: false }] : parts;
}

/** The active top icon-filter button: `all` or one root group key. */
export type BrowserFilter =
  | 'all'
  | 'views'
  | 'legends'
  | 'schedules'
  | 'sheets'
  | 'families'
  | 'groups'
  | 'links';

/** One top icon-filter button: filter value, existing glyph and label key. */
export interface BrowserFilterButton {
  readonly filter: BrowserFilter;
  /** Existing `icons.tsx` glyph; the category buttons reuse the group icon. */
  readonly icon: IconName;
  /** Existing catalog key (no filter-specific key is introduced). */
  readonly labelKey: string;
}

/**
 * The top filter row in canonical button order: All followed by the seven root
 * groups. Each category button reuses the root group's title key and icon; the
 * leading All button reuses the dock's existing `bim.dock.tabs.all` label
 * (kept in the catalogs after the text tab strip was removed) so the add-on
 * needs no new i18n key.
 */
export const browserFilterButtons: readonly BrowserFilterButton[] = Object.freeze([
  { filter: 'all', icon: 'grid', labelKey: 'bim.dock.tabs.all' },
  { filter: 'views', icon: 'view', labelKey: 'bim.dock.tree.views' },
  { filter: 'legends', icon: 'bimColorScheme', labelKey: 'bim.dock.tree.legends' },
  { filter: 'schedules', icon: 'properties', labelKey: 'bim.dock.tree.schedules' },
  { filter: 'sheets', icon: 'drawing', labelKey: 'bim.dock.tree.sheets' },
  { filter: 'families', icon: 'layers', labelKey: 'bim.dock.tree.families' },
  { filter: 'groups', icon: 'bim', labelKey: 'bim.dock.tree.groups' },
  { filter: 'links', icon: 'bimLinkIfc', labelKey: 'bim.dock.tree.links' },
] as const);

/**
 * Keep only the root group selected by one filter, in canonical order.
 *
 * `all` returns every group (unknown future groups keep their input order
 * after the canonical seven); a concrete category returns just that group so
 * its nodes, count and honest empty sentence stay untouched. A filter with no
 * matching group yields an empty list.
 */
export function filterBrowserSections(
  sections: readonly BrowserSection[],
  filter: BrowserFilter,
): readonly BrowserSection[] {
  const ordered = sortBrowserSections(sections);
  if (filter === 'all') return ordered;
  return ordered.filter(section => section.key === filter);
}

/**
 * The single-tree view for one filter and one search query.
 *
 * The filter narrows the root groups first; the query then searches only the
 * kept groups. An empty query returns the filtered tree unchanged (so the
 * selected group renders even when it has no rows), while a miss returns an
 * empty tree which the body shows with the existing no-match sentence.
 */
export function browserTreeForFilter(
  sections: readonly BrowserSection[],
  filter: BrowserFilter,
  query: string,
  t: BrowserTranslate = key => key,
): readonly BrowserSection[] {
  return filterBrowserTree(filterBrowserSections(sections, filter), query, t);
}

/**
 * The next active filter after a button click.
 *
 * Clicking the active category again returns to `all`; clicking `all` always
 * selects `all`; clicking another category switches to it, keeping exactly
 * one filter active.
 */
export function nextBrowserFilter(
  current: BrowserFilter,
  clicked: BrowserFilter,
): BrowserFilter {
  if (clicked === 'all') return 'all';
  return current === clicked ? 'all' : clicked;
}

/** Whether a category branch is rendered open. */
export function browserSectionOpen(
  sectionKey: string,
  collapsedSections: ReadonlySet<string>,
  searching: boolean,
): boolean {
  // While a query is active the filtered result is always shown expanded so
  // every hit is reachable; the stored collapse state is left untouched and
  // applies again once the query is cleared.
  return searching || !collapsedSections.has(sectionKey);
}

/** Whether a node's children are rendered open. */
export function browserNodeOpen(
  node: BrowserNode,
  expandedNodes: ReadonlySet<string>,
  searching: boolean,
): boolean {
  const hasChildren = (node.children?.length ?? 0) > 0;
  return hasChildren && (searching || expandedNodes.has(node.key));
}

/** One rendered row, in the exact order the tree paints it. */
export type BrowserVisibleRow =
  | {
    readonly kind: 'group';
    readonly key: string;
    readonly section: BrowserSection;
    readonly depth: 0;
    readonly hasChildren: boolean;
  }
  | {
    readonly kind: 'node';
    readonly key: string;
    readonly node: BrowserNode;
    readonly depth: number;
    readonly hasChildren: boolean;
  };

/**
 * Flatten the visible tree into render order (parent before children).
 *
 * The open conditions are the same helpers the row components use, so the
 * keyboard list and the painted tree cannot drift apart.
 */
export function flattenVisibleRows(
  sections: readonly BrowserSection[],
  collapsedSections: ReadonlySet<string>,
  expandedNodes: ReadonlySet<string>,
  searching: boolean,
): readonly BrowserVisibleRow[] {
  const rows: BrowserVisibleRow[] = [];
  const visit = (node: BrowserNode, depth: number): void => {
    const hasChildren = (node.children?.length ?? 0) > 0;
    rows.push({ kind: 'node', key: node.key, node, depth, hasChildren });
    if (!browserNodeOpen(node, expandedNodes, searching)) return;
    for (const child of node.children ?? []) visit(child, depth + 1);
  };
  for (const section of sections) {
    const open = browserSectionOpen(section.key, collapsedSections, searching);
    rows.push({
      kind: 'group',
      key: section.key,
      section,
      depth: 0,
      hasChildren: section.nodes.length > 0,
    });
    if (!open) continue;
    for (const node of section.nodes) visit(node, 1);
  }
  return rows;
}

/** Number of item rows (group headers excluded) in one rendered row list. */
export function browserVisibleNodeCount(rows: readonly BrowserVisibleRow[]): number {
  return rows.reduce((count, row) => count + (row.kind === 'node' ? 1 : 0), 0);
}

export type BrowserMoveDirection = 'down' | 'up';

/**
 * The next active row key for an Up/Down key press.
 *
 * Without an active row Down picks the first visible row and Up picks the last;
 * at either end the selection clamps instead of wrapping. An empty list has no
 * active row.
 */
export function stepBrowserActiveRow(
  rows: readonly { readonly key: string }[],
  activeKey: string | null,
  direction: BrowserMoveDirection,
): string | null {
  if (rows.length === 0) return null;
  const index = activeKey === null ? -1 : rows.findIndex(row => row.key === activeKey);
  if (index < 0) return direction === 'down' ? rows[0].key : rows[rows.length - 1].key;
  const next = direction === 'down'
    ? Math.min(index + 1, rows.length - 1)
    : Math.max(index - 1, 0);
  return rows[next].key;
}

/** The first or last visible row key for Home/End; empty lists have none. */
export function browserEdgeActiveRow(
  rows: readonly { readonly key: string }[],
  edge: 'first' | 'last',
): string | null {
  if (rows.length === 0) return null;
  return edge === 'first' ? rows[0].key : rows[rows.length - 1].key;
}

/** The local expand/collapse target for a Left/Right key on a visible row. */
export interface BrowserToggleTarget {
  readonly kind: 'section' | 'node';
  readonly key: string;
}

/**
 * Which stored expansion flag a Left/Right key would flip on one visible row.
 *
 * `expand` only flips a group/node that is currently stored closed; `collapse`
 * only flips one that is stored open. A leaf has no target, and an already
 * open row returns `null` from `expand` so the caller can move into its first
 * visible child instead. The sets are read, never mutated.
 */
export function browserRowToggleFor(
  row: BrowserVisibleRow,
  direction: 'expand' | 'collapse',
  collapsedSections: ReadonlySet<string>,
  expandedNodes: ReadonlySet<string>,
): BrowserToggleTarget | null {
  if (row.kind === 'group') {
    const collapsed = collapsedSections.has(row.section.key);
    if (direction === 'expand') {
      return collapsed ? { kind: 'section', key: row.section.key } : null;
    }
    return collapsed ? null : { kind: 'section', key: row.section.key };
  }
  if (!row.hasChildren) return null;
  const expanded = expandedNodes.has(row.node.key);
  if (direction === 'expand') {
    return expanded ? null : { kind: 'node', key: row.node.key };
  }
  return expanded ? { kind: 'node', key: row.node.key } : null;
}

/** Whether activating a row dispatches a real host target. */
export function browserNodeIsActionable(node: BrowserNode): boolean {
  return node.command !== undefined
    || node.action !== undefined
    || (node.entityIds?.length ?? 0) > 0;
}

/** The DOM id of a visible row, used by `aria-activedescendant`. */
export function browserRowDomId(index: number): string {
  return `bim-pb-row-${index}`;
}

/** Local expand/collapse sets; never persisted, reset on remount. */
export interface BrowserExpansionState {
  readonly collapsedSections: ReadonlySet<string>;
  readonly expandedNodes: ReadonlySet<string>;
}

function collectExpandableKeys(sections: readonly BrowserSection[]): string[] {
  const keys: string[] = [];
  const visit = (node: BrowserNode): void => {
    if ((node.children?.length ?? 0) === 0) return;
    keys.push(node.key);
    for (const child of node.children ?? []) visit(child);
  };
  for (const section of sections) {
    for (const node of section.nodes) visit(node);
  }
  return keys;
}

/** Expand every category and every node that has children. */
export function expandAllBrowser(sections: readonly BrowserSection[]): BrowserExpansionState {
  return {
    collapsedSections: new Set<string>(),
    expandedNodes: new Set<string>(collectExpandableKeys(sections)),
  };
}

/** Collapse every category and drop every stored node expansion. */
export function collapseAllBrowser(sections: readonly BrowserSection[]): BrowserExpansionState {
  return {
    collapsedSections: new Set<string>(sections.map(section => section.key)),
    expandedNodes: new Set<string>(),
  };
}

/** What a right-click targeted: a category, a node, or blank tree space. */
export type BrowserMenuTarget =
  | { readonly kind: 'section'; readonly key: string }
  | { readonly kind: 'node'; readonly key: string }
  | { readonly kind: 'blank' };

export type BrowserMenuCommand =
  | 'expand-selected'
  | 'collapse-selected'
  | 'expand-all'
  | 'collapse-all';

export interface BrowserMenuItem {
  readonly id: BrowserMenuCommand;
  readonly labelKey: string;
  readonly disabled: boolean;
  /** A separator is drawn above this row. */
  readonly startsGroup: boolean;
}

/**
 * The context-menu rows for a target.
 *
 * Section and node targets get "expand/collapse selected" followed by
 * "expand/collapse all"; blank space only gets the two whole-tree rows. A
 * childless node cannot be expanded or collapsed, so its two selected rows are
 * disabled rather than silently doing nothing.
 */
export function browserMenuItems(
  target: BrowserMenuTarget,
  expandable: boolean,
): readonly BrowserMenuItem[] {
  if (target.kind === 'blank') {
    return [
      { id: 'expand-all', labelKey: 'bim.dock.browser.expand_all', disabled: false, startsGroup: false },
      { id: 'collapse-all', labelKey: 'bim.dock.browser.collapse_all', disabled: false, startsGroup: false },
    ];
  }
  const selectedDisabled = target.kind === 'node' && !expandable;
  return [
    {
      id: 'expand-selected',
      labelKey: 'bim.dock.browser.expand_selected',
      disabled: selectedDisabled,
      startsGroup: false,
    },
    {
      id: 'collapse-selected',
      labelKey: 'bim.dock.browser.collapse_selected',
      disabled: selectedDisabled,
      startsGroup: false,
    },
    { id: 'expand-all', labelKey: 'bim.dock.browser.expand_all', disabled: false, startsGroup: true },
    { id: 'collapse-all', labelKey: 'bim.dock.browser.collapse_all', disabled: false, startsGroup: false },
  ];
}

/**
 * Fallback menu size (CSS px) used when the menu element cannot be measured yet
 * (SSR or a detached ref). The rendered menu is measured through its ref and
 * the measured size wins whenever it is available.
 */
export const BROWSER_MENU_FALLBACK_WIDTH = 132;
export const BROWSER_MENU_FALLBACK_HEIGHT = 112;

export interface BrowserMenuPosition {
  readonly x: number;
  readonly y: number;
}

/**
 * Clamp a fixed-position context menu into the viewport.
 *
 * The left/top corner starts at (x, y); when the menu would overflow the right
 * or bottom edge it slides left/up so the whole menu stays visible. Negative
 * coordinates (or non-finite input) pin to the top/left edge, and a viewport
 * smaller than the menu pins to (0, 0) instead of producing a negative slot.
 */
export function clampMenuPosition(
  x: number,
  y: number,
  menuWidth: number,
  menuHeight: number,
  viewportWidth: number,
  viewportHeight: number,
): BrowserMenuPosition {
  const finite = (value: number): number => (Number.isFinite(value) ? value : 0);
  const width = Math.max(0, finite(menuWidth));
  const height = Math.max(0, finite(menuHeight));
  const maxX = Math.max(0, finite(viewportWidth) - width);
  const maxY = Math.max(0, finite(viewportHeight) - height);
  return {
    x: Math.min(maxX, Math.max(0, finite(x))),
    y: Math.min(maxY, Math.max(0, finite(y))),
  };
}

/** Ctrl+wheel list zoom bounds (font size in CSS px). */
export const BROWSER_FONT_MIN = 8;
export const BROWSER_FONT_MAX = 20;
export const BROWSER_FONT_DEFAULT = 11;

export function clampBrowserFont(fontPx: number): number {
  if (!Number.isFinite(fontPx)) return BROWSER_FONT_DEFAULT;
  return Math.min(BROWSER_FONT_MAX, Math.max(BROWSER_FONT_MIN, Math.round(fontPx)));
}

/** One Ctrl+wheel notch: wheel-up (negative deltaY) enlarges the list. */
export function stepBrowserFont(currentPx: number, deltaY: number): number {
  const current = clampBrowserFont(currentPx);
  if (!Number.isFinite(deltaY) || deltaY === 0) return current;
  return clampBrowserFont(current + (deltaY < 0 ? 1 : -1));
}

export interface BrowserZoomMetrics {
  readonly fontPx: number;
  readonly rowHeightPx: number;
  readonly fontSize: string;
  readonly rowHeight: string;
}

/** Font and row-height metrics derived from one session-local font size. */
export function browserZoomMetrics(fontPx: number): BrowserZoomMetrics {
  const font = clampBrowserFont(fontPx);
  const rowHeightPx = Math.max(16, Math.round(font * 1.8));
  return {
    fontPx: font,
    rowHeightPx,
    fontSize: `${font}px`,
    rowHeight: `${rowHeightPx}px`,
  };
}
