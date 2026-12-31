// Layer Properties Manager column visibility, order, widths, freeze and fit
// actions (AutoCAD 2024's Column Label Shortcut Menu → Column Names, Customize,
// Maximize/Optimize columns, Freeze/Unfreeze column, Restore All Columns to
// Defaults, plus the draggable right-hand boundary of every column header).
//
// The Column Names list holds two kinds of row: the modelled columns (real
// checkboxes, in the current column order) and the official columns this build
// has no model for (`LAYER_PENDING_COLUMNS`), which stay disabled with a pending
// sentence. The whole official menu is therefore present; nothing is silently
// missing and nothing is faked.
//
// This is a local view over the host's rows, exactly like search, state filter
// and sort: hiding, reordering, resizing or freezing a column changes neither
// the drawing's layer table nor the row model. Every one of those choices is the
// same kind of local view state: it changes only this session's layout, is never
// persisted and never sends an IPC request. The grid template mirrors the CSS
// default so hiding a column drops its track together with its cells and
// resizing swaps only that one track for a pixel width (the palette sets the
// inline variable only while customized; the default layout stays byte-identical
// to the stylesheet).
import type { ContextMenuModel, ContextMenuItem } from '../commands/context-menu.ts';
import type { LayerSortKey } from './layer-sort.ts';

export type LayerColumnKey =
  | 'status'
  | 'name'
  | 'visibility'
  | 'freeze'
  | 'lock'
  | 'plot'
  | 'color'
  | 'linetype'
  | 'lineweight'
  | 'transparency';

export interface LayerColumnSpec {
  readonly key: LayerColumnKey;
  readonly labelKey: string;
  /** The CSS grid track expression (the default width of this column). */
  readonly width: string;
  /** Which `layer-sort.ts` comparator this column drives. */
  readonly sortKey: LayerSortKey;
}

/**
 * The table columns in AutoCAD 2024's default order: Status, Name, On, Freeze,
 * Lock, Plot, Color, Linetype, Lineweight, Transparency. Widths match
 * `.layers__body` CSS. The official columns this build does not model (Plot
 * Style, New VP Freeze, Description, the VP columns) carry no table track here
 * — never a faked cell — but they are still listed, disabled and pending, in the
 * Column Names menu (`LAYER_PENDING_COLUMNS`).
 */
export const LAYER_COLUMNS: readonly LayerColumnSpec[] = Object.freeze([
  Object.freeze({ key: 'status', labelKey: 'layers.column.status', width: '28px', sortKey: 'current' }),
  Object.freeze({ key: 'name', labelKey: 'layers.column.name', width: 'minmax(110px, 1fr)', sortKey: 'name' }),
  Object.freeze({ key: 'visibility', labelKey: 'layers.column.visibility', width: '30px', sortKey: 'visible' }),
  Object.freeze({ key: 'freeze', labelKey: 'layers.column.freeze', width: '30px', sortKey: 'frozen' }),
  Object.freeze({ key: 'lock', labelKey: 'layers.column.lock', width: '30px', sortKey: 'locked' }),
  Object.freeze({ key: 'plot', labelKey: 'layers.column.plot', width: '34px', sortKey: 'plot' }),
  Object.freeze({ key: 'color', labelKey: 'layers.column.color', width: '82px', sortKey: 'color' }),
  Object.freeze({ key: 'linetype', labelKey: 'layers.column.linetype', width: '82px', sortKey: 'linetype' }),
  Object.freeze({ key: 'lineweight', labelKey: 'layers.column.lineweight', width: '66px', sortKey: 'lineweight' }),
  Object.freeze({ key: 'transparency', labelKey: 'layers.column.transparency', width: '72px', sortKey: 'transparency' }),
]);

/**
 * The actions column is always present (row controls stay reachable). Its
 * 72px holds the details chevron plus the rename/delete pair at the palette's
 * 22px touch target (3 * 22px + two 1px gaps + the 4px cell padding).
 */
export const LAYER_ACTIONS_WIDTH = '72px';

/** Bounds and keyboard step (px) for a user-resized column track. */
export const LAYER_COLUMN_MIN_WIDTH = 24;
export const LAYER_COLUMN_MAX_WIDTH = 480;
export const LAYER_COLUMN_KEYBOARD_STEP = 8;

/** Whether `value` is a modelled layer column key. */
export function isLayerColumnKey(value: unknown): value is LayerColumnKey {
  return typeof value === 'string' && LAYER_COLUMNS.some(column => column.key === value);
}

/** The spec for one column key. */
export function layerColumnSpec(key: LayerColumnKey): LayerColumnSpec {
  const spec = LAYER_COLUMNS.find(column => column.key === key);
  if (!spec) throw new Error(`unknown layer column: ${key}`);
  return spec;
}

/**
 * Per-column pixel widths chosen by a drag, arrow key, or a Maximize/Optimize
 * action. A key that is absent keeps the column's default CSS expression
 * (`column.width`), which is why the default state is the empty object — it
 * serializes to the fixture template.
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
  plot: true,
  color: true,
  linetype: true,
  lineweight: true,
  transparency: true,
});

/** The column order, as a list of modelled column keys. */
export type LayerColumnOrder = readonly LayerColumnKey[];

/**
 * Coerce any candidate order to a complete inventory: known keys first, in the
 * requested order, then every missing key in default order. The result is
 * frozen and never mutates the input.
 */
export function normalizeLayerColumnOrder(order: readonly LayerColumnKey[] | null | undefined): LayerColumnOrder {
  const seen = new Set<LayerColumnKey>();
  const result: LayerColumnKey[] = [];
  for (const key of order ?? []) {
    if (isLayerColumnKey(key) && !seen.has(key)) {
      seen.add(key);
      result.push(key);
    }
  }
  for (const column of LAYER_COLUMNS) {
    if (!seen.has(column.key)) {
      seen.add(column.key);
      result.push(column.key);
    }
  }
  return Object.freeze(result);
}

/** AutoCAD 2024's default column order (the style-3.3 table order). */
export const DEFAULT_LAYER_COLUMN_ORDER: LayerColumnOrder = normalizeLayerColumnOrder(LAYER_COLUMNS.map(column => column.key));

/** Whether an order differs from the default order. */
export function layerColumnOrderCustomized(order: LayerColumnOrder = DEFAULT_LAYER_COLUMN_ORDER): boolean {
  const normalized = normalizeLayerColumnOrder(order);
  return normalized.some((key, index) => key !== DEFAULT_LAYER_COLUMN_ORDER[index]);
}

/** Move one column one step up (`-1`) or down (`+1`) in the order. */
export function moveLayerColumn(order: LayerColumnOrder, key: LayerColumnKey, delta: -1 | 1): LayerColumnOrder {
  const base = normalizeLayerColumnOrder(order);
  const index = base.indexOf(key);
  const next = index + delta;
  if (index < 0 || next < 0 || next >= base.length) return base;
  const copy = base.slice();
  copy.splice(index, 1);
  copy.splice(next, 0, key);
  return Object.freeze(copy);
}

/** The visible column keys in the current order. */
export function visibleLayerColumnKeys(
  order: LayerColumnOrder,
  visibility: LayerColumnVisibility,
): readonly LayerColumnKey[] {
  return normalizeLayerColumnOrder(order).filter(key => isLayerColumnVisible(visibility, key));
}

/** Whether a column is shown (an absent key is the default: visible). */
export function isLayerColumnVisible(visibility: LayerColumnVisibility, key: LayerColumnKey): boolean {
  return visibility[key] !== false;
}

/** Set every column visible or hidden (Select All / Clear All). */
export function setAllLayerColumnsVisible(visible: boolean): LayerColumnVisibility {
  const next = {} as Record<LayerColumnKey, boolean>;
  for (const column of LAYER_COLUMNS) next[column.key] = visible;
  return Object.freeze(next);
}

/** Whether any column differs from the default all-visible, ordered, default-width state. */
export function layerColumnsCustomized(
  visibility: LayerColumnVisibility,
  widths: LayerColumnWidths = DEFAULT_LAYER_COLUMN_WIDTHS,
  order: LayerColumnOrder = DEFAULT_LAYER_COLUMN_ORDER,
): boolean {
  return layerColumnOrderCustomized(order) || LAYER_COLUMNS.some(column =>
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

/** The CSS grid template for the visible columns (in order) plus the fixed actions cell. */
export function layerGridTemplate(
  visibility: LayerColumnVisibility,
  widths: LayerColumnWidths = DEFAULT_LAYER_COLUMN_WIDTHS,
  order: LayerColumnOrder = DEFAULT_LAYER_COLUMN_ORDER,
): string {
  return [
    ...visibleLayerColumnKeys(order, visibility).map(key => layerColumnWidthExpression(layerColumnSpec(key), widths)),
    LAYER_ACTIONS_WIDTH,
  ].join(' ');
}

// --- Maximize / Optimize measurement ---------------------------------------

/** The measured intrinsic width (px) needed by one column. */
export interface LayerColumnMeasurement {
  /** Width needed for the column header label (text + padding). */
  readonly header: number;
  /** Widest cell content in the column (text/icons + padding). */
  readonly content: number;
}

/** Measurements for the rendered columns, keyed by column. */
export type LayerColumnMeasurements = Readonly<Partial<Record<LayerColumnKey, LayerColumnMeasurement>>>;

/** `maximize` fits the header *and* the content; `optimize` fits only the content. */
export type LayerColumnFitMode = 'maximize' | 'optimize';

/** The pixel width one column needs for `mode`, clamped to the supported range. */
export function layerColumnFitWidth(measurement: LayerColumnMeasurement, mode: LayerColumnFitMode): number {
  const header = Number.isFinite(measurement.header) ? measurement.header : 0;
  const content = Number.isFinite(measurement.content) ? measurement.content : 0;
  const needed = mode === 'maximize' ? Math.max(header, content) : content;
  return clampLayerColumnWidth(Math.ceil(needed));
}

/**
 * Apply Maximize/Optimize to the chosen columns (all modelled columns by default,
 * or just `keys`). Columns without a measurement keep their current width.
 */
export function fitLayerColumnWidths(
  widths: LayerColumnWidths,
  measurements: LayerColumnMeasurements,
  mode: LayerColumnFitMode,
  keys: readonly LayerColumnKey[] = LAYER_COLUMNS.map(column => column.key),
): LayerColumnWidths {
  let next = widths;
  for (const key of keys) {
    const measurement = measurements[key];
    if (!measurement) continue;
    next = setLayerColumnWidth(next, key, layerColumnFitWidth(measurement, mode));
  }
  return next;
}

// --- Freeze column ---------------------------------------------------------

/**
 * The frozen columns: the chosen column and every visible column to its left,
 * in the current order. A hidden/unknown through-column freezes nothing.
 */
export function frozenLayerColumnKeys(
  order: LayerColumnOrder,
  visibility: LayerColumnVisibility,
  through: LayerColumnKey | null,
): readonly LayerColumnKey[] {
  if (through === null) return [];
  const visible = visibleLayerColumnKeys(order, visibility);
  const index = visible.indexOf(through);
  return index < 0 ? [] : Object.freeze(visible.slice(0, index + 1));
}

// --- Column Label Shortcut Menu --------------------------------------------

export const LAYER_COLUMN_MENU_IDS = Object.freeze({
  togglePrefix: 'layer.column.toggle.',
  pendingPrefix: 'layer.column.pending.',
  customize: 'layer.column.customize',
  maximizeAll: 'layer.column.maximize_all',
  maximize: 'layer.column.maximize',
  optimizeAll: 'layer.column.optimize_all',
  optimize: 'layer.column.optimize',
  freeze: 'layer.column.freeze',
  reset: 'layer.column.reset',
});

/**
 * One official column this build has no model for. It is listed in the Column
 * Names menu as a disabled pending row (never a toggle), so the missing column
 * reads as pending rather than as a column the product never had.
 */
export interface LayerPendingColumnSpec {
  /** Stable id suffix (`layer.column.pending.<key>`). */
  readonly key: string;
  readonly labelKey: string;
  /** The catalog key naming why this build cannot show the column. */
  readonly pendingKey: string;
}

/**
 * The official Layer Properties Manager columns this build does not model, in
 * their official relative order after the modelled ones: Plot Style, New VP
 * Freeze, the five VP columns and Description. The host **does** model the
 * per-viewport freeze override map (the row menu writes it with `VPLAYER` and
 * `cad_layers.viewportOverridden` reports it drawing-wide), but `cad_layers`
 * does not project a per-current-viewport freeze value or any per-viewport
 * attribute column: VP Color, VP Linetype, VP Lineweight, VP Transparency and
 * VP Plot Style are not modelled, and New VP Freeze is a default-for-new-
 * viewports setting this build does not store. The VP Freeze column therefore
 * keeps its own reason (the drawing-wide boolean is the Viewport Overrides
 * filter, not this column). `Plot Style` is a colour-dependent/`.ctb` table
 * this build does not carry, and a layer row has no description field.
 */
export const LAYER_PENDING_COLUMNS: readonly LayerPendingColumnSpec[] = Object.freeze([
  Object.freeze({
    key: 'plot_style',
    labelKey: 'layers.column.plot_style',
    pendingKey: 'layers.columns.pending.plot_style',
  }),
  Object.freeze({
    key: 'new_vp_freeze',
    labelKey: 'layers.column.new_vp_freeze',
    pendingKey: 'layers.columns.pending.new_vp_freeze',
  }),
  Object.freeze({
    key: 'vp_freeze',
    labelKey: 'layers.column.vp_freeze',
    pendingKey: 'layers.columns.pending.vp_freeze',
  }),
  Object.freeze({
    key: 'vp_color',
    labelKey: 'layers.column.vp_color',
    pendingKey: 'layers.columns.pending.viewport_columns',
  }),
  Object.freeze({
    key: 'vp_linetype',
    labelKey: 'layers.column.vp_linetype',
    pendingKey: 'layers.columns.pending.viewport_columns',
  }),
  Object.freeze({
    key: 'vp_lineweight',
    labelKey: 'layers.column.vp_lineweight',
    pendingKey: 'layers.columns.pending.viewport_columns',
  }),
  Object.freeze({
    key: 'vp_transparency',
    labelKey: 'layers.column.vp_transparency',
    pendingKey: 'layers.columns.pending.viewport_columns',
  }),
  Object.freeze({
    key: 'vp_plot_style',
    labelKey: 'layers.column.vp_plot_style',
    pendingKey: 'layers.columns.pending.viewport_columns',
  }),
  Object.freeze({
    key: 'description',
    labelKey: 'layers.column.description',
    pendingKey: 'layers.columns.pending.description',
  }),
]);

/** The menu ids of the pending-column rows (never toggle ids, never dispatched). */
export const LAYER_COLUMN_MENU_PENDING_IDS: readonly string[] = Object.freeze(
  LAYER_PENDING_COLUMNS.map(column => `${LAYER_COLUMN_MENU_IDS.pendingPrefix}${column.key}`),
);

export const LAYER_COLUMN_MENU_SECTIONS = Object.freeze([
  'layer.columns.visibility',
  'layer.columns.actions',
  'layer.columns.reset',
] as const);

export interface LayerColumnMenuOptions {
  readonly order?: LayerColumnOrder;
  /** The focused / right-clicked column ("selected column" in AutoCAD's help). */
  readonly current?: LayerColumnKey | null;
  /** The rightmost frozen column, or `null` when nothing is frozen. */
  readonly frozenThrough?: LayerColumnKey | null;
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

/** One unmodelled official column: visible, disabled, with its pending sentence. */
function pendingColumnItem(column: LayerPendingColumnSpec): ContextMenuItem {
  return {
    id: `${LAYER_COLUMN_MENU_IDS.pendingPrefix}${column.key}`,
    key: column.labelKey,
    command: null,
    enabled: false,
    pendingKey: column.pendingKey,
  };
}

function actionItem(id: string, key: string, enabled: boolean): ContextMenuItem {
  return { id, key, command: null, enabled };
}

/**
 * AutoCAD 2024's Column Label Shortcut Menu, in official order: the checkable
 * Column Names list (in the current column order), Customize, Maximize All
 * Columns, Maximize Column, Optimize all columns, Optimize column, Freeze column
 * (Unfreeze column while a freeze is active), Restore All Columns to Defaults.
 * A single-column action is disabled when no visible column is current; every
 * item stays present so a disabled action never reads as a missing feature.
 *
 * The Column Names list ends with the official columns this build does not model
 * (`LAYER_PENDING_COLUMNS`): they render checked-off and disabled with a pending
 * sentence, and their ids use `pendingPrefix` so no dispatcher can mistake one
 * for a real toggle.
 */
export function layerColumnMenu(
  visibility: LayerColumnVisibility,
  options: LayerColumnMenuOptions = {},
): ContextMenuModel {
  const order = normalizeLayerColumnOrder(options.order ?? DEFAULT_LAYER_COLUMN_ORDER);
  const current = options.current ?? null;
  const frozenThrough = options.frozenThrough ?? null;
  const visible = order.filter(key => isLayerColumnVisible(visibility, key));
  const currentVisible = current !== null && visible.includes(current);
  const hasVisible = visible.length > 0;
  const actions: ContextMenuItem[] = [
    actionItem(LAYER_COLUMN_MENU_IDS.customize, 'layers.columns.customize', true),
    actionItem(LAYER_COLUMN_MENU_IDS.maximizeAll, 'layers.columns.maximize_all', hasVisible),
    actionItem(LAYER_COLUMN_MENU_IDS.maximize, 'layers.columns.maximize', currentVisible),
    actionItem(LAYER_COLUMN_MENU_IDS.optimizeAll, 'layers.columns.optimize_all', hasVisible),
    actionItem(LAYER_COLUMN_MENU_IDS.optimize, 'layers.columns.optimize', currentVisible),
    actionItem(
      LAYER_COLUMN_MENU_IDS.freeze,
      frozenThrough !== null ? 'layers.columns.unfreeze' : 'layers.columns.freeze',
      frozenThrough !== null || currentVisible,
    ),
  ];
  return {
    sections: [
      {
        id: LAYER_COLUMN_MENU_SECTIONS[0],
        items: [
          ...order.map(key => columnItem(visibility, layerColumnSpec(key))),
          ...LAYER_PENDING_COLUMNS.map(pendingColumnItem),
        ],
      },
      {
        id: LAYER_COLUMN_MENU_SECTIONS[1],
        items: actions,
      },
      {
        id: LAYER_COLUMN_MENU_SECTIONS[2],
        items: [actionItem(LAYER_COLUMN_MENU_IDS.reset, 'layers.columns.reset', true)],
      },
    ],
  };
}
