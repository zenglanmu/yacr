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

/** The direction the bar moves: up rolls back one more feature. */
export type RollbackDirection = 'up' | 'down';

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
 * The real `ROLLBACK <order>` / `ROLLFORWARD` line for moving the bar one step,
 * or `null` when the move is unavailable or an order is unusable.
 *
 * - `up`: roll back one more feature. The bar stops after the base feature
 *   (`barAfter <= 1` is the boundary, since the base feature stays applied).
 * - `down`: roll forward one feature. Reaching the end clears the marker with
 *   `ROLLFORWARD`; every earlier step re-rolls back to the target feature order.
 *
 * The index arithmetic assumes `features` is in ascending `order`, which is
 * what the host projection provides and what `rollbackBarAfter` validates.
 */
export function rollbackBarCommand(
  features: readonly MechanicalRow[],
  barAfter: number,
  direction: RollbackDirection,
): string | null {
  if (features.length === 0) return null;
  if (!Number.isSafeInteger(barAfter) || barAfter < 0 || barAfter > features.length) return null;
  if (!features.every(row => usableOrder(row) !== null)) return null;
  if (direction === 'up') {
    if (barAfter <= 1) return null;
    const target = features[barAfter - 2];
    const order = target === undefined ? null : usableOrder(target);
    return order === null ? null : featureRollbackCommand(order);
  }
  if (direction !== 'down') return null;
  if (barAfter >= features.length) return null;
  if (barAfter + 1 >= features.length) return featureRollforwardCommand();
  const target = features[barAfter];
  const order = target === undefined ? null : usableOrder(target);
  return order === null ? null : featureRollbackCommand(order);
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
