// The Layer Properties Manager's filter model: AutoCAD 2024's seven predefined
// filters plus this build's own stored-state filters, all a local view over the
// host's rows (like the search text and column sort).
//
// The predefined block follows the official order and labels exactly: All,
// All non-Xref Layers, All Used Layers, Xref, Xref Overrides, Viewport
// Overrides, Unreconciled New Layers. Only the predicates the host actually
// models are enabled:
//   * All, All Used Layers (the host's `used` projection);
//   * All non-Xref Layers and Xref (the stored xref-dependent layer-table flag,
//     `xrefDependent`; a host that predates the field reports no row as xref);
//   * Viewport Overrides (the host's per-viewport freeze maps: a layer frozen
//     in at least one paper viewport of any layout, `viewportOverridden`).
// Xref Overrides (no separate per-layer xref override record) and Unreconciled
// New Layers (no layer notification/reconciliation state) stay disabled pending
// placeholders — never a click that promises a filter the host cannot evaluate.
//
// The secondary group keeps the real stored states the wire carries: off and
// frozen are the stored flags (both also hide through the visibility path),
// locked is stored-only, and "temporary override" is the host's own per-row
// override marker. Nothing is inferred.
import type { LayerRow } from './layers-wire.ts';

/** The building-block filters offered in the panel. */
export type LayerFilterKey =
  | 'all'
  | 'non_xref'
  | 'used'
  | 'xref'
  | 'viewport_overrides'
  | 'on'
  | 'off'
  | 'frozen'
  | 'locked'
  | 'overridden';

/**
 * The real (runnable) filters in presentation order: the official predefined
 * entries this build can evaluate, then the secondary state group.
 */
export const LAYER_FILTER_KEYS: readonly LayerFilterKey[] = Object.freeze([
  'all',
  'non_xref',
  'used',
  'xref',
  'viewport_overrides',
  'on',
  'off',
  'frozen',
  'locked',
  'overridden',
]);

/** The secondary "this build's state filters" group, in presentation order. */
export const LAYER_STATE_FILTER_KEYS: readonly LayerFilterKey[] = Object.freeze([
  'on',
  'off',
  'frozen',
  'locked',
  'overridden',
]);

/** One predefined filter entry in the pane's top block. */
export interface LayerPredefinedFilter {
  /** Stable entry id (also the pending contract key when disabled). */
  readonly id: string;
  /** The filter key for a runnable entry; `null` for a disabled placeholder. */
  readonly key: LayerFilterKey | null;
  /** The catalog key for the official label. */
  readonly labelKey: string;
  /** Whether this build can honestly evaluate the filter. */
  readonly enabled: boolean;
  /** Present when disabled: the catalog key naming why it cannot run. */
  readonly pendingKey?: string;
  /** Optional explanatory hint rendered as the button title. */
  readonly hintKey?: string;
}

/**
 * AutoCAD 2024's seven predefined filters, in official order.
 *
 * `non_xref` and `xref` read the host's stored xref-dependent layer flag;
 * `viewport_overrides` reads the host's per-viewport freeze maps. The two
 * entries the host has no data for stay disabled with their pending sentence.
 */
export const LAYER_PREDEFINED_FILTERS: readonly LayerPredefinedFilter[] = Object.freeze([
  Object.freeze({
    id: 'all',
    key: 'all',
    labelKey: 'layers.filter.all',
    enabled: true,
  }),
  Object.freeze({
    id: 'non_xref',
    key: 'non_xref',
    labelKey: 'layers.filter.non_xref',
    enabled: true,
    hintKey: 'layers.filter.non_xref_hint',
  }),
  Object.freeze({
    id: 'used',
    key: 'used',
    labelKey: 'layers.filter.used',
    enabled: true,
  }),
  Object.freeze({
    id: 'xref',
    key: 'xref',
    labelKey: 'layers.filter.xref',
    enabled: true,
    hintKey: 'layers.filter.xref_hint',
  }),
  Object.freeze({
    id: 'xref_overrides',
    key: null,
    labelKey: 'layers.filter.xref_overrides',
    enabled: false,
    pendingKey: 'layers.filter.pending.xref_overrides',
  }),
  Object.freeze({
    id: 'viewport_overrides',
    key: 'viewport_overrides',
    labelKey: 'layers.filter.viewport_overrides',
    enabled: true,
    hintKey: 'layers.filter.viewport_overrides_hint',
  }),
  Object.freeze({
    id: 'unreconciled_new',
    key: null,
    labelKey: 'layers.filter.unreconciled_new',
    enabled: false,
    pendingKey: 'layers.filter.pending.unreconciled_new',
  }),
]);

/**
 * Which kind of filter row the Filter List Shortcut Menu is acting on. The
 * official menu's Rename / Delete / Properties entries address "the selected
 * layer filter", and what that means differs per kind: a predefined entry is
 * built in, a state entry is this build's local view, and only a session user
 * (property) filter is real stored data the menu may edit.
 */
export type LayerFilterKind = 'predefined' | 'state' | 'user';

/**
 * Whether `key` is one of the official predefined filters this build evaluates
 * (the pane's first block). Every other key in `LAYER_FILTER_KEYS` belongs to
 * this build's own state group, not to the official seven.
 */
export function isPredefinedFilterKey(key: LayerFilterKey): boolean {
  return LAYER_PREDEFINED_FILTERS.some(entry => entry.key !== null && entry.key === key);
}

/** The catalog key naming one filter option. */
export function layerFilterLabelKey(key: LayerFilterKey): string {
  return `layers.filter.${key}`;
}

/** Whether a row matches one state filter. */
export function matchesLayerFilter(row: LayerRow, filter: LayerFilterKey): boolean {
  switch (filter) {
    case 'all': return true;
    // The stored xref-dependent layer-table flag. An older host that omits the
    // field reports `false`, so every row stays non-xref (never guessed).
    case 'non_xref': return row.xrefDependent !== true;
    case 'xref': return row.xrefDependent === true;
    // A paper viewport's own layer override map stores `true` = frozen there.
    case 'viewport_overrides': return row.viewportOverridden === true;
    // AutoCAD's predefined "All Used Layers": the host's usage projection, never
    // inferred from visibility or stored flags.
    case 'used': return row.used === true;
    case 'on': return row.off !== true && row.frozen !== true;
    case 'off': return row.off === true;
    case 'frozen': return row.frozen === true;
    case 'locked': return row.locked === true;
    case 'overridden': return row.overridden === true;
    default: return true;
  }
}

/**
 * Apply one state filter to a row list. The input array is never mutated; an
 * unknown filter (a stale persisted value) falls back to `all` rather than
 * hiding every row.
 */
export function filterLayersByState(rows: readonly LayerRow[], filter: LayerFilterKey): LayerRow[] {
  if (filter === 'all') return [...rows];
  if (!(LAYER_FILTER_KEYS as readonly string[]).includes(filter)) return [...rows];
  return rows.filter(row => matchesLayerFilter(row, filter));
}

/**
 * Invert a filtered view against the full host list (AutoCAD's "Invert filter"
 * checkbox). The result keeps the host's original order and every row the view
 * did not match; the inputs are never mutated. Matching is by layer name because
 * the layer table's names are unique keys.
 */
export function invertLayerRows(all: readonly LayerRow[], shown: readonly LayerRow[]): LayerRow[] {
  if (shown.length === 0) return all.length === 0 ? [] : [...all];
  const kept = new Set(shown.map(row => row.name));
  return all.filter(row => !kept.has(row.name));
}

// The session-only user property filters live in their own model/store module;
// re-exported here so callers of the filter model find the row matcher and
// session store from one import surface.
export {
  filterLayersByUserFilter,
  matchesUserFilter,
  sharedUserFilterStore,
} from './layer-user-filter.ts';
export type {
  LayerFilterCondition,
  LayerUserFilter,
  LayerUserFilterRow,
} from './layer-user-filter.ts';
