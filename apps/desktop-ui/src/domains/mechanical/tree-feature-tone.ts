// The colour tone of one real mechanical feature token.
//
// This is presentation only: it classifies the operation the feature table
// already reports and never adds an operation that cannot exist. The token
// vocabulary is the same one `featureOperationKey` in `tree.ts` and
// `featureIcon` in `MechanicalTree.tsx` use, plus the aggregate sketch row's
// own `sketch` token. An unknown token stays neutral, so a new row renders with
// the existing ink instead of a guessed colour.
//
// No DOM, IPC, storage or React lives here: the component only reads the class.

/** The tone family of one feature row icon. */
export type TreeFeatureTone =
  | 'sketch'
  | 'add'
  | 'remove'
  | 'modify'
  | 'pattern'
  | 'reference'
  | 'neutral';

/** The base class carried by a feature row's icon. */
export const TREE_FEATURE_ICON_CLASS = 'sw-tree__feature-icon';

/**
 * The tone of a real feature token, or `neutral` for anything else.
 *
 * - additive operations (`extrude`, `revolve`, `loft`, `sweep`, `boolean_union`)
 *   are `add`;
 * - material-removing operations (`boolean_subtract`, `boolean_intersect`,
 *   `hole`) are `remove`;
 * - shape modifiers (`fillet`, `shell`) are `modify`;
 * - `pattern` is its own family;
 * - `sketch` is the aggregate sketch row's real token, and is the only
 *   non-feature token mapped here.
 *
 * `reference` is part of the tone vocabulary for the stylesheet, but no
 * feature token currently claims it, so nothing invents one.
 */
export function treeFeatureTone(token: string): TreeFeatureTone {
  switch (token) {
    case 'extrude':
    case 'revolve':
    case 'loft':
    case 'sweep':
    case 'boolean_union':
      return 'add';
    case 'boolean_subtract':
    case 'boolean_intersect':
    case 'hole':
      return 'remove';
    case 'fillet':
    case 'shell':
      return 'modify';
    case 'pattern':
      return 'pattern';
    case 'sketch':
      return 'sketch';
    default:
      return 'neutral';
  }
}

/** The icon class string for one feature token (`base --tone`). */
export function treeFeatureToneClass(token: string): string {
  return `${TREE_FEATURE_ICON_CLASS} ${TREE_FEATURE_ICON_CLASS}--${treeFeatureTone(token)}`;
}
