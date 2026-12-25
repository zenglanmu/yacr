// Local Help Center catalog for the mechanical profile.
//
// Every row is derived from the real command-bearing and action-bearing ribbon
// and menu items. The catalog adds nothing of its own: an item with no
// dispatch token (a pending row, a standard-view row) never becomes an entry.
// Deduplication is per dispatch token (`kind` + canonical `value`): the same
// command or action appears once, keeping the first label/icon and using its
// source tab/menu labelKey as the category. Categories reuse the real tab/menu
// label keys, so the filter list mirrors the ribbon and menu rather than a
// second taxonomy.
import type { RibbonItem, RibbonTab } from '../../ribbon/ribbon-model.ts';
import type { IconName } from '../../icons.tsx';
import { MECHANICAL_MENU } from './menu.ts';
import { MECHANICAL_RIBBON_TABS } from './ribbon.ts';

export type MechanicalHelpKind = 'command' | 'action';

interface MechanicalHelpEntryBase {
  /** The first source row's id (the ribbon row wins over the menu row). */
  readonly id: string;
  /** Catalog key for the row's name. */
  readonly labelKey: string;
  /** Glyph name shared with the source row. */
  readonly icon: IconName;
  /** The source tab/menu labelKey of the first occurrence. */
  readonly category: string;
  /** Lower-cased static search text: id, label key and dispatch token. */
  readonly search: string;
}

export interface MechanicalHelpCommandEntry extends MechanicalHelpEntryBase {
  readonly kind: 'command';
  readonly command: string;
}

export interface MechanicalHelpActionEntry extends MechanicalHelpEntryBase {
  readonly kind: 'action';
  readonly action: string;
}

export type MechanicalHelpEntry = MechanicalHelpCommandEntry | MechanicalHelpActionEntry;

export interface MechanicalHelpCategory {
  readonly id: string;
  readonly labelKey: string;
}

/** The category id that shows every entry. */
export const MECHANICAL_HELP_ALL = 'all';

function dispatchOf(item: RibbonItem): { readonly kind: MechanicalHelpKind; readonly value: string } | null {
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

function collectEntries(): readonly MechanicalHelpEntry[] {
  const entries: MechanicalHelpEntry[] = [];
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
          icon: item.icon as IconName,
          category,
          search: [item.id, item.labelKey, dispatch.value].join(' ').toLowerCase(),
        };
        entries.push(Object.freeze(dispatch.kind === 'command'
          ? { ...base, kind: 'command' as const, command: dispatch.value }
          : { ...base, kind: 'action' as const, action: dispatch.value }));
      }
    }
    // A split button's caret rows are real RibbonItems too: the shared File
    // panel's EXPORT formats, Plot > Capture and Clean Screen's on/off rows.
    for (const variant of item.variants ?? []) visitItem(variant, category);
  };
  const visitTab = (tab: RibbonTab): void => {
    for (const panel of tab.panels) {
      for (const item of panel.items) {
        visitItem(item, tab.labelKey);
      }
    }
  };
  for (const tab of MECHANICAL_RIBBON_TABS) visitTab(tab);
  for (const tab of MECHANICAL_MENU) visitTab(tab);
  return Object.freeze(entries);
}

function collectCategories(entries: readonly MechanicalHelpEntry[]): readonly MechanicalHelpCategory[] {
  const all: MechanicalHelpCategory = Object.freeze({
    id: MECHANICAL_HELP_ALL,
    labelKey: 'mechanical.help.category.all',
  });
  const categories: MechanicalHelpCategory[] = [];
  const seen = new Set<string>();
  for (const entry of entries) {
    if (seen.has(entry.category)) continue;
    seen.add(entry.category);
    categories.push(Object.freeze({ id: entry.category, labelKey: entry.category }));
  }
  return Object.freeze([all, ...categories]);
}

/** Every real mechanical command/action row, in ribbon then menu order. */
export const MECHANICAL_HELP_ENTRIES: readonly MechanicalHelpEntry[] = collectEntries();

/** The filter list: all entries, then each source tab/menu in first-use order. */
export const MECHANICAL_HELP_CATEGORIES: readonly MechanicalHelpCategory[] = collectCategories(
  MECHANICAL_HELP_ENTRIES,
);

const BY_DISPATCH: ReadonlyMap<string, MechanicalHelpEntry> = (() => {
  const index = new Map<string, MechanicalHelpEntry>();
  for (const entry of MECHANICAL_HELP_ENTRIES) {
    index.set(
      `${entry.kind}:${entry.kind === 'command' ? entry.command : entry.action}`,
      entry,
    );
  }
  return index;
})();

function normalizeValue(kind: MechanicalHelpKind, raw: unknown): string | null {
  if (typeof raw !== 'string') return null;
  const value = kind === 'command' ? raw.trim().toUpperCase() : raw.trim();
  return value.length === 0 ? null : value;
}

/** The entry for one dispatch token, or `null` when the token has no real row. */
export function mechanicalHelpEntryFor(kind: MechanicalHelpKind, raw: unknown): MechanicalHelpEntry | null {
  if (kind !== 'command' && kind !== 'action') return null;
  const value = normalizeValue(kind, raw);
  return value === null ? null : BY_DISPATCH.get(`${kind}:${value}`) ?? null;
}

/** Whether one entry matches a case-insensitive search over its real fields. */
export function mechanicalHelpEntryMatches(
  entry: MechanicalHelpEntry,
  query: string,
  localize: (key: string) => string,
): boolean {
  const needle = query.trim().toLowerCase();
  if (needle.length === 0) return true;
  const label = localize(entry.labelKey).toLowerCase();
  return label.includes(needle) || entry.search.includes(needle);
}

/** Filter the catalog by category id and search text. */
export function filterMechanicalHelpEntries(
  entries: readonly MechanicalHelpEntry[],
  category: string,
  query: string,
  localize: (key: string) => string,
): readonly MechanicalHelpEntry[] {
  return entries.filter(entry => {
    if (category !== MECHANICAL_HELP_ALL && entry.category !== category) return false;
    return mechanicalHelpEntryMatches(entry, query, localize);
  });
}

/**
 * Whether a row's Run button may dispatch.
 *
 * A command goes through the shared admission (`canCommand`, which already
 * folds in the live status, pending state and domain). A shell action is
 * chrome-local and every collected action is a real menu token, so it stays
 * enabled.
 */
export function mechanicalHelpEntryEnabled(
  entry: MechanicalHelpEntry,
  canCommand: (command: string) => boolean,
): boolean {
  return entry.kind === 'action' ? true : canCommand(entry.command);
}
