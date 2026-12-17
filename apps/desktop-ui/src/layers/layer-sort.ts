// Column sorting for the Layer Properties Manager table.
//
// Pure data + comparators (no JSX, no React, no DOM), the same shape
// `layer-attributes.ts` uses for the row's attribute surface: the palette keeps
// a **local view** sort over the rows the host answered and never writes the
// layer table or sends an IPC request for it, so the comparator rules live here
// and are unit-tested without a window.
//
// The column keys are the table's own columns (the trailing actions cell has no
// key and is never sortable). Click-stepping is the spreadsheet/AutoCAD model:
// an inactive column sorts ascending, a second press reverses it, and a third
// press returns the list to the host's own order (no sort). Ties always keep
// the host's order because the sort uses the engine's stable sort.
//
// Comparator rules (ascending; `desc` reverses the order except that empty
// strings stay last so a missing attribute never jumps to the top):
//   * name           case-insensitive lexicographic;
//   * current        the current layer first (`true` before `false`);
//   * visible        layers that are on before layers that are off;
//   * frozen         thawed before frozen;
//   * locked         unlocked before locked;
//   * plot           plottable before not plottable;
//   * color          indexed (ACI) colors by index first, then `#rrggbb`;
//   * linetype / lineweight / transparency
//                    case-insensitive strings, empty last.
import type { LayerRow } from './layers.ts';

/** The table columns that can carry a sort, in table order. */
export type LayerSortKey =
  | 'current'
  | 'name'
  | 'visible'
  | 'frozen'
  | 'locked'
  | 'color'
  | 'linetype'
  | 'lineweight'
  | 'transparency'
  | 'plot';

/** The two sort directions. */
export type LayerSortDirection = 'asc' | 'desc';

/** One active sort: a column plus a direction. `null` means the host's order. */
export interface LayerSort {
  readonly key: LayerSortKey;
  readonly direction: LayerSortDirection;
}

/** Every sortable column, in the order the table shows them. */
export const LAYER_SORT_KEYS: readonly LayerSortKey[] = Object.freeze([
  'current',
  'name',
  'visible',
  'frozen',
  'locked',
  'color',
  'linetype',
  'lineweight',
  'transparency',
  'plot',
]);

/** Whether `value` is a sortable column key. */
export function isLayerSortKey(value: unknown): value is LayerSortKey {
  return typeof value === 'string' && (LAYER_SORT_KEYS as readonly string[]).includes(value);
}

/**
 * The next sort after pressing `key`: unsorted -> ascending -> descending ->
 * unsorted, and pressing a different column starts that column ascending.
 */
export function nextSort(current: LayerSort | null | undefined, key: LayerSortKey): LayerSort | null {
  if (!current || current.key !== key) return { key, direction: 'asc' };
  if (current.direction === 'asc') return { key, direction: 'desc' };
  return null;
}

/** The catalog key naming this column's state (unsorted, ascending, descending). */
export function sortStateKey(sort: LayerSort | null | undefined, key: LayerSortKey): string {
  if (!sort || sort.key !== key) return 'layers.sort.none';
  return sort.direction === 'asc' ? 'layers.sort.ascending' : 'layers.sort.descending';
}

/** The catalog key naming what pressing this column will do next. */
export function sortActionKey(sort: LayerSort | null | undefined, key: LayerSortKey): string {
  if (!sort || sort.key !== key) return 'layers.sort.to_ascending';
  return sort.direction === 'asc' ? 'layers.sort.to_descending' : 'layers.sort.to_none';
}

function foldText(value: unknown): string {
  return typeof value === 'string' ? value.trim().toLowerCase() : '';
}

function compareText(left: string, right: string): number {
  if (left === right) return 0;
  return left < right ? -1 : 1;
}

/** Case-insensitive strings with an empty value always last (even on `desc`). */
function compareEmptyLast(left: string, right: string, direction: LayerSortDirection): number {
  if (!left && !right) return 0;
  if (!left) return 1;
  if (!right) return -1;
  const order = compareText(left, right);
  return direction === 'desc' ? -order : order;
}

function flip(order: number, direction: LayerSortDirection): number {
  return direction === 'desc' ? -order : order;
}

function compareCurrent(a: LayerRow, b: LayerRow): number {
  if (a.current === b.current) return 0;
  return a.current ? -1 : 1;
}

function compareVisible(a: LayerRow, b: LayerRow): number {
  if (a.visible === b.visible) return 0;
  return a.visible ? -1 : 1;
}

function compareFrozen(a: LayerRow, b: LayerRow): number {
  if (a.frozen === b.frozen) return 0;
  return a.frozen ? 1 : -1;
}

function compareLocked(a: LayerRow, b: LayerRow): number {
  if (a.locked === b.locked) return 0;
  return a.locked ? 1 : -1;
}

function comparePlot(a: LayerRow, b: LayerRow): number {
  if (a.plottable === b.plottable) return 0;
  return a.plottable ? -1 : 1;
}

/** Indexed (ACI) colors first by index, then true colors by `#rrggbb`. */
function compareColor(a: LayerRow, b: LayerRow): number {
  const aciA = typeof a.color?.aci === 'number' ? a.color.aci : null;
  const aciB = typeof b.color?.aci === 'number' ? b.color.aci : null;
  if (aciA !== null && aciB !== null) {
    if (aciA !== aciB) return aciA - aciB;
  } else if (aciA !== null || aciB !== null) {
    return aciA !== null ? -1 : 1;
  }
  const rgbA = foldText(a.color?.rgb);
  const rgbB = foldText(b.color?.rgb);
  if (!rgbA && !rgbB) return 0;
  if (!rgbA) return 1;
  if (!rgbB) return -1;
  return compareText(rgbA, rgbB);
}

/**
 * Ordering of two rows for one column and direction.
 *
 * Returns a negative number when `a` comes before `b`, a positive number when
 * it comes after, and `0` for a tie (the stable sort then keeps the host's
 * order). Exposed so a test can state one comparator rule at a time.
 */
export function compareLayers(
  a: LayerRow,
  b: LayerRow,
  key: LayerSortKey,
  direction: LayerSortDirection = 'asc',
): number {
  switch (key) {
    case 'name':
      return flip(compareText(foldText(a.name), foldText(b.name)), direction);
    case 'current':
      return flip(compareCurrent(a, b), direction);
    case 'visible':
      return flip(compareVisible(a, b), direction);
    case 'frozen':
      return flip(compareFrozen(a, b), direction);
    case 'locked':
      return flip(compareLocked(a, b), direction);
    case 'plot':
      return flip(comparePlot(a, b), direction);
    case 'color':
      return flip(compareColor(a, b), direction);
    case 'linetype':
      return compareEmptyLast(foldText(a.linetype), foldText(b.linetype), direction);
    case 'lineweight':
      return compareEmptyLast(foldText(a.lineweight), foldText(b.lineweight), direction);
    case 'transparency':
      return compareEmptyLast(foldText(a.transparency), foldText(b.transparency), direction);
    default:
      return 0;
  }
}

/**
 * A new array of `rows` ordered by `sort`, without mutating the input.
 *
 * With no sort (or a sort this build cannot interpret) the result is a fresh
 * copy of the input in the host's own order. Ties preserve that order as well,
 * so equal rows never shuffle between renders.
 */
export function sortLayers(
  rows: readonly LayerRow[] | null | undefined,
  sort: LayerSort | null | undefined,
): LayerRow[] {
  const list = Array.isArray(rows) ? rows.slice() : [];
  if (!sort || !isLayerSortKey(sort.key) || (sort.direction !== 'asc' && sort.direction !== 'desc')) {
    return list;
  }
  return list.sort((a, b) => compareLayers(a, b, sort.key, sort.direction));
}
