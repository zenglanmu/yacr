// Local Help Center catalog for the mechanical profile.
//
// Every row is derived from the real command-bearing and action-bearing normal
// ribbon, Simplified CommandManager (one set per mechanical document kind) and
// menu items. The catalog adds nothing of its own: an item with no dispatch
// token (a pending row, a standard-view row) never becomes an entry.
// Deduplication is per dispatch token (`kind` + canonical `value`): the same
// command or action appears once, keeping the first label/icon/hintKey and
// using its source tab/menu labelKey as the category. Normal ribbon rows are
// visited before the Simplified CommandManager, so a shared command keeps its
// normal-ribbon occurrence; the Basic Assembly/Drawing Tools rows all reuse
// existing commands/actions, so only the genuinely new SKETCH row is added.
// Categories reuse the real tab/menu label keys, so the filter list mirrors the
// ribbon and menu rather than a second taxonomy.
//
// Search covers the row's id, label key and dispatch token plus the real
// catalog-backed hint text it displays. A hint key the catalog does not carry
// is hidden by the same rule the dialog uses, so the raw key never matches.
import type { RibbonItem, RibbonTab } from '../../ribbon/ribbon-model.ts';
import type { IconName } from '../../icons.tsx';
import { MECHANICAL_MENU } from './menu.ts';
import {
  MECHANICAL_RIBBON_TABS,
  MECHANICAL_SIMPLIFIED_RIBBON_TABS_BY_KIND,
} from './ribbon.ts';

export type MechanicalHelpKind = 'command' | 'action';

interface MechanicalHelpEntryBase {
  /** The first source row's id (the ribbon row wins over the menu row). */
  readonly id: string;
  /** Catalog key for the row's name. */
  readonly labelKey: string;
  /** Glyph name shared with the source row. */
  readonly icon: IconName;
  /**
   * Catalog key for the item's own limit. The first source row's non-empty
   * `RibbonItem.hintKey` wins; otherwise any labelKey yields the real catalog
   * naming candidate `labelKey + '.hint'` (a label that already ends in
   * `.hint` is kept as-is). A candidate may still be absent from the catalog:
   * visibility is decided by catalog existence, which `mechanicalHelpHintText`
   * applies in the caller by hiding a key the catalog does not carry. The Help
   * Center never invents an entry, adds a catalog key, or backfills a hint
   * from a later duplicate.
   */
  readonly hintKey: string | null;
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

/**
 * One displayed category button.
 *
 * The ribbon and the menu bar both contribute categories; two different
 * source keys can share the same localized label (for example the ribbon and
 * menu "View" tabs). The dialog shows one button per display text and `keys`
 * lists every real source key that button filters.
 */
export interface MechanicalHelpCategoryGroup {
  readonly id: string;
  readonly labelKey: string;
  readonly keys: readonly string[];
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
        const hintKey = mechanicalHelpHintKey(item);
        const base = {
          id: item.id,
          labelKey: item.labelKey,
          icon: item.icon as IconName,
          hintKey,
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
  for (const kind of ['part', 'assembly', 'drawing'] as const) {
    for (const tab of MECHANICAL_SIMPLIFIED_RIBBON_TABS_BY_KIND[kind]) visitTab(tab);
  }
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

/**
 * Every real mechanical command/action row, in normal ribbon, Simplified
 * CommandManager, then menu order.
 */
export const MECHANICAL_HELP_ENTRIES: readonly MechanicalHelpEntry[] = collectEntries();

/** The filter list: all entries, then each source tab/menu in first-use order. */
export const MECHANICAL_HELP_CATEGORIES: readonly MechanicalHelpCategory[] = collectCategories(
  MECHANICAL_HELP_ENTRIES,
);

/**
 * Collapse the category list by **displayed** label, keeping the first key as
 * the button id and preserving first-use order. `all` always stays its own
 * button: it is the unfiltered view, not a real source category. The source
 * entries and their `category` keys are untouched, so the dialog filters the
 * real catalog instead of inventing rows.
 */
export function mechanicalHelpCategoryGroups(
  categories: readonly MechanicalHelpCategory[],
  localize: (key: string) => string,
): readonly MechanicalHelpCategoryGroup[] {
  const groups: MechanicalHelpCategoryGroup[] = [];
  const byDisplay = new Map<string, { id: string; labelKey: string; keys: string[] }>();
  for (const category of categories) {
    if (category.id === MECHANICAL_HELP_ALL) {
      groups.push(Object.freeze({
        id: category.id,
        labelKey: category.labelKey,
        keys: Object.freeze([category.id]),
      }));
      continue;
    }
    const display = localize(category.labelKey);
    const existing = byDisplay.get(display);
    if (existing !== undefined) {
      existing.keys.push(category.id);
      continue;
    }
    const group = { id: category.id, labelKey: category.labelKey, keys: [category.id] };
    byDisplay.set(display, group);
    groups.push(group);
  }
  return Object.freeze(groups.map(group => Object.freeze({
    id: group.id,
    labelKey: group.labelKey,
    keys: Object.freeze([...group.keys]),
  })));
}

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

/**
 * Whether one entry matches a case-insensitive search over its real fields.
 *
 * The displayed hint text counts as a searchable field, but only when the
 * catalog actually carries `hintKey` (`mechanicalHelpHintText` returns null for
 * a missing key). No hint text is hard-coded or invented here: the localizer
 * supplies the real catalog string.
 */
export function mechanicalHelpEntryMatches(
  entry: MechanicalHelpEntry,
  query: string,
  localize: (key: string) => string,
): boolean {
  const needle = query.trim().toLowerCase();
  if (needle.length === 0) return true;
  const label = localize(entry.labelKey).toLowerCase();
  if (label.includes(needle) || entry.search.includes(needle)) return true;
  const hint = mechanicalHelpHintText(localize, entry);
  return hint !== null && hint.toLowerCase().includes(needle);
}

/** Filter the catalog by category id and search text. */
export function filterMechanicalHelpEntries(
  entries: readonly MechanicalHelpEntry[],
  category: string,
  query: string,
  localize: (key: string) => string,
): readonly MechanicalHelpEntry[] {
  const selectedLabel = category === MECHANICAL_HELP_ALL ? null : localize(category);
  return entries.filter(entry => {
    if (
      selectedLabel !== null
      && entry.category !== category
      && localize(entry.category) !== selectedLabel
    ) return false;
    return mechanicalHelpEntryMatches(entry, query, localize);
  });
}

/**
 * The hint catalog key for one source row.
 *
 * An explicit `hintKey` wins; otherwise every label follows the real catalog's
 * `labelKey + '.hint'` naming rule, keeping a label that already ends in
 * `.hint` instead of appending another suffix. The candidate is only a key
 * guess: the caller's `mechanicalHelpHintText` hides it when the catalog does
 * not actually carry that key.
 */
export function mechanicalHelpHintKey(
  item: { readonly labelKey: string; readonly hintKey?: string },
): string | null {
  const own = typeof item.hintKey === 'string' ? item.hintKey.trim() : '';
  if (own.length > 0) return own;
  return item.labelKey.endsWith('.hint') ? item.labelKey : `${item.labelKey}.hint`;
}

/**
 * The visible hint text for one entry, or `null` when the row has no hint or
 * the catalog does not actually carry its key.
 *
 * The localizer returns a missing key unchanged; that identity check hides a
 * missing hint rather than rendering the raw key or leaving a placeholder.
 */
export function mechanicalHelpHintText(
  t: (key: string) => string,
  entry: MechanicalHelpEntry,
): string | null {
  if (entry.hintKey === null) return null;
  const text = t(entry.hintKey);
  return text === entry.hintKey ? null : text;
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
