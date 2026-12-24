// The FeatureManager feature-row delete confirmation target.
//
// The row shortcut menu and the floating context toolbar no longer dispatch
// `FEATUREDELETE` directly. They first resolve one usable order here, open the
// confirmation modal, and only its confirm button rebuilds the command with
// `featureDeleteCommand` and sends it through the shared `cad_command` funnel.
// A body row or malformed order yields no target, so no dialog opens and no
// command can be fabricated.
import type { MechanicalRow } from './tree.ts';
import { featureDeleteCommand } from './feature-ops.ts';

export interface FeatureDeleteTarget {
  /** The feature row the confirmation names. */
  readonly row: MechanicalRow;
  /** The non-negative feature order the command will address. */
  readonly order: number;
  /** The exact delete line the confirmation would dispatch. */
  readonly command: string;
}

/** Resolve a row into the one delete target its order can address. */
export function featureDeleteTarget(row: MechanicalRow): FeatureDeleteTarget | null {
  const order = row.order;
  if (typeof order !== 'number' || !Number.isSafeInteger(order) || order < 0) return null;
  const command = featureDeleteCommand(order);
  if (command === null) return null;
  return { row, order, command };
}
