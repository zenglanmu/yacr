// CommandManager tab order (the shortcut menu's Move Tab Left/Right rows).
//
// SolidWorks 2026's CommandManager lets a user right-click a tab and move it
// one place left or right. The band keeps that choice as **session presentation
// state**: an ordered list of real tab ids owned by `ribbon-display-store`, not
// a document property, not a command and not stored anywhere. These pure rules
// keep the behaviour DOM-free:
//
//   * only real tab ids in the saved order count; unknown and duplicate ids are
//     ignored;
//   * real tabs the saved order does not mention are appended in registration
//     order, so registering a new tab never loses it;
//   * a move produces the complete real id order (easy to keep in the store) or
//     `null` when the tab is unknown or already at that end.
//
// Visibility (the hidden set and the last-visible guard) is a separate module
// and is never touched here. No command, IPC or storage is involved.
import type { RibbonTabId } from './ribbon-tab-cycle.ts';

export type RibbonTabMoveDirection = 'left' | 'right';

/** Stable menu row ids for the two move actions. */
export const RIBBON_TAB_ORDER_LEFT_ITEM_ID = 'ribbon-tab-order-left';
export const RIBBON_TAB_ORDER_RIGHT_ITEM_ID = 'ribbon-tab-order-right';

/** The catalog keys naming the two move actions. */
export const RIBBON_TAB_ORDER_LEFT_KEY = 'ribbon.move_tab_left';
export const RIBBON_TAB_ORDER_RIGHT_KEY = 'ribbon.move_tab_right';

/** One menu row of the order section; structural match for `ContextMenuItem`. */
export interface RibbonTabOrderItem {
  readonly id: string;
  readonly key: string;
  readonly command: null;
  readonly enabled: boolean;
}

/**
 * The real tabs in the saved order.
 *
 * Known order ids come first in that order; unknown and duplicate ids are
 * ignored; every real tab the order does not mention is appended in
 * registration order. An empty/absent order returns the registration order.
 * The inputs are never modified.
 */
export function orderedRibbonTabs<T extends RibbonTabId>(
  tabs: readonly T[],
  order: readonly string[] | null | undefined,
): readonly T[] {
  if (!order || order.length === 0) return tabs;
  const byId = new Map<string, T>();
  for (const tab of tabs) {
    if (!byId.has(tab.id)) byId.set(tab.id, tab);
  }
  const ordered: T[] = [];
  const seen = new Set<string>();
  for (const id of order) {
    if (seen.has(id)) continue;
    const tab = byId.get(id);
    if (!tab) continue;
    seen.add(id);
    ordered.push(tab);
  }
  for (const tab of tabs) {
    if (seen.has(tab.id)) continue;
    seen.add(tab.id);
    ordered.push(tab);
  }
  return ordered;
}

/**
 * Move one real tab one place left/right and return the complete real id order.
 *
 * Unknown ids and moves past either end return `null`; the caller keeps the
 * current state. The complete order is returned so the store can keep one
 * normalised list instead of patching a partial one. Neither input is modified.
 */
export function moveRibbonTabOrder<T extends RibbonTabId>(
  tabs: readonly T[],
  order: readonly string[] | null | undefined,
  id: string,
  direction: RibbonTabMoveDirection,
): readonly string[] | null {
  const current = orderedRibbonTabs(tabs, order).map(tab => tab.id);
  const index = current.indexOf(id);
  if (index < 0) return null;
  const target = direction === 'left' ? index - 1 : index + 1;
  if (target < 0 || target >= current.length) return null;
  const next = current.slice();
  next.splice(index, 1);
  next.splice(target, 0, id);
  return next;
}

/** The direction named by a move-row id, or `null` for any other menu row. */
export function ribbonTabOrderDirection(itemId: string): RibbonTabMoveDirection | null {
  if (itemId === RIBBON_TAB_ORDER_LEFT_ITEM_ID) return 'left';
  if (itemId === RIBBON_TAB_ORDER_RIGHT_ITEM_ID) return 'right';
  return null;
}

/**
 * The two move rows for the right-clicked tab.
 *
 * A row is enabled only when `moveRibbonTabOrder` can actually move that tab;
 * the first tab cannot move left, the last cannot move right, and an unknown
 * tab disables both. The rows are actions, not checkable states, and carry no
 * command.
 */
export function ribbonTabOrderItems<T extends RibbonTabId>(
  tabs: readonly T[],
  order: readonly string[] | null | undefined,
  id: string,
): RibbonTabOrderItem[] {
  return [
    {
      id: RIBBON_TAB_ORDER_LEFT_ITEM_ID,
      key: RIBBON_TAB_ORDER_LEFT_KEY,
      command: null,
      enabled: moveRibbonTabOrder(tabs, order, id, 'left') !== null,
    },
    {
      id: RIBBON_TAB_ORDER_RIGHT_ITEM_ID,
      key: RIBBON_TAB_ORDER_RIGHT_KEY,
      command: null,
      enabled: moveRibbonTabOrder(tabs, order, id, 'right') !== null,
    },
  ];
}
