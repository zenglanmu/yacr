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
import { panelItems } from '../../ribbon/ribbon-model.ts';

/** One user-defined CommandManager tab. */
export interface CustomTab {
  readonly id: string;
  readonly name: string;
  readonly commands: readonly string[];
}

/**
 * The published custom-tab state: the user's custom tabs plus the commands
 * appended to built-in tabs.
 *
 * `additions` maps a built-in tab id to its appended command tokens in
 * display order (initially insertion order; `moveBuiltInCommandInTab`
 * reorders them). Unknown ids and absent keys mean no additions. The static
 * rows of a built-in tab are never edited: additions only append one extra
 * panel at render time (see `withBuiltInAdditions`).
 */
export interface CustomTabsState {
  readonly tabs: readonly CustomTab[];
  readonly additions: Readonly<Record<string, readonly string[]>>;
}

/** Prefix of every generated custom tab id (`custom-<n>`). */
export const CUSTOM_TAB_ID_PREFIX = 'custom-';

/** Maximum number of custom tabs. */
export const CUSTOM_TABS_MAX_COUNT = 8;

/** Maximum number of characters in a tab name. */
export const CUSTOM_TAB_NAME_MAX_LENGTH = 40;

/** Maximum number of commands on one custom tab. */
export const CUSTOM_TAB_COMMANDS_MAX = 32;

/** Maximum number of appended commands on one built-in tab. */
export const BUILT_IN_TAB_COMMANDS_MAX = 16;

/** Panel title key of the appended-commands panel on a built-in tab. */
export const BUILT_IN_ADDITIONS_PANEL_TITLE_KEY = 'ribbon.customize_builtin_panel';

/** Suffix of the appended-commands panel id on a built-in tab. */
export const BUILT_IN_ADDITIONS_PANEL_SUFFIX = '.custom_additions';

/** Stable item-id prefix for a built-in tab's appended command button. */
export const BUILT_IN_ADDITION_ITEM_ID_PREFIX = 'builtin-addition.';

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

const EMPTY_ADDITIONS: Readonly<Record<string, readonly string[]>> = Object.freeze({});
const EMPTY_COMMANDS: readonly string[] = Object.freeze([]);
const EMPTY_STATE: CustomTabsState = Object.freeze({
  tabs: Object.freeze([]),
  additions: EMPTY_ADDITIONS,
});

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

function freezeAdditions(
  additions: Readonly<Record<string, readonly string[]>> | undefined | null,
): Readonly<Record<string, readonly string[]>> {
  if (additions === undefined || additions === null) return EMPTY_ADDITIONS;
  const entries: Array<readonly [string, readonly string[]]> = [];
  for (const tabId of Object.keys(additions)) {
    const commands = additions[tabId];
    if (!Array.isArray(commands) || commands.length === 0) continue;
    entries.push([tabId, Object.freeze([...commands])]);
  }
  if (entries.length === 0) return EMPTY_ADDITIONS;
  return Object.freeze(Object.fromEntries(entries));
}

function freezeStateWithAdditions(
  tabs: readonly CustomTab[],
  additions: Readonly<Record<string, readonly string[]>> | undefined | null,
): CustomTabsState {
  return Object.freeze({
    tabs: Object.freeze(tabs.map(freezeTab)),
    additions: freezeAdditions(additions),
  });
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
  return freezeStateWithAdditions([...state.tabs, tab], state.additions);
}

/** Rename one custom tab; unknown ids and invalid names return `null`. */
export function renameCustomTab(state: CustomTabsState, id: string, name: string): CustomTabsState | null {
  if (typeof name !== 'string' || customTabNameErrorKey(name) !== null) return null;
  if (!state.tabs.some(tab => tab.id === id)) return null;
  return freezeStateWithAdditions(state.tabs.map(tab => (tab.id === id ? { ...tab, name } : tab)), state.additions);
}

/** Delete one custom tab; an unknown id returns `null`. */
export function deleteCustomTab(state: CustomTabsState, id: string): CustomTabsState | null {
  if (!state.tabs.some(tab => tab.id === id)) return null;
  return freezeStateWithAdditions(state.tabs.filter(tab => tab.id !== id), state.additions);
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
  return freezeStateWithAdditions(state.tabs.map(entry => (
    entry.id === id ? { ...entry, commands: [...entry.commands, command] } : entry
  )), state.additions);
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
  return freezeStateWithAdditions(state.tabs.map(entry => (
    entry.id === id ? { ...entry, commands } : entry
  )), state.additions);
}

/** Direction of one custom-tab command step (`up` = toward index 0). */
export type CustomTabCommandDirection = 'up' | 'down';

/**
 * Move one array entry from `from` to `to`, where `to` is the final index of
 * the moved entry. Refuses non-integer or out-of-range indices, `from === to`
 * and empty arrays with `null`; the input array is never mutated.
 */
function movedCommand(
  commands: readonly string[],
  from: number,
  to: number,
): readonly string[] | null {
  const length = commands.length;
  if (!Number.isInteger(from) || !Number.isInteger(to)) return null;
  if (from < 0 || from >= length || to < 0 || to >= length) return null;
  if (from === to) return null;
  const next = [...commands];
  const [moved] = next.splice(from, 1);
  next.splice(to, 0, moved);
  return next;
}

/**
 * Whether the command at `index` can take one step in `direction`.
 *
 * Used by the dialog to disable the first row's Move Up and the last row's
 * Move Down. Unknown tabs, non-integer or out-of-range indices return `false`;
 * an empty command list has no movable row.
 */
export function canMoveCustomTabCommand(
  state: CustomTabsState,
  tabId: string,
  index: number,
  direction: CustomTabCommandDirection,
): boolean {
  const tab = state.tabs.find(entry => entry.id === tabId);
  if (!tab) return false;
  if (!Number.isInteger(index) || index < 0 || index >= tab.commands.length) return false;
  return direction === 'up' ? index > 0 : index < tab.commands.length - 1;
}

/**
 * Move the command at `from` to `to` inside one custom tab.
 *
 * Unknown ids, non-integer indices, out-of-range indices, `from === to` and an
 * empty command list all return `null`, so the caller keeps the current state.
 * Otherwise the command is removed from `from` and inserted at `to`, producing
 * a fresh frozen state; every other tab, the additions map and the input state
 * are left untouched. The direction of the index shift does not matter: `to`
 * is always the final index of the moved command.
 */
export function moveCommandInCustomTab(
  state: CustomTabsState,
  tabId: string,
  from: number,
  to: number,
): CustomTabsState | null {
  const tab = state.tabs.find(entry => entry.id === tabId);
  if (!tab) return null;
  const commands = movedCommand(tab.commands, from, to);
  if (commands === null) return null;
  return freezeStateWithAdditions(state.tabs.map(entry => (
    entry.id === tabId ? { ...entry, commands } : entry
  )), state.additions);
}

/** The appended command tokens of one built-in tab (empty when there are none). */
export function builtInAdditionsFor(state: CustomTabsState, tabId: string): readonly string[] {
  const commands = state.additions?.[tabId];
  return Array.isArray(commands) && commands.length > 0 ? commands : EMPTY_COMMANDS;
}

/** Direction of one built-in-tab command step (`up` = toward index 0). */
export type BuiltInTabCommandDirection = 'up' | 'down';

/**
 * Whether the appended command at `index` of a built-in tab can take one step
 * in `direction`.
 *
 * Mirrors `canMoveCustomTabCommand` for the `additions` map: unknown or custom
 * tab ids, non-integer or out-of-range indices and a tab with no appended
 * commands all return `false`.
 */
export function canMoveBuiltInCommand(
  state: CustomTabsState,
  tabId: string,
  index: number,
  direction: BuiltInTabCommandDirection,
): boolean {
  if (typeof tabId !== 'string' || tabId.length === 0 || isCustomTabId(tabId)) return false;
  const commands = builtInAdditionsFor(state, tabId);
  if (!Number.isInteger(index) || index < 0 || index >= commands.length) return false;
  return direction === 'up' ? index > 0 : index < commands.length - 1;
}

/**
 * Move the appended command at `from` to `to` inside one built-in tab.
 *
 * Unknown or custom tab ids, a tab with no additions, non-integer indices,
 * out-of-range indices, `from === to` and an empty list all return `null`, so
 * the caller keeps the current state. Otherwise the token is removed from
 * `from` and inserted at `to` (`to` is always the final index), producing a
 * fresh frozen state; custom tabs, the other additions keys and the input
 * state is left untouched. Tokens the current catalog does not know still
 * move, matching the custom-tab reorder and the render-time filtering.
 */
export function moveBuiltInCommandInTab(
  state: CustomTabsState,
  tabId: string,
  from: number,
  to: number,
): CustomTabsState | null {
  if (typeof tabId !== 'string' || tabId.length === 0 || isCustomTabId(tabId)) return null;
  const current = builtInAdditionsFor(state, tabId);
  if (current.length === 0) return null;
  const commands = movedCommand(current, from, to);
  if (commands === null) return null;
  return freezeStateWithAdditions(state.tabs, {
    ...(state.additions ?? EMPTY_ADDITIONS),
    [tabId]: commands,
  });
}

/** The total number of appended commands across every built-in tab. */
export function builtInAdditionsTotal(state: CustomTabsState): number {
  let total = 0;
  for (const tabId of Object.keys(state.additions ?? {})) {
    total += builtInAdditionsFor(state, tabId).length;
  }
  return total;
}

/**
 * Append one command token to a built-in tab.
 *
 * `null` for an invalid token, an empty or custom tab id, a duplicate token
 * already appended to that tab, or the 16-command per-tab cap. The token must
 * still exist in the current catalog to render; unknown tokens are kept in the
 * data and filtered at render time, matching custom tabs. Never mutates the
 * input state; every other field is carried over.
 */
export function addCommandToBuiltInTab(
  state: CustomTabsState,
  tabId: string,
  command: string,
): CustomTabsState | null {
  if (!isCustomTabCommandToken(command)) return null;
  if (typeof tabId !== 'string' || tabId.length === 0 || isCustomTabId(tabId)) return null;
  const current = builtInAdditionsFor(state, tabId);
  if (current.includes(command)) return null;
  if (current.length >= BUILT_IN_TAB_COMMANDS_MAX) return null;
  return freezeStateWithAdditions(state.tabs, {
    ...(state.additions ?? EMPTY_ADDITIONS),
    [tabId]: [...current, command],
  });
}

/**
 * Remove one command token from a built-in tab.
 *
 * Returns `null` when the tab has no such appended token. Removing the last
 * token drops the tab's key from `additions`.
 */
export function removeCommandFromBuiltInTab(
  state: CustomTabsState,
  tabId: string,
  command: string,
): CustomTabsState | null {
  const current = builtInAdditionsFor(state, tabId);
  if (!current.includes(command)) return null;
  const remaining = current.filter(entry => entry !== command);
  const additions: Record<string, readonly string[]> = {};
  for (const id of Object.keys(state.additions ?? {})) {
    if (id !== tabId) additions[id] = builtInAdditionsFor(state, id);
  }
  if (remaining.length > 0) additions[tabId] = remaining;
  return freezeStateWithAdditions(state.tabs, additions);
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

/**
 * Every command token a built-in tab's static rows already dispatch, normalized
 * like the command browser (trimmed, upper-cased, pending rows excluded).
 */
function builtInStaticCommandTokens(tab: RibbonTab): Set<string> {
  const tokens = new Set<string>();
  const visit = (item: RibbonItem): void => {
    if (item.pendingKey === undefined && typeof item.command === 'string') {
      const value = item.command.trim().toUpperCase();
      if (value.length > 0) tokens.add(value);
    }
    for (const variant of item.variants ?? []) visit(variant);
  };
  for (const panel of tab.panels) {
    for (const item of panelItems(panel)) visit(item);
  }
  return tokens;
}

function builtInAdditionItems(
  tab: RibbonTab,
  commands: readonly string[],
  catalog: readonly CommandCatalogEntry[],
  staticTokens: ReadonlySet<string>,
): readonly RibbonItem[] {
  const byId = new Map<string, CommandCatalogEntry>(catalog.map(entry => [entry.id, entry]));
  const seen = new Set<string>();
  const items: RibbonItem[] = [];
  for (const token of commands) {
    if (seen.has(token)) continue;
    const entry = byId.get(token);
    if (!entry) continue;
    const normalized = entry.id.trim().toUpperCase();
    if (staticTokens.has(normalized)) continue;
    seen.add(token);
    items.push(Object.freeze({
      id: `${BUILT_IN_ADDITION_ITEM_ID_PREFIX}${tab.id}.${entry.id}`,
      labelKey: entry.labelKey,
      icon: entry.icon,
      command: entry.id,
      large: true,
    }));
  }
  return Object.freeze(items);
}

/**
 * Apply the stored built-in-tab additions to the registered ribbon tabs.
 *
 * Every built-in tab with at least one renderable appended command gains one
 * extra panel at the end of `panels` (`<tabId>.custom_additions`). The tab
 * object's other fields and its id stay unchanged, so hidden sets, saved order,
 * keyboard cycling and the floating store keep addressing the same tab. Tokens
 * the catalog does not know are filtered out, and a token already dispatched by
 * the tab's static rows is skipped so a command never renders twice. Custom
 * tabs pass through untouched. The input tabs are never mutated.
 */
export function withBuiltInAdditions(
  tabs: readonly RibbonTab[],
  additions: Readonly<Record<string, readonly string[]>> | undefined | null,
  catalog: readonly CommandCatalogEntry[],
): readonly RibbonTab[] {
  if (additions === undefined || additions === null) return Object.freeze([...tabs]);
  const next = tabs.map(tab => {
    if (isCustomTabId(tab.id)) return tab;
    const commands = additions[tab.id];
    if (!Array.isArray(commands) || commands.length === 0) return tab;
    const items = builtInAdditionItems(tab, commands, catalog, builtInStaticCommandTokens(tab));
    if (items.length === 0) return tab;
    const panel: RibbonPanel = Object.freeze({
      id: `${tab.id}${BUILT_IN_ADDITIONS_PANEL_SUFFIX}`,
      titleKey: BUILT_IN_ADDITIONS_PANEL_TITLE_KEY,
      items,
    });
    return Object.freeze({
      ...tab,
      panels: Object.freeze([...tab.panels, panel]),
    });
  });
  return Object.freeze(next);
}
