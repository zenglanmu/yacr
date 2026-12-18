// Layer row multi-selection: pure set arithmetic over the rows the palette
// shows (and the host layer table's names), with no React, DOM or IPC.
//
// AutoCAD 2024's Layer List Shortcut Menu carries four selection items (Select
// All / Clear All / Select All But Current / Invert Selection). They are only
// honest when the list has a real row selection, so the palette keeps one
// `ReadonlySet<string>` of layer names plus the Shift-click anchor; this module
// owns every transition so the row click and the menu share one rule:
//
//  * plain press selects only that row;
//  * Ctrl/Meta press toggles one row and moves the anchor;
//  * Shift press selects the range from the anchor to the pressed row (with
//    Ctrl/Meta held it adds the range instead of replacing the selection);
//  * the menu's Select All / Clear All / Select All But Current / Invert
//    Selection operate on the rows currently displayed, never on hidden rows.
//
// The selection is a local view: nothing here reads the store or writes the
// drawing, and `pruneLayerSelection` drops names the host no longer lists.
import type { LayerRow } from './layers-wire.ts';

export interface LayerSelection {
  readonly selected: ReadonlySet<string>;
  readonly anchor: string | null;
}

export interface LayerSelectionClick {
  readonly toggle?: boolean;
  readonly range?: boolean;
}

/** A fresh empty selection (the palette's initial value). */
export function emptyLayerSelection(): LayerSelection {
  return { selected: new Set<string>(), anchor: null };
}

/** The displayed rows' names in list order. */
function rowNames(rows: readonly LayerRow[]): string[] {
  return rows.map(row => row.name);
}

/** Every displayed row (Select All). */
export function selectAllLayers(rows: readonly LayerRow[]): ReadonlySet<string> {
  return new Set(rowNames(rows));
}

/** No rows selected (Clear All). */
export function clearLayerSelection(): ReadonlySet<string> {
  return new Set<string>();
}

/** Every displayed row except the drawing's current layer. */
export function selectAllButCurrentLayers(rows: readonly LayerRow[]): ReadonlySet<string> {
  return new Set(rows.filter(row => !row.current).map(row => row.name));
}

/** The complement of the current selection inside the displayed rows. */
export function invertLayerSelection(
  rows: readonly LayerRow[],
  selected: ReadonlySet<string>,
): ReadonlySet<string> {
  return new Set(rows.filter(row => !selected.has(row.name)).map(row => row.name));
}

/** Drop selected names the layer table no longer lists (delete, rename, reload). */
export function pruneLayerSelection(
  selected: ReadonlySet<string>,
  names: Iterable<string>,
): ReadonlySet<string> {
  const keep = new Set(names);
  const next = new Set<string>();
  for (const name of selected) {
    if (keep.has(name)) next.add(name);
  }
  return next;
}

/** Whether two name sets hold exactly the same layers. */
export function sameLayerNameSet(
  selected: ReadonlySet<string>,
  target: ReadonlySet<string>,
): boolean {
  if (selected.size !== target.size) return false;
  for (const name of target) {
    if (!selected.has(name)) return false;
  }
  return true;
}

/** The next selection and anchor after one press on `name` in `rows`. */
export function clickLayerSelection(
  rows: readonly LayerRow[],
  state: LayerSelection,
  name: string,
  click: LayerSelectionClick = {},
): LayerSelection {
  const names = rowNames(rows);
  if (!names.includes(name)) {
    return { selected: new Set(state.selected), anchor: state.anchor };
  }
  if (click.range === true && state.anchor !== null) {
    const from = names.indexOf(state.anchor);
    const to = names.indexOf(name);
    if (from >= 0 && to >= 0) {
      const low = Math.min(from, to);
      const high = Math.max(from, to);
      const next = click.toggle === true ? new Set(state.selected) : new Set<string>();
      for (const entry of names.slice(low, high + 1)) next.add(entry);
      return { selected: next, anchor: state.anchor };
    }
  }
  if (click.toggle === true) {
    const next = new Set(state.selected);
    if (next.has(name)) next.delete(name);
    else next.add(name);
    return { selected: next, anchor: name };
  }
  return { selected: new Set([name]), anchor: name };
}
