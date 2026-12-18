// The Layer Properties Manager's state filter (a local view over the host's
// rows, like the search text and column sort).
//
// AutoCAD groups its layer list with state filters (All / On / Off / Frozen /
// Locked / ...). This build exposes the real stored states the wire already
// carries, never an inferred one: off and frozen are the stored flags (both
// also hide through the visibility path), locked is stored-only, and
// "temporary override" is the host's own per-row override marker.
import type { LayerRow } from './layers-wire.ts';

/** The state filters offered in the toolbar select. */
export type LayerFilterKey = 'all' | 'used' | 'on' | 'off' | 'frozen' | 'locked' | 'overridden';

/** The filters in select order. */
export const LAYER_FILTER_KEYS: readonly LayerFilterKey[] = Object.freeze([
  'all',
  'used',
  'on',
  'off',
  'frozen',
  'locked',
  'overridden',
]);

/** The catalog key naming one filter option. */
export function layerFilterLabelKey(key: LayerFilterKey): string {
  return `layers.filter.${key}`;
}

/** Whether a row matches one state filter. `all` keeps every row. */
export function matchesLayerFilter(row: LayerRow, filter: LayerFilterKey): boolean {
  switch (filter) {
    case 'all': return true;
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
  if (filter === 'all') return rows.length === 0 ? [] : [...rows];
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
