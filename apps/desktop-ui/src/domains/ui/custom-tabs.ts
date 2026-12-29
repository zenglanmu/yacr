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
import { BUILT_IN_ADDITIONS_PANEL_SUFFIX, BUILT_IN_ADDITIONS_PANEL_TITLE_KEY, BUILT_IN_ADDITION_ITEM_ID_PREFIX, BUILT_IN_TAB_COMMANDS_MAX, CONTROL_CHARS, CUSTOM_TABS_MAX_COUNT, CUSTOM_TAB_COMMANDS_MAX, CUSTOM_TAB_DEFAULT_NAME_KEY, CUSTOM_TAB_DRAG_MIME, CUSTOM_TAB_ID_PATTERN, CUSTOM_TAB_ID_PREFIX, CUSTOM_TAB_ITEM_ID_PREFIX, CUSTOM_TAB_LABEL_KEY, CUSTOM_TAB_NAME_INVALID_KEY, CUSTOM_TAB_NAME_MAX_LENGTH, CUSTOM_TAB_NAME_REQUIRED_KEY, CUSTOM_TAB_NAME_TOO_LONG_KEY, CUSTOM_TAB_PANEL_TITLE_KEY, EMPTY_ADDITIONS, EMPTY_COMMANDS, EMPTY_STATE, MAX_COMMAND_TOKEN_LENGTH, addCommandToBuiltInTab, addCommandToCustomTab, builtInAdditionsFor, builtInAdditionsTotal, builtInStaticCommandTokens, canMoveBuiltInCommand, canMoveCustomTabCommand, createCustomTab, customTabCatalogEntry, customTabCommandItems, customTabNameErrorKey, customTabRibbonTab, customTabRibbonTabs, deleteCustomTab, emptyCustomTabs, freezeAdditions, freezeStateWithAdditions, freezeTab, isCustomTabCommandToken, isCustomTabId, moveBuiltInCommandInTab, moveCommandInCustomTab, movedCommand, nextCustomTabId, removeCommandFromBuiltInTab, removeCommandFromCustomTab, renameCustomTab } from "./state-id.ts";
import type { BuiltInTabCommandDirection, CustomTab, CustomTabCommandDirection, CustomTabsState } from "./state-id.ts";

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
export { BUILT_IN_ADDITIONS_PANEL_SUFFIX, BUILT_IN_ADDITIONS_PANEL_TITLE_KEY, BUILT_IN_ADDITION_ITEM_ID_PREFIX, BUILT_IN_TAB_COMMANDS_MAX, CUSTOM_TABS_MAX_COUNT, CUSTOM_TAB_COMMANDS_MAX, CUSTOM_TAB_DEFAULT_NAME_KEY, CUSTOM_TAB_DRAG_MIME, CUSTOM_TAB_ID_PREFIX, CUSTOM_TAB_ITEM_ID_PREFIX, CUSTOM_TAB_LABEL_KEY, CUSTOM_TAB_NAME_INVALID_KEY, CUSTOM_TAB_NAME_MAX_LENGTH, CUSTOM_TAB_NAME_REQUIRED_KEY, CUSTOM_TAB_NAME_TOO_LONG_KEY, CUSTOM_TAB_PANEL_TITLE_KEY, addCommandToBuiltInTab, addCommandToCustomTab, builtInAdditionsFor, builtInAdditionsTotal, canMoveBuiltInCommand, canMoveCustomTabCommand, createCustomTab, customTabCatalogEntry, customTabCommandItems, customTabNameErrorKey, customTabRibbonTab, customTabRibbonTabs, deleteCustomTab, emptyCustomTabs, isCustomTabCommandToken, isCustomTabId, moveBuiltInCommandInTab, moveCommandInCustomTab, removeCommandFromBuiltInTab, removeCommandFromCustomTab, renameCustomTab } from "./state-id.ts";
export type { BuiltInTabCommandDirection, CustomTab, CustomTabCommandDirection, CustomTabsState } from "./state-id.ts";
