// The colour tone of one real mechanical FeatureManager row icon.
//
// Presentation only: the row kind decides the family, except feature rows,
// which keep the operation mapping in `tree-feature-tone.ts`. An unknown kind
// stays neutral so a new host row renders with the current ink instead of a
// guessed colour. No DOM, IPC, storage or React lives here.

import { treeFeatureTone, treeFeatureToneClass } from './tree-feature-tone.ts';
import type { TreeFeatureTone } from './tree-feature-tone.ts';
import type { MechanicalRow } from './tree.ts';

/** The tone family of one real design-tree row icon. */
export type TreeRowTone =
  | 'component'
  | 'mate'
  | 'sketch'
  | 'weldment'
  | 'cutlist'
  | 'body'
  | TreeFeatureTone;

/** The row fields the tone needs; a real `MechanicalRow` satisfies it. */
export type TreeRowToneSource = Pick<MechanicalRow, 'kind' | 'token'>;

/** The base class carried by a non-feature row icon. */
export const TREE_ROW_ICON_CLASS = 'sw-tree__row-icon';

/**
 * The tone of one real row kind, or `neutral` for anything else.
 *
 * - component/mate/sketch/weldment/cutlist/body rows claim their own family;
 * - a feature row delegates to the existing `treeFeatureTone(token)` mapping;
 * - an unknown kind is `neutral` and never invents a family from its token.
 */
export function treeRowTone(row: TreeRowToneSource): TreeRowTone {
  switch (row.kind) {
    case 'feature': return treeFeatureTone(row.token);
    case 'component': return 'component';
    case 'mate': return 'mate';
    case 'sketch': return 'sketch';
    case 'weldment': return 'weldment';
    case 'cutlist': return 'cutlist';
    case 'body': return 'body';
    default: return 'neutral';
  }
}

/**
 * The icon class string for one row.
 *
 * Feature rows keep the existing `sw-tree__feature-icon` base and its operation
 * modifier. Other known rows use `sw-tree__row-icon --<tone>`; unknown kinds use
 * the neutral row class. Raw kind/token text is never interpolated.
 */
export function treeRowToneClass(row: TreeRowToneSource): string {
  if (row.kind === 'feature') return treeFeatureToneClass(row.token);
  return `${TREE_ROW_ICON_CLASS} ${TREE_ROW_ICON_CLASS}--${treeRowTone(row)}`;
}
