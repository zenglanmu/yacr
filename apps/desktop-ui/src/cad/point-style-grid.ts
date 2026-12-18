// Point Style 4x5 icon grid (pure data, no React/DOM).
//
// AutoCAD 2024's Point Style dialog presents the 20 supported point displays as
// a 4-row by 5-column icon grid: each row is one surround variant (none,
// circle, square, circle+square) and each column is one base glyph (dot, none,
// plus, cross, vertical tick). The grid maps one-to-one onto the existing
// PDMODE bit semantics (`base bits 0..4 | surround bits 32/64`); this module
// only orders and labels the cells, it never changes those bits.
import { POINT_BASE_STYLES, POINT_SURROUNDS, encodePointMode } from './point-style.ts';
import type { PointBaseKey, PointSurroundKey } from './point-style.ts';

export interface PointGridCell {
  /** Stable cell key: `<surround>:<base>`. */
  readonly key: string;
  readonly base: PointBaseKey;
  readonly surround: PointSurroundKey;
  /** The raw PDMODE value this cell encodes. */
  readonly mode: number;
  readonly row: number;
  readonly column: number;
}

/** The four grid rows, top to bottom (official surround progression). */
export const POINT_GRID_ROWS: readonly PointSurroundKey[] = Object.freeze([
  'none', 'circle', 'square', 'both',
]);

/** The five grid columns, left to right (official base glyph progression). */
export const POINT_GRID_COLUMNS: readonly PointBaseKey[] = Object.freeze([
  'dot', 'none', 'plus', 'cross', 'tick',
]);

/** The 20 point display cells in row-major order (4 rows x 5 columns). */
export const POINT_STYLE_GRID: readonly PointGridCell[] = Object.freeze(
  POINT_GRID_ROWS.flatMap((surround, row) =>
    POINT_GRID_COLUMNS.map((base, column) => ({
      key: `${surround}:${base}`,
      base,
      surround,
      mode: encodePointMode(base, surround),
      row,
      column,
    }))),
);

/** Look up the grid cell for a base + surround choice, or `null`. */
export function pointGridCellFor(
  base: PointBaseKey | null,
  surround: PointSurroundKey,
): PointGridCell | null {
  if (base === null) return null;
  return POINT_STYLE_GRID.find(cell => cell.base === base && cell.surround === surround) ?? null;
}

/** Look up the grid cell for a raw supported PDMODE value, or `null`. */
export function pointGridCellFromMode(mode: number): PointGridCell | null {
  return POINT_STYLE_GRID.find(cell => cell.mode === mode) ?? null;
}

/** Index in `POINT_STYLE_GRID` of the cell matching base + surround, or -1. */
export function pointGridSelectedIndex(
  base: PointBaseKey | null,
  surround: PointSurroundKey,
): number {
  if (base === null) return -1;
  return POINT_STYLE_GRID.findIndex(cell => cell.base === base && cell.surround === surround);
}

/** Sizes of the two catalog tables the grid covers (5 bases x 4 surrounds). */
export const POINT_GRID_BASE_COUNT = POINT_BASE_STYLES.length;
export const POINT_GRID_SURROUND_COUNT = POINT_SURROUNDS.length;
