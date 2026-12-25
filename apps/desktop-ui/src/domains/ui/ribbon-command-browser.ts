// Command browser for the mechanical CommandManager Customize dialog.
//
// Pure data over the same `RibbonTab[]` the dialog receives: no React, no
// command table of its own, no IPC, no storage. Every entry comes from a real
// `RibbonItem` with a `command` or `action` dispatch token and no `pendingKey`;
// split-button variants and panel subgroups are walked too because they are
// real RibbonItems. Deduplication is per `kind` + canonical value, keeping the
// first tab/panel occurrence, whose id/label/icon/category wins. `category` is
// the source tab's `labelKey`, so the row names the real ribbon tab it came
// from instead of a second taxonomy.
//
// Search covers the static fields (id, labelKey, literal label, dispatch token)
// plus the localized label resolved at match time, so switching the catalog
// language updates matching without rebuilding the entry list.
import { panelItems } from '../../ribbon/ribbon-model.ts';
import type { RibbonItem, RibbonTab } from '../../ribbon/ribbon-model.ts';
import type { IconName } from '../../icons.tsx';

export type RibbonCommandBrowserKind = 'command' | 'action';

interface RibbonCommandBrowserBase {
  /** The first source row's id. */
  readonly id: string;
  /** Catalog key for the row's name. */
  readonly labelKey: string;
  /** Literal plugin label, when the source row carried one. */
  readonly label?: string;
  /** Glyph name shared with the source row. */
  readonly icon: IconName;
  /** Source tab `labelKey` of the first occurrence. */
  readonly category: string;
  /** Lower-cased static search text: id, labelKey, literal label, token. */
  readonly search: string;
}

export interface RibbonCommandBrowserCommand extends RibbonCommandBrowserBase {
  readonly kind: 'command';
  readonly command: string;
}

export interface RibbonCommandBrowserAction extends RibbonCommandBrowserBase {
  readonly kind: 'action';
  readonly action: string;
}

export type RibbonCommandBrowserEntry =
  | RibbonCommandBrowserCommand
  | RibbonCommandBrowserAction;

function dispatchOf(
  item: RibbonItem,
): { readonly kind: RibbonCommandBrowserKind; readonly value: string } | null {
  if (item.pendingKey !== undefined) return null;
  if (typeof item.command === 'string') {
    const value = item.command.trim().toUpperCase();
    if (value.length > 0) return { kind: 'command', value };
  }
  if (typeof item.action === 'string') {
    const value = item.action.trim();
    if (value.length > 0) return { kind: 'action', value };
  }
  return null;
}

/**
 * Every real command/action row the passed tabs offer, in tab/panel/item order,
 * deduplicated by kind + value with the first occurrence winning.
 */
export function ribbonCommandEntries(
  tabs: readonly RibbonTab[],
): readonly RibbonCommandBrowserEntry[] {
  const entries: RibbonCommandBrowserEntry[] = [];
  const seen = new Set<string>();
  const visitItem = (item: RibbonItem, category: string): void => {
    const dispatch = dispatchOf(item);
    if (dispatch !== null) {
      const key = `${dispatch.kind}:${dispatch.value}`;
      if (!seen.has(key)) {
        seen.add(key);
        const base = {
          id: item.id,
          labelKey: item.labelKey,
          ...(item.label !== undefined ? { label: item.label } : {}),
          icon: item.icon as IconName,
          category,
          search: [item.id, item.labelKey, item.label ?? '', dispatch.value]
            .join(' ')
            .toLowerCase(),
        };
        entries.push(Object.freeze(dispatch.kind === 'command'
          ? { ...base, kind: 'command' as const, command: dispatch.value }
          : { ...base, kind: 'action' as const, action: dispatch.value }));
      }
    }
    // Split-button caret rows and pending variants are real RibbonItems too;
    // the pending check above is per row, so a wired variant still appears.
    for (const variant of item.variants ?? []) visitItem(variant, category);
  };
  for (const tab of tabs) {
    for (const panel of tab.panels) {
      for (const item of panelItems(panel)) visitItem(item, tab.labelKey);
    }
  }
  return Object.freeze(entries);
}

/** Whether one entry matches a case-insensitive search over its real fields. */
export function ribbonCommandEntryMatches(
  entry: RibbonCommandBrowserEntry,
  query: string,
  localize: (key: string) => string,
): boolean {
  const needle = query.trim().toLowerCase();
  if (needle.length === 0) return true;
  if (entry.search.includes(needle)) return true;
  if (entry.label !== undefined && entry.label.toLowerCase().includes(needle)) return true;
  return localize(entry.labelKey).toLowerCase().includes(needle);
}

/** Filter the collected entries by search text; an empty query keeps the list. */
export function filterRibbonCommandEntries(
  entries: readonly RibbonCommandBrowserEntry[],
  query: string,
  localize: (key: string) => string,
): readonly RibbonCommandBrowserEntry[] {
  if (query.trim().length === 0) return entries;
  return Object.freeze(entries.filter(entry => ribbonCommandEntryMatches(entry, query, localize)));
}

/**
 * Whether one entry's Run button may dispatch.
 *
 * A command goes through the shared admission (`canCommand`, which folds in the
 * live status, pending state and domain). An action is chrome-local and every
 * collected action is a real ribbon token, so it stays enabled.
 */
export function ribbonCommandEntryEnabled(
  entry: RibbonCommandBrowserEntry,
  canCommand: (command: string) => boolean,
): boolean {
  return entry.kind === 'action' ? true : canCommand(entry.command);
}
