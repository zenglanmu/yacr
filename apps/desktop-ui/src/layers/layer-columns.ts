// Layer Properties Manager column visibility and widths (AutoCAD 2024's Column
// Label Shortcut Menu → Column Names / Restore All Columns to Defaults, plus
// the draggable right-hand boundary of every column header).
//
// This is a local view over the host's rows, exactly like search, state filter
// and sort: hiding a column changes neither the drawing's layer table nor the
// row model. Resizing a column is the same kind of local view state: a wider or
// narrower track changes only this session's layout, is never persisted and
// never sends an IPC request. The grid template mirrors the CSS default so
// hiding a column drops its track together with its cells and resizing swaps
// only that one track for a pixel width (the palette sets the inline variable
// only while customized; the default layout stays byte-identical to the
// stylesheet).
import type { ContextMenuModel, ContextMenuItem } from '../commands/context-menu.ts';

export type LayerColumnKey =
  | 'status'
  | 'name'
  | 'visibility'
  | 'freeze'
  | 'lock'
  | 'color'
  | 'linetype'
  | 'lineweight'
  | 'transparency'
  | 'plot';

export interface LayerColumnSpec {
  readonly key: LayerColumnKey;
  readonly labelKey: string;
  readonly width: string;
}

/** The table columns in header/row order; widths match `.layers__body` CSS. */
export const LAYER_COLUMNS: readonly LayerColumnSpec[] = Object.freeze([
  Object.freeze({ key: 'status', labelKey: 'layers.column.status', width: '28px' }),
  Object.freeze({ key: 'name', labelKey: 'layers.column.name', width: 'minmax(110px, 1fr)' }),
  Object.freeze({ key: 'visibility', labelKey: 'layers.column.visibility', width: '30px' }),
  Object.freeze({ key: 'freeze', labelKey: 'layers.column.freeze', width: '30px' }),
  Object.freeze({ key: 'lock', labelKey: 'layers.column.lock', width: '30px' }),
  Object.freeze({ key: 'color', labelKey: 'layers.column.color', width: '82px' }),
  Object.freeze({ key: 'linetype', labelKey: 'layers.column.linetype', width: '82px' }),
  Object.freeze({ key: 'lineweight', labelKey: 'layers.column.lineweight', width: '66px' }),
  Object.freeze({ key: 'transparency', labelKey: 'layers.column.transparency', width: '72px' }),
  Object.freeze({ key: 'plot', labelKey: 'layers.column.plot', width: '34px' }),
]);

/** The actions column is always present (row controls stay reachable). */
export const LAYER_ACTIONS_WIDTH = '56px';

/** Bounds and keyboard step (px) for a user-resized column track. */
export const LAYER_COLUMN_MIN_WIDTH = 24;
export const LAYER_COLUMN_MAX_WIDTH = 480;
export const LAYER_COLUMN_KEYBOARD_STEP = 8;

/**
 * Per-column pixel widths chosen by a drag or arrow key. A key that is absent
 * keeps the column's default CSS expression (`column.width`), which is why the
 * default state is the empty object — it serializes to the fixture template.
 */
export type LayerColumnWidths = Readonly<Partial<Record<LayerColumnKey, number>>>;

/** No column resized: every track keeps its default CSS expression. */
export const DEFAULT_LAYER_COLUMN_WIDTHS: LayerColumnWidths = Object.freeze({});

export type LayerColumnVisibility = Readonly<Record<LayerColumnKey, boolean>>;

/** All columns visible: the default inventory. */
export const DEFAULT_LAYER_COLUMN_VISIBILITY: LayerColumnVisibility = Object.freeze({
  status: true,
  name: true,
  visibility: true,
  freeze: true,
  lock: true,
  color: true,
  linetype: true,
  lineweight: true,
  transparency: true,
  plot: true,
});

export const LAYER_COLUMN_MENU_IDS = Object.freeze({
  togglePrefix: 'layer.column.toggle.',
  reset: 'layer.column.reset',
});

export const LAYER_COLUMN_MENU_SECTIONS = Object.freeze([
  'layer.columns.visibility',
  'layer.columns.reset',
] as const);

/** Whether a column is shown (an absent key is the default: visible). */
export function isLayerColumnVisible(visibility: LayerColumnVisibility, key: LayerColumnKey): boolean {
  return visibility[key] !== false;
}

/** Whether any column differs from the default all-visible, default-width state. */
export function layerColumnsCustomized(
  visibility: LayerColumnVisibility,
  widths: LayerColumnWidths = DEFAULT_LAYER_COLUMN_WIDTHS,
): boolean {
  return LAYER_COLUMNS.some(column =>
    !isLayerColumnVisible(visibility, column.key) || layerColumnWidth(widths, column.key) !== null);
}

/** Toggle one column; the input record is never mutated. */
export function toggleLayerColumn(visibility: LayerColumnVisibility, key: LayerColumnKey): LayerColumnVisibility {
  return { ...visibility, [key]: !isLayerColumnVisible(visibility, key) };
}

/** Clamp a candidate width into the supported range and round to whole pixels. */
export function clampLayerColumnWidth(width: number): number {
  if (!Number.isFinite(width)) return LAYER_COLUMN_MIN_WIDTH;
  const rounded = Math.round(width);
  return Math.min(LAYER_COLUMN_MAX_WIDTH, Math.max(LAYER_COLUMN_MIN_WIDTH, rounded));
}

/** The numeric width a column starts from before any drag (first px in the expression). */
export function layerColumnDefaultWidth(column: LayerColumnSpec): number {
  const match = /(\d+(?:\.\d+)?)px/.exec(column.width);
  if (!match) return LAYER_COLUMN_MIN_WIDTH;
  return clampLayerColumnWidth(Number(match[1]));
}

/** The user-resized width for one column, or `null` while it keeps its default track. */
export function layerColumnWidth(widths: LayerColumnWidths, key: LayerColumnKey): number | null {
  const value = widths[key];
  if (typeof value !== 'number') return null;
  return clampLayerColumnWidth(value);
}

/** One column's grid track: the fixed pixel width once resized, else the CSS default. */
export function layerColumnWidthExpression(column: LayerColumnSpec, widths: LayerColumnWidths): string {
  const width = layerColumnWidth(widths, column.key);
  return width === null ? column.width : `${width}px`;
}

/** Record a user-chosen width for one column; the input record is never mutated. */
export function setLayerColumnWidth(
  widths: LayerColumnWidths,
  key: LayerColumnKey,
  width: number,
): LayerColumnWidths {
  return { ...widths, [key]: clampLayerColumnWidth(width) };
}

/** Restore every column to its default CSS track (Restore All Columns to Defaults). */
export function resetLayerColumnWidths(): LayerColumnWidths {
  return DEFAULT_LAYER_COLUMN_WIDTHS;
}

/** The CSS grid template for the visible columns plus the fixed actions cell. */
export function layerGridTemplate(
  visibility: LayerColumnVisibility,
  widths: LayerColumnWidths = DEFAULT_LAYER_COLUMN_WIDTHS,
): string {
  return [
    ...LAYER_COLUMNS
      .filter(column => isLayerColumnVisible(visibility, column.key))
      .map(column => layerColumnWidthExpression(column, widths)),
    LAYER_ACTIONS_WIDTH,
  ].join(' ');
}

function columnItem(visibility: LayerColumnVisibility, column: LayerColumnSpec): ContextMenuItem {
  return {
    id: `${LAYER_COLUMN_MENU_IDS.togglePrefix}${column.key}`,
    key: column.labelKey,
    command: null,
    enabled: true,
    checked: isLayerColumnVisible(visibility, column.key),
  };
}

/**
 * AutoCAD's column-label shortcut menu: one checkable item per column plus
 * Restore All Columns to Defaults, which the palette applies to both visibility
 * and widths. Maximize/Optimize/Freeze width actions are still absent.
 */
export function layerColumnMenu(visibility: LayerColumnVisibility): ContextMenuModel {
  return {
    sections: [
      {
        id: LAYER_COLUMN_MENU_SECTIONS[0],
        items: LAYER_COLUMNS.map(column => columnItem(visibility, column)),
      },
      {
        id: LAYER_COLUMN_MENU_SECTIONS[1],
        items: [{
          id: LAYER_COLUMN_MENU_IDS.reset,
          key: 'layers.columns.reset',
          command: null,
          enabled: true,
        }],
      },
    ],
  };
}
