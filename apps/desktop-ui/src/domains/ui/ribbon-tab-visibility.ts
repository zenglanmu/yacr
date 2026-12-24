// CommandManager tab visibility (the shortcut menu's Tabs list).
//
// SolidWorks 2026's CommandManager help describes right-clicking a tab and
// choosing Tabs to check or clear which tabs are shown. The band keeps that
// choice as **session presentation state** (a set of hidden tab ids); it is not
// a document property, not a command and not stored anywhere. These pure rules
// keep the behaviour DOM-free:
//
//   * a hidden id that is not one of the real tabs is simply ignored;
//   * the menu lists every real tab (hidden ones too), so a hidden tab can
//     always be shown again;
//   * hiding the last visible tab is refused — the CommandManager never becomes
//     an empty band.
//
// No command, IPC or storage is involved here.
import type { RibbonTabId } from './ribbon-tab-cycle.ts';

export type { RibbonTabId } from './ribbon-tab-cycle.ts';

/** A real tab the visibility rows can label. */
export interface RibbonTabVisibilityTab extends RibbonTabId {
  readonly labelKey: string;
}

/** A row of the context-menu Tabs list; structural match for `ContextMenuItem`. */
export interface RibbonTabVisibilityItem {
  readonly id: string;
  readonly key: string;
  readonly command: null;
  readonly enabled: boolean;
  readonly checked: boolean;
  readonly pendingKey?: string;
}

/** Stable item-id prefix for the visibility rows. */
export const RIBBON_TAB_VISIBILITY_PREFIX = 'visibility:';

/** The existing catalog sentence used when the last visible tab cannot hide. */
export const RIBBON_TAB_VISIBILITY_PENDING_KEY = 'ribbon.pending.unavailable';

/** The visible tabs, in registered order; unknown hidden ids have no effect. */
export function visibleRibbonTabs<T extends RibbonTabId>(
  tabs: readonly T[],
  hiddenIds: ReadonlySet<string> | null | undefined,
): readonly T[] {
  if (!hiddenIds || hiddenIds.size === 0) return tabs;
  return tabs.filter(tab => !hiddenIds.has(tab.id));
}

/**
 * Toggle one real tab's visibility without mutating `hiddenIds`.
 *
 * Hiding the only visible tab returns `null` (the caller keeps the current
 * state). An unknown id is a no-op that still returns a fresh copy, so the
 * caller can always replace state with a non-null result.
 */
export function toggleRibbonTabVisibility<T extends RibbonTabId>(
  tabs: readonly T[],
  hiddenIds: ReadonlySet<string>,
  id: string,
): ReadonlySet<string> | null {
  const next = new Set(hiddenIds);
  if (!tabs.some(tab => tab.id === id)) return next;
  if (next.has(id)) {
    next.delete(id);
    return next;
  }
  if (visibleRibbonTabs(tabs, next).length <= 1) return null;
  next.add(id);
  return next;
}

/** The stable menu row id for one tab. */
export function ribbonTabVisibilityItemId(tabId: string): string {
  return `${RIBBON_TAB_VISIBILITY_PREFIX}${tabId}`;
}

/** The tab id of a visibility row, or `null` for any other menu row. */
export function ribbonTabIdFromVisibilityItemId(itemId: string): string | null {
  if (!itemId.startsWith(RIBBON_TAB_VISIBILITY_PREFIX)) return null;
  const tabId = itemId.slice(RIBBON_TAB_VISIBILITY_PREFIX.length);
  return tabId.length > 0 ? tabId : null;
}

/**
 * One checkable row per real tab, in registered order.
 *
 * `checked` is the tab's visibility. The row of the last visible tab is
 * disabled (with the existing unavailable sentence) because hiding it would
 * leave the CommandManager with no tabs. Hidden rows stay enabled so every
 * original command remains reachable by showing its tab again.
 */
export function ribbonTabVisibilityItems<T extends RibbonTabVisibilityTab>(
  tabs: readonly T[],
  hiddenIds: ReadonlySet<string>,
): RibbonTabVisibilityItem[] {
  const visibleCount = visibleRibbonTabs(tabs, hiddenIds).length;
  return tabs.map(tab => {
    const checked = !hiddenIds.has(tab.id);
    const enabled = !checked || visibleCount > 1;
    return {
      id: ribbonTabVisibilityItemId(tab.id),
      key: tab.labelKey,
      command: null,
      enabled,
      checked,
      ...(enabled ? {} : { pendingKey: RIBBON_TAB_VISIBILITY_PENDING_KEY }),
    };
  });
}
