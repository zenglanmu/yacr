// The design-tree rollback bar: pure placement and movement logic.
//
// The host projection is the authority. Feature rows carry their real
// evaluation `order`, and `status === 'rolled_back'` means the feature sits
// after the rollback marker (the host rule is `feature.order > mark.order`).
// Every feature that is not rolled back is above the bar. The bar therefore
// sits after the last non-rolled-back feature and before the first rolled-back
// feature; with no rolled-back feature it sits after every feature, and with no
// feature rows there is no bar.
//
// The host already returns the feature rows in evaluation order. This module
// still verifies that order is strictly ascending (and that no non-rolled-back
// row follows a rolled-back one) before placing a bar, so a projection it
// cannot interpret yields `null` instead of a guessed position.
//
// This module is pure: no DOM, no IPC, no storage. It never reorders or mutates
// the feature list, and every command it returns is built through the existing
// `featureRollbackCommand`/`featureRollforwardCommand` builders.

import type { MechanicalRow } from './tree.ts';
import { featureRollbackCommand, featureRollforwardCommand } from './tree.ts';
import type { ContextMenuModel, ContextMenuItem } from '../../commands/context-menu.ts';

/** The direction the bar moves: up rolls back one more feature. */
export type RollbackDirection = 'up' | 'down';

/** One rendered feature row's vertical extent, in viewport CSS px. */
export interface RollbackRowBand {
  readonly top: number;
  readonly bottom: number;
}

function usableOrder(row: MechanicalRow): number | null {
  const order = row.order;
  return typeof order === 'number' && Number.isSafeInteger(order) && order >= 0 ? order : null;
}

/**
 * How many feature rows sit before the rollback bar, or `null` when there is
 * no feature row (or the rows cannot be interpreted safely).
 *
 * The feature list is expected in the host's evaluation order; orders must be
 * strictly ascending non-negative safe integers. The status rule is the host's:
 * non-rolled-back rows precede rolled-back rows.
 */
export function rollbackBarAfter(features: readonly MechanicalRow[]): number | null {
  if (features.length === 0) return null;
  let previousOrder: number | null = null;
  let firstRolledBack = -1;
  for (let index = 0; index < features.length; index += 1) {
    const row = features[index];
    const order = usableOrder(row);
    if (order === null) return null;
    if (previousOrder !== null && order <= previousOrder) return null;
    previousOrder = order;
    if (row.status === 'rolled_back') {
      if (firstRolledBack === -1) firstRolledBack = index;
    } else if (firstRolledBack !== -1) {
      // A non-rolled-back feature after a rolled-back one contradicts the
      // host's status rule; refuse to place a bar we cannot trust.
      return null;
    }
  }
  return firstRolledBack === -1 ? features.length : firstRolledBack;
}

/**
 * The real `ROLLBACK <order>` / `ROLLFORWARD` line for moving the bar to any
 * target position, or `null` when the move is unavailable.
 *
 * `currentAfter` and `targetAfter` are the number of feature rows applied
 * before the bar. A target of `1` keeps the base feature applied; a target of
 * `features.length` clears the marker with `ROLLFORWARD`; every target between
 * them re-rolls back to the order of the feature at `targetAfter - 1`. Moving
 * to the current position, addressing an index outside the legal range, or
 * reading any unusable order returns `null`. The input rows are never changed.
 */
export function rollbackBarMoveCommand(
  features: readonly MechanicalRow[],
  currentAfter: number,
  targetAfter: number,
): string | null {
  if (features.length === 0) return null;
  if (!Number.isSafeInteger(currentAfter) || currentAfter < 0 || currentAfter > features.length) {
    return null;
  }
  if (!Number.isSafeInteger(targetAfter) || targetAfter < 1 || targetAfter > features.length) {
    return null;
  }
  if (!features.every(row => usableOrder(row) !== null)) return null;
  if (targetAfter === currentAfter) return null;
  if (targetAfter === features.length) return featureRollforwardCommand();
  const target = features[targetAfter - 1];
  const order = target === undefined ? null : usableOrder(target);
  return order === null ? null : featureRollbackCommand(order);
}

/**
 * The one-step keyboard command: the same target helper, one position away.
 *
 * - `up`: roll back one more feature. The bar stops after the base feature
 *   (`barAfter <= 1` is the boundary, since the base feature stays applied).
 * - `down`: roll forward one feature. Reaching the end clears the marker with
 *   `ROLLFORWARD`; every earlier step re-rolls back to the target feature order.
 */
export function rollbackBarCommand(
  features: readonly MechanicalRow[],
  barAfter: number,
  direction: RollbackDirection,
): string | null {
  if (direction === 'up') return rollbackBarMoveCommand(features, barAfter, barAfter - 1);
  if (direction === 'down') return rollbackBarMoveCommand(features, barAfter, barAfter + 1);
  return null;
}

/**
 * The bar target for a pointer y over the rendered feature rows.
 *
 * Each band is one real feature-row rectangle in tree order. Rows whose
 * vertical center lies above the pointer count as applied above the bar; the
 * result is clamped to `1..bands.length` so the base feature always stays
 * applied. Non-finite coordinates, empty bands, an inverted/zero-height row or
 * rows that do not run strictly top-to-bottom return `null` instead of a guess.
 */
export function rollbackBarTargetAfter(
  pointerY: number,
  bands: readonly (RollbackRowBand | null | undefined)[],
): number | null {
  if (!Number.isFinite(pointerY) || bands.length === 0) return null;
  let previousCenter: number | null = null;
  let rowsAbove = 0;
  for (const band of bands) {
    if (!band) return null;
    if (!Number.isFinite(band.top) || !Number.isFinite(band.bottom)) return null;
    if (band.bottom <= band.top) return null;
    const center = (band.top + band.bottom) / 2;
    if (previousCenter !== null && center <= previousCenter) return null;
    previousCenter = center;
    if (center < pointerY) rowsAbove += 1;
  }
  return Math.min(Math.max(rowsAbove, 1), bands.length);
}

/** The rollback bar menu's one section id (stable: tests key on it). */
export const ROLLBACK_BAR_MENU_SECTION = 'rollback-bar';

/** The rollback bar menu's item ids, in rendering order. */
export const ROLLBACK_BAR_MENU_ITEMS = Object.freeze({
  rollback: 'rollback-bar.rollback',
  rollforward: 'rollback-bar.rollforward',
  rollforwardEnd: 'rollback-bar.rollforward_end',
});

/**
 * Build the rollback bar's shortcut menu from the complete feature projection.
 *
 * Every item is always present with its real command (or `null`); an item the
 * current position cannot address is disabled instead of hidden. `null`
 * `currentAfter` (no bar position) disables every item.
 */
export function buildRollbackBarMenu(
  features: readonly MechanicalRow[],
  currentAfter: number | null,
): ContextMenuModel {
  const current = currentAfter !== null && Number.isSafeInteger(currentAfter) ? currentAfter : null;
  const rollback = current === null ? null : rollbackBarMoveCommand(features, current, current - 1);
  const rollforward = current === null ? null : rollbackBarMoveCommand(features, current, current + 1);
  const rollforwardEnd = current === null
    ? null
    : rollbackBarMoveCommand(features, current, features.length);
  const items: ContextMenuItem[] = [
    {
      id: ROLLBACK_BAR_MENU_ITEMS.rollback,
      key: 'mechanical.tree.rollback',
      command: rollback,
      enabled: rollback !== null,
    },
    {
      id: ROLLBACK_BAR_MENU_ITEMS.rollforward,
      key: 'mechanical.tree.rollforward',
      command: rollforward,
      enabled: rollforward !== null,
    },
    {
      id: ROLLBACK_BAR_MENU_ITEMS.rollforwardEnd,
      key: 'mechanical.tree.rollforward_end',
      command: rollforwardEnd,
      enabled: rollforwardEnd !== null,
    },
  ];
  return { sections: [{ id: ROLLBACK_BAR_MENU_SECTION, items }] };
}

/**
 * The command to dispatch for one rollback bar menu item, or `null` when the
 * item is unknown, disabled, or carries no real command.
 */
export function rollbackBarMenuCommand(
  itemId: string,
  features: readonly MechanicalRow[],
  currentAfter: number | null,
): string | null {
  const item = buildRollbackBarMenu(features, currentAfter).sections
    .flatMap(section => section.items)
    .find(entry => entry.id === itemId);
  if (!item || item.enabled !== true || item.command === null) return null;
  return item.command;
}

/**
 * The visible index at which the bar may be rendered, or `null` when a filter
 * hides any feature row.
 *
 * The bar is positioned from the complete feature list. A filtered view that
 * omits even one feature could hide the real insertion point, so the bar is
 * simply not rendered there; the move commands still operate on the complete
 * list and can never fall through to the filtered subset.
 */
export function rollbackBarVisibleIndex(
  features: readonly MechanicalRow[],
  visible: readonly MechanicalRow[],
  barAfter: number,
): number | null {
  if (features.length === 0) return null;
  if (!Number.isSafeInteger(barAfter) || barAfter < 0 || barAfter > features.length) return null;
  if (visible.length !== features.length) return null;
  for (let index = 0; index < features.length; index += 1) {
    if (visible[index] !== features[index]) return null;
  }
  return barAfter;
}
