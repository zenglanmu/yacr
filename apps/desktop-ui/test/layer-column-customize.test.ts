// Layer Properties Manager column features added for AutoCAD 2024 parity:
// official default column order, column order/visibility drafts, Maximize /
// Optimize width calculation, Freeze column, the Column Label Shortcut Menu, the
// Customize Layer Columns dialog and the ordered palette/row rendering.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';
import {
  DEFAULT_LAYER_COLUMN_ORDER,
  DEFAULT_LAYER_COLUMN_VISIBILITY,
  DEFAULT_LAYER_COLUMN_WIDTHS,
  LAYER_COLUMN_MENU_IDS,
  LAYER_COLUMN_MENU_PENDING_IDS,
  LAYER_COLUMN_MENU_SECTIONS,
  LAYER_COLUMNS,
  LAYER_PENDING_COLUMNS,
  fitLayerColumnWidths,
  frozenLayerColumnKeys,
  isLayerColumnKey,
  layerColumnFitWidth,
  layerColumnMenu,
  layerColumnOrderCustomized,
  layerColumnSpec,
  layerColumnsCustomized,
  layerGridTemplate,
  moveLayerColumn,
  normalizeLayerColumnOrder,
  setAllLayerColumnsVisible,
  setLayerColumnWidth,
  toggleLayerColumn,
  visibleLayerColumnKeys,
} from '../src/layers/layer-columns.ts';

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');

test('the default column order is AutoCAD 2024\'s Status, Name, On, Freeze, Lock, Plot, Color, ... order', async () => {
  assert.deepEqual(LAYER_COLUMNS.map(column => column.key), [
    'status', 'name', 'visibility', 'freeze', 'lock', 'plot', 'color', 'linetype', 'lineweight', 'transparency',
  ]);
  assert.deepEqual([...DEFAULT_LAYER_COLUMN_ORDER], LAYER_COLUMNS.map(column => column.key));
  assert.equal(layerColumnOrderCustomized(DEFAULT_LAYER_COLUMN_ORDER), false);
  assert.equal(layerColumnSpec('status').sortKey, 'current');
  assert.equal(layerColumnSpec('plot').sortKey, 'plot');
  assert.equal(layerColumnSpec('transparency').labelKey, 'layers.column.transparency');
  assert.equal(isLayerColumnKey('plot'), true);
  assert.equal(isLayerColumnKey('actions'), false);
  assert.equal(isLayerColumnKey('description'), false, 'unmodelled columns are not invented');
  // The stylesheet default template puts plot between lock and color and its
  // sum still matches the table min-width.
  const css = await readModule('layers-palette.css');
  const template = '28px minmax(110px, 1fr) 30px 30px 30px 34px 82px 82px 66px 72px 56px';
  assert.ok(css.includes(`--layers-grid: ${template};`));
  assert.equal(layerGridTemplate(DEFAULT_LAYER_COLUMN_VISIBILITY), template);
});

test('column order helpers normalize, move within bounds and detect customization', () => {
  const partial = normalizeLayerColumnOrder(['plot', 'plot', 'name', 'bogus']);
  assert.deepEqual(partial.slice(0, 2), ['plot', 'name']);
  assert.equal(partial.length, LAYER_COLUMNS.length);
  assert.deepEqual([...partial].sort(), LAYER_COLUMNS.map(column => column.key).sort());
  const moved = moveLayerColumn(DEFAULT_LAYER_COLUMN_ORDER, 'plot', -1);
  assert.deepEqual(moved.slice(3, 7), ['freeze', 'plot', 'lock', 'color']);
  assert.equal(layerColumnOrderCustomized(moved), true);
  assert.deepEqual(DEFAULT_LAYER_COLUMN_ORDER.slice(3, 7), ['freeze', 'lock', 'plot', 'color'], 'input order is not mutated');
  assert.deepEqual(moveLayerColumn(DEFAULT_LAYER_COLUMN_ORDER, 'status', -1), DEFAULT_LAYER_COLUMN_ORDER);
  assert.deepEqual(moveLayerColumn(DEFAULT_LAYER_COLUMN_ORDER, 'transparency', 1), DEFAULT_LAYER_COLUMN_ORDER);
  assert.equal(layerColumnsCustomized(DEFAULT_LAYER_COLUMN_VISIBILITY, DEFAULT_LAYER_COLUMN_WIDTHS, moved), true);
  const allHidden = setAllLayerColumnsVisible(false);
  assert.ok(LAYER_COLUMNS.every(column => allHidden[column.key] === false));
  assert.deepEqual(setAllLayerColumnsVisible(true), DEFAULT_LAYER_COLUMN_VISIBILITY);
});

test('the grid template follows a combined order, visibility and width state', () => {
  const order = moveLayerColumn(DEFAULT_LAYER_COLUMN_ORDER, 'name', -1);
  const hidden = toggleLayerColumn(DEFAULT_LAYER_COLUMN_VISIBILITY, 'freeze');
  const widths = setLayerColumnWidth(DEFAULT_LAYER_COLUMN_WIDTHS, 'name', 140);
  assert.deepEqual(visibleLayerColumnKeys(order, hidden), [
    'name', 'status', 'visibility', 'lock', 'plot', 'color', 'linetype', 'lineweight', 'transparency',
  ]);
  assert.equal(
    layerGridTemplate(hidden, widths, order),
    '140px 28px 30px 30px 34px 82px 82px 66px 72px 56px',
    'custom order + hidden track + pixel width all reach the template',
  );
  assert.equal(layerColumnsCustomized(DEFAULT_LAYER_COLUMN_VISIBILITY, DEFAULT_LAYER_COLUMN_WIDTHS, order), true);
  assert.equal(layerColumnsCustomized(hidden, DEFAULT_LAYER_COLUMN_WIDTHS, DEFAULT_LAYER_COLUMN_ORDER), true);
});

test('Maximize fits header + content, Optimize fits content only, and both clamp', () => {
  // Pure width math: header beats content for Maximize, content alone for Optimize.
  assert.equal(layerColumnFitWidth({ header: 80.2, content: 60 }, 'maximize'), 81);
  assert.equal(layerColumnFitWidth({ header: 80.2, content: 60 }, 'optimize'), 60);
  assert.equal(layerColumnFitWidth({ header: 20, content: 16 }, 'maximize'), 24, 'clamped to the minimum track');
  assert.equal(layerColumnFitWidth({ header: 900, content: 900 }, 'optimize'), 480, 'clamped to the maximum track');
  const measurements = {
    color: { header: 80, content: 60 },
    name: { header: 50, content: 120 },
    status: { header: 20, content: 16 },
  };
  const maximized = fitLayerColumnWidths(DEFAULT_LAYER_COLUMN_WIDTHS, measurements, 'maximize');
  assert.equal(maximized.color, 80);
  assert.equal(maximized.name, 120);
  assert.equal(maximized.status, 24);
  const optimized = fitLayerColumnWidths(DEFAULT_LAYER_COLUMN_WIDTHS, measurements, 'optimize');
  assert.equal(optimized.color, 60);
  assert.equal(optimized.name, 120);
  assert.equal(optimized.status, 24);
  // Single-column action touches only that column; missing measurements keep
  // the stored width instead of guessing a default.
  const started = setLayerColumnWidth(DEFAULT_LAYER_COLUMN_WIDTHS, 'linetype', 100);
  const single = fitLayerColumnWidths(started, measurements, 'optimize', ['color']);
  assert.deepEqual(single, { linetype: 100, color: 60 });
  const untouched = fitLayerColumnWidths(started, measurements, 'maximize', ['linetype']);
  assert.deepEqual(untouched, { linetype: 100 });
});

test('Freeze column covers the boundary column and every visible column to its left', () => {
  assert.deepEqual(
    frozenLayerColumnKeys(DEFAULT_LAYER_COLUMN_ORDER, DEFAULT_LAYER_COLUMN_VISIBILITY, 'freeze'),
    ['status', 'name', 'visibility', 'freeze'],
  );
  assert.deepEqual(frozenLayerColumnKeys(DEFAULT_LAYER_COLUMN_ORDER, DEFAULT_LAYER_COLUMN_VISIBILITY, null), []);
  const hidden = toggleLayerColumn(DEFAULT_LAYER_COLUMN_VISIBILITY, 'visibility');
  assert.deepEqual(
    frozenLayerColumnKeys(DEFAULT_LAYER_COLUMN_ORDER, hidden, 'freeze'),
    ['status', 'name', 'freeze'],
    'hidden columns take no frozen track',
  );
  assert.deepEqual(
    frozenLayerColumnKeys(DEFAULT_LAYER_COLUMN_ORDER, hidden, 'visibility'),
    [],
    'a hidden boundary freezes nothing',
  );
  const reordered = moveLayerColumn(DEFAULT_LAYER_COLUMN_ORDER, 'plot', -1);
  assert.deepEqual(
    frozenLayerColumnKeys(reordered, DEFAULT_LAYER_COLUMN_VISIBILITY, 'plot'),
    ['status', 'name', 'visibility', 'freeze', 'plot'],
  );
});

test('the Column Label Shortcut Menu follows AutoCAD 2024\'s item order and state', () => {
  const menu = layerColumnMenu(DEFAULT_LAYER_COLUMN_VISIBILITY, { current: 'color' });
  assert.deepEqual(menu.sections.map(section => section.id), [...LAYER_COLUMN_MENU_SECTIONS]);
  assert.deepEqual(menu.sections.map(section => section.id), [
    'layer.columns.visibility', 'layer.columns.actions', 'layer.columns.reset',
  ]);
  assert.deepEqual(
    menu.sections[0].items.map(item => item.id),
    [
      ...DEFAULT_LAYER_COLUMN_ORDER.map(key => `${LAYER_COLUMN_MENU_IDS.togglePrefix}${key}`),
      ...LAYER_COLUMN_MENU_PENDING_IDS,
    ],
  );
  assert.deepEqual(menu.sections[1].items.map(item => item.id), [
    'layer.column.customize',
    'layer.column.maximize_all',
    'layer.column.maximize',
    'layer.column.optimize_all',
    'layer.column.optimize',
    'layer.column.freeze',
  ]);
  assert.equal(menu.sections[2].items[0].id, 'layer.column.reset');
  const all = menu.sections.flatMap(section => section.items);
  assert.equal(
    all.length,
    LAYER_COLUMNS.length + LAYER_PENDING_COLUMNS.length + 7,
    '10 real Column Names toggles + 9 pending official columns + 6 actions + Restore All Columns to Defaults',
  );
  assert.equal(all.filter(item => item.enabled === false).length, LAYER_PENDING_COLUMNS.length,
    'only the unmodelled official columns are disabled in the Column Names list');
  assert.ok(all.every(item => item.command === null), 'column menu items are local, never routed commands');
  const byId = Object.fromEntries(all.map(item => [item.id, item]));
  // English labels match the official help page verbatim, including case.
  const label = id => en[byId[id].key];
  assert.equal(label('layer.column.customize'), 'Customize');
  assert.equal(label('layer.column.maximize_all'), 'Maximize All Columns');
  assert.equal(label('layer.column.maximize'), 'Maximize Column');
  assert.equal(label('layer.column.optimize_all'), 'Optimize all columns');
  assert.equal(label('layer.column.optimize'), 'Optimize column');
  assert.equal(label('layer.column.freeze'), 'Freeze column');
  assert.equal(label('layer.column.reset'), 'Restore All Columns to Defaults');

  // With a visible current column the single-column actions are enabled.
  assert.equal(byId['layer.column.maximize'].enabled, true);
  assert.equal(byId['layer.column.optimize'].enabled, true);
  assert.equal(byId['layer.column.freeze'].enabled, true);
  assert.equal(byId['layer.column.maximize_all'].enabled, true);
  assert.equal(byId['layer.column.optimize_all'].enabled, true);

  // Without a current column only the whole-table and dialog actions stay live.
  const noCurrent = Object.fromEntries(layerColumnMenu(DEFAULT_LAYER_COLUMN_VISIBILITY).sections
    .flatMap(section => section.items).map(item => [item.id, item]));
  assert.equal(noCurrent['layer.column.maximize'].enabled, false);
  assert.equal(noCurrent['layer.column.optimize'].enabled, false);
  assert.equal(noCurrent['layer.column.freeze'].enabled, false);
  assert.equal(noCurrent['layer.column.maximize_all'].enabled, true);
  assert.equal(noCurrent['layer.column.optimize_all'].enabled, true);
  assert.equal(noCurrent['layer.column.customize'].enabled, true);
  assert.equal(noCurrent['layer.column.reset'].enabled, true);

  // A hidden current column cannot be measured or frozen.
  const hidden = toggleLayerColumn(DEFAULT_LAYER_COLUMN_VISIBILITY, 'color');
  const hiddenById = Object.fromEntries(layerColumnMenu(hidden, { current: 'color' }).sections
    .flatMap(section => section.items).map(item => [item.id, item]));
  assert.equal(hiddenById['layer.column.maximize'].enabled, false);
  assert.equal(hiddenById['layer.column.optimize'].enabled, false);
  assert.equal(hiddenById['layer.column.freeze'].enabled, false);

  // A frozen menu switches to Unfreeze column and stays available.
  const frozen = layerColumnMenu(DEFAULT_LAYER_COLUMN_VISIBILITY, { frozenThrough: 'color' });
  const freezeItem = frozen.sections[1].items.find(item => item.id === 'layer.column.freeze');
  assert.equal(freezeItem.key, 'layers.columns.unfreeze');
  assert.equal(en[freezeItem.key], 'Unfreeze column');
  assert.equal(freezeItem.enabled, true);

  // Column Names toggles follow the custom order and reflect hidden state.
  const reordered = moveLayerColumn(DEFAULT_LAYER_COLUMN_ORDER, 'name', -1);
  const custom = layerColumnMenu(hidden, { order: reordered });
  assert.equal(custom.sections[0].items[0].id, 'layer.column.toggle.name');
  assert.equal(custom.sections[0].items.find(item => item.id === 'layer.column.toggle.color').checked, false);

  // All columns hidden: nothing to fit, but Customize/Restore stay usable.
  const none = Object.fromEntries(layerColumnMenu(setAllLayerColumnsVisible(false)).sections
    .flatMap(section => section.items).map(item => [item.id, item]));
  assert.equal(none['layer.column.maximize_all'].enabled, false);
  assert.equal(none['layer.column.optimize_all'].enabled, false);
  assert.equal(none['layer.column.customize'].enabled, true);
  assert.equal(none['layer.column.reset'].enabled, true);
});

test('the Customize Layer Columns dialog follows the official contract', async () => {
  const dialog = await readModule('components/LayerColumnCustomizeDialog.tsx');
  const css = await readModule('components/layer-columns-dialog.css');
  assert.ok(dialog.includes('role="dialog"'));
  assert.ok(dialog.includes('aria-modal="true"'));
  assert.ok(dialog.includes('aria-labelledby="layer-columns-title"'));
  assert.ok(dialog.includes('createPortal('));
  assert.ok(dialog.includes("t('layers.columns.customize_title')"));
  assert.ok(dialog.includes("t('layers.columns.customize_hint')"));
  for (const key of [
    'layers.columns.move_up', 'layers.columns.move_down', 'layers.columns.select_all',
    'layers.columns.clear_all', 'layers.columns.ok', 'layers.columns.cancel',
    'layers.columns.help', 'layers.columns.help_pending', 'layers.columns.session_only',
  ]) {
    assert.ok(dialog.includes(`t('${key}')`), `dialog renders ${key}`);
  }
  // Help is disabled and names its pending state instead of doing nothing.
  assert.ok(dialog.includes("title={t('layers.columns.help_pending')}"));
  assert.ok(dialog.includes('aria-describedby="layer-columns-help-note"'));
  assert.ok(dialog.includes('disabled'));
  // Escape and the backdrop close (discarding the draft); OK applies it.
  assert.ok(dialog.includes("event.key !== 'Escape'"));
  assert.ok(dialog.includes('event.preventDefault();'));
  assert.ok(dialog.includes('event.stopPropagation();'));
  assert.ok(dialog.includes('onPointerDown={event => { if (event.target === event.currentTarget) onClose(); }}'));
  assert.ok(dialog.includes('onClick={() => onApply(draftOrder, draftVisibility)}'));
  // The list renders the modelled columns in draft order with real checkboxes,
  // and Move Up / Move Down / Select All / Clear All edit the draft only.
  assert.ok(dialog.includes('draftOrder.map(key => {'));
  assert.ok(dialog.includes('type="checkbox"'));
  assert.ok(dialog.includes('toggleLayerColumn(current, key)'));
  assert.ok(dialog.includes('moveLayerColumn(current, selected, -1)'));
  assert.ok(dialog.includes('moveLayerColumn(current, selected, 1)'));
  assert.ok(dialog.includes('setAllLayerColumnsVisible(true)'));
  assert.ok(dialog.includes('setAllLayerColumnsVisible(false)'));
  assert.ok(dialog.includes('checkRefs.current.get(selected)?.focus?.({ preventScroll: true })'));
  assert.equal(dialog.includes('invoke'), false, 'the dialog never sends IPC');
  assert.equal(dialog.includes('cad_'), false, 'the dialog never calls the host');
  assert.equal(dialog.includes('localStorage'), false, 'column view state is not persisted');
  assert.equal(/[\u3400-\u9fff\uf900-\ufaff]/.test(dialog), false, 'no hardcoded CJK');
  assert.ok(css.includes('.layer-columns__backdrop'));
  assert.ok(css.includes('position: fixed'));
  assert.ok(css.includes('.layer-columns__list'));
});

test('the palette renders ordered cells, tracks the current column, measures and freezes', async () => {
  const palette = await readModule('components/LayersPalette.tsx');
  const row = await readModule('components/LayerRowItem.tsx');
  const css = await readModule('layers-palette.css');
  const measure = await readModule('layers/layer-measure.ts');
  assert.ok(palette.includes("import { LayerColumnCustomizeDialog } from './LayerColumnCustomizeDialog.tsx';"));
  assert.ok(palette.includes("import { measureLayerColumns } from '../layers/layer-measure.ts';"));
  assert.ok(palette.includes('const [columnOrder, setColumnOrder] = useState<LayerColumnOrder>(DEFAULT_LAYER_COLUMN_ORDER);'));
  assert.ok(palette.includes('const [frozenThrough, setFrozenThrough] = useState<LayerColumnKey | null>(null);'));
  assert.ok(palette.includes('const [currentColumn, setCurrentColumn] = useState<LayerColumnKey | null>(null);'));
  assert.ok(palette.includes('const [customizeOpen, setCustomizeOpen] = useState(false);'));
  assert.ok(palette.includes('const visibleColumns = visibleLayerColumnKeys(columnOrder, columnVisibility);'));
  assert.ok(palette.includes('const frozenColumns = frozenLayerColumnKeys(columnOrder, columnVisibility, frozenThrough);'));
  // Ordered header band, still context-menu / keyboard reachable, still tracking
  // the current column for Maximize Column / Optimize column / Freeze column.
  assert.ok(palette.includes('{visibleColumns.map(key => {'));
  assert.ok(palette.includes('data-column={key}'));
  assert.ok(palette.includes('onFocus={event => focusColumnAt(event.target)}'));
  assert.ok(palette.includes('onContextMenu={event => {'));
  assert.ok(palette.includes('focusColumnAt(event.target)'));
  assert.ok(palette.includes("event.key !== 'ContextMenu' && !(event.shiftKey && event.key === 'F10')"));
  assert.ok(palette.includes('setCurrentColumn(key)'));
  // Real measurement feeds the pure fit calculation.
  assert.ok(palette.includes('measureLayerColumns(body, keys)'));
  assert.ok(palette.includes('fitLayerColumnWidths(widths, measurements, mode, keys)'));
  // Freeze is real: scroll shift variable + frozen boundary state.
  assert.ok(palette.includes('columnScrollRef.current = left'));
  assert.ok(palette.includes("'--layers-freeze-shift'"));
  assert.ok(palette.includes('setFrozenThrough(current)'));
  assert.ok(palette.includes('setFrozenThrough(null)'));
  // Customize dialog is opened from the menu and applies order + visibility.
  assert.ok(palette.includes('setCustomizeOpen(true)'));
  assert.ok(palette.includes('<LayerColumnCustomizeDialog'));
  assert.ok(palette.includes('setColumnOrder(normalizeLayerColumnOrder(nextOrder))'));
  assert.ok(palette.includes('setColumnVisibility(nextVisibility)'));
  assert.equal(palette.includes('localStorage'), false);
  assert.equal(palette.includes('cad_set_layer_column'), false, 'column view state is never a host write');
  // Row renders its cells in the order it is handed and keeps every cell class.
  assert.ok(row.includes('columns: readonly LayerColumnKey[];'));
  assert.ok(row.includes('frozenColumns: readonly LayerColumnKey[];'));
  assert.ok(row.includes('{columns.map(key => <React.Fragment key={key}>{renderCell(key)}</React.Fragment>)}'));
  assert.ok(row.includes('data-column="status"'));
  assert.ok(row.includes('data-column="plot"'));
  assert.ok(row.includes("data-frozen={frozenAttr('plot')}"));
  assert.ok(row.includes("data-frozen-edge={frozenEdgeAttr('color')}"));
  assert.equal(row.includes('grid-column'), false, 'cells are auto-placed in the mapped order');
  // CSS: freeze shift, opaque frozen cells, no fixed cell grid-column tracks.
  const block = css;
  assert.ok(block.includes("[data-frozen='true']"));
  assert.ok(block.includes('transform: translateX(var(--layers-freeze-shift, 0px))'));
  assert.ok(block.includes("[data-frozen-edge='true']"));
  assert.equal(block.includes('grid-column: 2'), false);
  assert.equal(block.includes('grid-column: 6'), false);
  assert.equal(block.includes('grid-column: 11'), false);
  // The measurement helper reads the live DOM: computed fonts/padding and canvas
  // or span text metrics, never a hard-coded width table.
  assert.ok(measure.includes('measureText'));
  assert.ok(measure.includes('getComputedStyle'));
  assert.ok(measure.includes('getBoundingClientRect'));
  assert.ok(measure.includes('paddingLeft'));
  assert.ok(measure.includes('columnGap'));
  assert.equal(measure.includes('invoke'), false);
  assert.equal(measure.includes('localStorage'), false);
  for (const [name, source] of [
    ['LayersPalette.tsx', palette], ['LayerRowItem.tsx', row],
    ['layer-measure.ts', measure], ['layer-columns.ts', await readModule('layers/layer-columns.ts')],
  ]) {
    assert.equal(/[\u3400-\u9fff\uf900-\ufaff]/.test(source), false, `${name}: no hardcoded CJK`);
  }
});

test('every new column-menu and dialog string exists in both catalogs', () => {
  const keys = [
    'layers.columns.customize',
    'layers.columns.maximize_all',
    'layers.columns.maximize',
    'layers.columns.optimize_all',
    'layers.columns.optimize',
    'layers.columns.freeze',
    'layers.columns.unfreeze',
    'layers.columns.customize_title',
    'layers.columns.customize_hint',
    'layers.columns.move_up',
    'layers.columns.move_down',
    'layers.columns.select_all',
    'layers.columns.clear_all',
    'layers.columns.ok',
    'layers.columns.cancel',
    'layers.columns.help',
    'layers.columns.help_pending',
    'layers.columns.session_only',
  ];
  for (const key of keys) {
    assert.equal(typeof zh[key], 'string', `zh-CN missing ${key}`);
    assert.equal(typeof en[key], 'string', `en missing ${key}`);
    assert.ok(zh[key].trim(), `zh-CN ${key} is not blank`);
    assert.ok(en[key].trim(), `en ${key} is not blank`);
  }
  assert.equal(zh['layers.columns.customize_hint'], '勾选要显示的列。');
});
