// Layer Properties Manager column visibility (AutoCAD 2024's Column Label
// Shortcut Menu → Column Names / Restore All Columns to Defaults).
//
// This is a local view over the host's rows, exactly like search, state filter
// and sort: hiding a column changes neither the drawing's layer table nor the
// row model. The grid template mirrors the CSS default so hiding a column drops
// its track together with its cells (the palette sets the inline variable only
// while customized; the default layout stays byte-identical to the stylesheet).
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

/** Whether any column differs from the default all-visible state. */
export function layerColumnsCustomized(visibility: LayerColumnVisibility): boolean {
  return LAYER_COLUMNS.some(column => !isLayerColumnVisible(visibility, column.key));
}

/** Toggle one column; the input record is never mutated. */
export function toggleLayerColumn(visibility: LayerColumnVisibility, key: LayerColumnKey): LayerColumnVisibility {
  return { ...visibility, [key]: !isLayerColumnVisible(visibility, key) };
}

/** The CSS grid template for the visible columns plus the fixed actions cell. */
export function layerGridTemplate(visibility: LayerColumnVisibility): string {
  return [
    ...LAYER_COLUMNS.filter(column => isLayerColumnVisible(visibility, column.key)).map(column => column.width),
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
 * Restore All Columns to Defaults. Maximize/Optimize/Freeze width actions are
 * deliberately absent until this build has resizable/frozen columns.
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
