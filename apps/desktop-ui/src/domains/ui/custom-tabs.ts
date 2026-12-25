// CommandManager custom tabs: pure data model.
//
// SolidWorks 2026 lets a user add a custom CommandManager tab from the
// Customize dialog (New Tab), rename it (Rename Tab) and fill it with command
// buttons dragged from the Commands page. This build keeps that data as
// chrome-local presentation state persisted by `custom-tabs-store.ts` under one
// versioned key; it is never a document property, a CAD command or IPC state.
//
// The helpers follow the immutable-publication contract of the other ribbon
// stores: every accepted edit returns a fresh frozen state and leaves its input
// untouched; a refused edit returns `null` and the caller keeps the current
// state.
//
// Scope rules:
//   * at most 8 custom tabs, each with at most 32 commands;
//   * a tab name is 1..40 characters, has no control characters and no leading
//     or trailing whitespace (`customTabNameErrorKey` maps the refusal to a
//     catalog key);
//   * commands are stored under their catalog dispatch token; duplicates inside
//     one tab are refused, while a token the current catalog does not know is
//     kept in the data and simply skipped at render time (a catalog change
//     never crashes the band);
//   * a new tab id is `custom-<n>`, the smallest integer above every existing
//     custom id, so it never collides with a live tab. The dialog also drops
//     the deleted id from the layout stores, so a later reuse cannot inherit a
//     stale hidden/order entry.
//
// Rendering is catalog-driven: each row comes from `COMMAND_CATALOG` (labelKey,
// icon, command token) and becomes a large button with text. Tokens that are
// not in the catalog are filtered out at render time, and no panel is produced
// for a tab with no known command.
import type { CommandCatalogEntry } from '../../commands/catalog-entry.ts';
import type { RibbonItem, RibbonPanel, RibbonTab } from '../../ribbon/ribbon-model.ts';

/** One user-defined CommandManager tab. */
export interface CustomTab {
  readonly id: string;
  readonly name: string;
  readonly commands: readonly string[];
}

/** The published custom-tab state. */
export interface CustomTabsState {
  readonly tabs: readonly CustomTab[];
}

/** Prefix of every generated custom tab id (`custom-<n>`). */
export const CUSTOM_TAB_ID_PREFIX = 'custom-';

/** Maximum number of custom tabs. */
export const CUSTOM_TABS_MAX_COUNT = 8;

/** Maximum number of characters in a tab name. */
export const CUSTOM_TAB_NAME_MAX_LENGTH = 40;

/** Maximum number of commands on one custom tab. */
export const CUSTOM_TAB_COMMANDS_MAX = 32;

/** Catalog keys for the name-validation branches. */
export const CUSTOM_TAB_NAME_REQUIRED_KEY = 'ribbon.customize_tab_name_required';
export const CUSTOM_TAB_NAME_INVALID_KEY = 'ribbon.customize_tab_name_invalid';
export const CUSTOM_TAB_NAME_TOO_LONG_KEY = 'ribbon.customize_tab_name_too_long';

/** Catalog key of the default name a newly created tab receives. */
export const CUSTOM_TAB_DEFAULT_NAME_KEY = 'ribbon.custom_tab_default_name';

/** Synthetic catalog key a custom tab carries for the shared label helpers. */
export const CUSTOM_TAB_LABEL_KEY = 'ribbon.custom_tab_label';

/** Panel title key of a custom tab's command panel. */
export const CUSTOM_TAB_PANEL_TITLE_KEY = 'ribbon.customize_commands_tab';

/** Stable item-id prefix for a custom-tab command button. */
export const CUSTOM_TAB_ITEM_ID_PREFIX = 'custom-tab.';

/** HTML5 drag payload carrying a command token from the Commands page to a tab. */
export const CUSTOM_TAB_DRAG_MIME = 'application/x-yacr-custom-tab-command';

const CONTROL_CHARS = /[\u0000-\u001f\u007f]/;
const CUSTOM_TAB_ID_PATTERN = /^custom-(\d+)$/;
const MAX_COMMAND_TOKEN_LENGTH = 120;

const EMPTY_STATE: CustomTabsState = Object.freeze({ tabs: Object.freeze([]) });

/** The empty custom-tab state (no custom tabs). */
export function emptyCustomTabs(): CustomTabsState {
  return EMPTY_STATE;
}

/** Why a candidate tab name cannot be used, or `null` when it can. */
export function customTabNameErrorKey(name: string): string | null {
  if (typeof name !== 'string' || name.length === 0 || name.trim().length === 0) {
    return CUSTOM_TAB_NAME_REQUIRED_KEY;
  }
  if (CONTROL_CHARS.test(name) || name !== name.trim()) {
    return CUSTOM_TAB_NAME_INVALID_KEY;
  }
  if (Array.from(name).length > CUSTOM_TAB_NAME_MAX_LENGTH) {
    return CUSTOM_TAB_NAME_TOO_LONG_KEY;
  }
  return null;
}

/** Whether an id has the generated `custom-<n>` shape. */
export function isCustomTabId(id: string): boolean {
  return typeof id === 'string' && CUSTOM_TAB_ID_PATTERN.test(id);
}

/** Whether a stored dispatch token has an acceptable shape. */
export function isCustomTabCommandToken(command: string): boolean {
  return typeof command === 'string'
    && command.length > 0
    && command.length <= MAX_COMMAND_TOKEN_LENGTH
    && command === command.trim()
    && !CONTROL_CHARS.test(command);
}

function freezeTab(tab: CustomTab): CustomTab {
  return Object.freeze({
    id: tab.id,
    name: tab.name,
    commands: Object.freeze([...tab.commands]),
  });
}

function freezeState(tabs: readonly CustomTab[]): CustomTabsState {
  return Object.freeze({ tabs: Object.freeze(tabs.map(freezeTab)) });
}

function nextCustomTabId(tabs: readonly CustomTab[]): string {
  let highest = 0;
  for (const tab of tabs) {
    const match = CUSTOM_TAB_ID_PATTERN.exec(tab.id);
    if (match !== null) highest = Math.max(highest, Number(match[1]));
  }
  return `${CUSTOM_TAB_ID_PREFIX}${highest + 1}`;
}

/**
 * Create a custom tab at the end of the list (the right side of the strip).
 *
 * Returns `null` for an invalid name or when the 8-tab limit is reached. The
 * new tab starts with no commands.
 */
export function createCustomTab(state: CustomTabsState, name: string): CustomTabsState | null {
  if (typeof name !== 'string' || customTabNameErrorKey(name) !== null) return null;
  if (state.tabs.length >= CUSTOM_TABS_MAX_COUNT) return null;
  const tab: CustomTab = { id: nextCustomTabId(state.tabs), name, commands: [] };
  return freezeState([...state.tabs, tab]);
}

/** Rename one custom tab; unknown ids and invalid names return `null`. */
export function renameCustomTab(state: CustomTabsState, id: string, name: string): CustomTabsState | null {
  if (typeof name !== 'string' || customTabNameErrorKey(name) !== null) return null;
  if (!state.tabs.some(tab => tab.id === id)) return null;
  return freezeState(state.tabs.map(tab => (tab.id === id ? { ...tab, name } : tab)));
}

/** Delete one custom tab; an unknown id returns `null`. */
export function deleteCustomTab(state: CustomTabsState, id: string): CustomTabsState | null {
  if (!state.tabs.some(tab => tab.id === id)) return null;
  return freezeState(state.tabs.filter(tab => tab.id !== id));
}

/**
 * Append one command token to a custom tab.
 *
 * Invalid tokens, unknown tabs, duplicate tokens and the 32-command cap all
 * return `null`. The token must still exist in the current catalog to render;
 * that lookup happens at render time, not here.
 */
export function addCommandToCustomTab(
  state: CustomTabsState,
  id: string,
  command: string,
): CustomTabsState | null {
  if (!isCustomTabCommandToken(command)) return null;
  const tab = state.tabs.find(entry => entry.id === id);
  if (!tab) return null;
  if (tab.commands.includes(command)) return null;
  if (tab.commands.length >= CUSTOM_TAB_COMMANDS_MAX) return null;
  return freezeState(state.tabs.map(entry => (
    entry.id === id ? { ...entry, commands: [...entry.commands, command] } : entry
  )));
}

/** Remove the command at `index` from a custom tab; bad ids/indices return `null`. */
export function removeCommandFromCustomTab(
  state: CustomTabsState,
  id: string,
  index: number,
): CustomTabsState | null {
  const tab = state.tabs.find(entry => entry.id === id);
  if (!tab) return null;
  if (!Number.isInteger(index) || index < 0 || index >= tab.commands.length) return null;
  const commands = tab.commands.filter((_, at) => at !== index);
  return freezeState(state.tabs.map(entry => (
    entry.id === id ? { ...entry, commands } : entry
  )));
}

/** The catalog entry for one stored token, or `null` when the catalog lacks it. */
export function customTabCatalogEntry(
  token: string,
  catalog: readonly CommandCatalogEntry[],
): CommandCatalogEntry | null {
  for (let index = catalog.length - 1; index >= 0; index -= 1) {
    if (catalog[index].id === token) return catalog[index];
  }
  return null;
}

/**
 * The catalog-backed buttons of one custom tab.
 *
 * Stored tokens the current catalog does not know are dropped (the data is
 * kept); repeated tokens render once. Every button is a large button with text
 * and dispatches its catalog command token through the shared ribbon funnel.
 */
export function customTabCommandItems(
  tab: CustomTab,
  catalog: readonly CommandCatalogEntry[],
): readonly RibbonItem[] {
  // Last occurrence wins, matching `command-suggestions`' catalog map.
  const byId = new Map<string, CommandCatalogEntry>(catalog.map(entry => [entry.id, entry]));
  const seen = new Set<string>();
  const items: RibbonItem[] = [];
  for (const token of tab.commands) {
    if (seen.has(token)) continue;
    const entry = byId.get(token);
    if (!entry) continue;
    seen.add(token);
    items.push(Object.freeze({
      id: `${CUSTOM_TAB_ITEM_ID_PREFIX}${tab.id}.${entry.id}`,
      labelKey: entry.labelKey,
      icon: entry.icon,
      command: entry.id,
      large: true,
    }));
  }
  return Object.freeze(items);
}

/** One custom tab as a real ribbon tab (one "Commands" panel of its buttons). */
export function customTabRibbonTab(
  tab: CustomTab,
  catalog: readonly CommandCatalogEntry[],
): RibbonTab {
  const items = customTabCommandItems(tab, catalog);
  const panels: readonly RibbonPanel[] = items.length === 0
    ? Object.freeze([])
    : Object.freeze([Object.freeze({
      id: `${CUSTOM_TAB_ITEM_ID_PREFIX}${tab.id}.panel`,
      titleKey: CUSTOM_TAB_PANEL_TITLE_KEY,
      items,
    })]);
  return Object.freeze({
    id: tab.id,
    labelKey: CUSTOM_TAB_LABEL_KEY,
    label: tab.name,
    panels,
  });
}

/** Every custom tab as a ribbon tab, in saved order. */
export function customTabRibbonTabs(
  tabs: readonly CustomTab[],
  catalog: readonly CommandCatalogEntry[],
): readonly RibbonTab[] {
  return Object.freeze(tabs.map(tab => customTabRibbonTab(tab, catalog)));
}
