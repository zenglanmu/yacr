// Pure model for the Project Browser's 2026 interactions.
//
// Everything here is plain data: the eight fixed tabs, the tab -> category
// mapping, match highlighting, the rendered row order used by keyboard
// navigation, expand/collapse-all state, the context menu rows and the
// Ctrl+wheel list zoom. No React, no DOM and no host calls live here, which is
// what lets the Node contract test exercise every interaction without a
// renderer.
//
// Search scope: a non-empty query searches **every category regardless of the
// active tab** (the 2026 behavior: search runs across all tabs and highlights
// matches at every hierarchy level). Results keep the fixed category order and
// only categories with hits are rendered; switching tabs leaves the result set
// unchanged because search mode takes precedence over the active tab. An empty
// query falls back to the active tab's categories and the stored expansion
// state. Matches are highlighted in the row label of every visible level.
import { filterBrowserTree } from './dock-model.ts';
import type { BrowserNode, BrowserSection, BrowserTranslate } from './dock-model.ts';

/** Stable ids of the eight always-present project-browser tabs. */
export type BrowserTabId =
  | 'all'
  | 'views'
  | 'legends'
  | 'schedules'
  | 'sheets'
  | 'families'
  | 'groups'
  | 'links';

export interface BrowserTab {
  readonly id: BrowserTabId;
  /** Catalog key of the tab label. */
  readonly labelKey: string;
  /** Section keys this tab shows; `null` means every category ("All"). */
  readonly sectionKeys: readonly string[] | null;
}

/**
 * The eight fixed tabs, in the reference's 2026 order. Dynamic tabs
 * (panel schedules, reports, parts) are not modelled because the host reports
 * no rows for them.
 */
export const BROWSER_TABS: readonly BrowserTab[] = Object.freeze<BrowserTab[]>([
  { id: 'all', labelKey: 'bim.dock.tabs.all', sectionKeys: null },
  { id: 'views', labelKey: 'bim.dock.tabs.views', sectionKeys: Object.freeze(['views']) },
  { id: 'legends', labelKey: 'bim.dock.tabs.legends', sectionKeys: Object.freeze(['legends']) },
  { id: 'schedules', labelKey: 'bim.dock.tabs.schedules', sectionKeys: Object.freeze(['schedules']) },
  { id: 'sheets', labelKey: 'bim.dock.tabs.sheets', sectionKeys: Object.freeze(['sheets']) },
  { id: 'families', labelKey: 'bim.dock.tabs.families', sectionKeys: Object.freeze(['families']) },
  { id: 'groups', labelKey: 'bim.dock.tabs.groups', sectionKeys: Object.freeze(['groups']) },
  { id: 'links', labelKey: 'bim.dock.tabs.links', sectionKeys: Object.freeze(['links']) },
]);

/** "All" is first in the reference and stays the default tab. */
export const DEFAULT_BROWSER_TAB: BrowserTabId = 'all';

/** The categories one tab displays; "All" passes the whole tree through. */
export function sectionsForTab(
  sections: readonly BrowserSection[],
  tab: BrowserTabId,
): readonly BrowserSection[] {
  if (tab === 'all') return sections;
  const entry = BROWSER_TABS.find(candidate => candidate.id === tab);
  const keys = entry?.sectionKeys ?? [];
  return sections.filter(section => keys.includes(section.key));
}

/**
 * The categories one browser view renders for the current tab and query.
 *
 * A non-empty query searches every category ("search works in all tabs"), in
 * the fixed category order and without the empty categories; the query wins
 * over the active tab so switching tabs cannot hide or add results. An empty
 * query shows the active tab's categories, which restores the pre-search
 * view.
 */
export function browserSectionsForView(
  sections: readonly BrowserSection[],
  tab: BrowserTabId,
  query: string,
  t: BrowserTranslate = key => key,
): readonly BrowserSection[] {
  if (query.trim() === '') return sectionsForTab(sections, tab);
  return filterBrowserTree(sections, query, t);
}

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
export interface BrowserVisibleRow {
  readonly key: string;
  readonly node: BrowserNode;
  readonly depth: number;
  readonly hasChildren: boolean;
}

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
    rows.push({ key: node.key, node, depth, hasChildren });
    if (!browserNodeOpen(node, expandedNodes, searching)) return;
    for (const child of node.children ?? []) visit(child, depth + 1);
  };
  for (const section of sections) {
    if (!browserSectionOpen(section.key, collapsedSections, searching)) continue;
    for (const node of section.nodes) visit(node, 0);
  }
  return rows;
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
