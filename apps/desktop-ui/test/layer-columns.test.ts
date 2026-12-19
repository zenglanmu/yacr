// Layer Properties Manager column visibility (AutoCAD 2024 Column Names menu).
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readCss, readModule } from './helpers.ts';
import {
  DEFAULT_LAYER_COLUMN_VISIBILITY,
  DEFAULT_LAYER_COLUMN_WIDTHS,
  LAYER_COLUMN_KEYBOARD_STEP,
  LAYER_COLUMN_MAX_WIDTH,
  LAYER_COLUMN_MIN_WIDTH,
  LAYER_COLUMN_MENU_IDS,
  LAYER_COLUMN_MENU_PENDING_IDS,
  LAYER_COLUMNS,
  LAYER_PENDING_COLUMNS,
  clampLayerColumnWidth,
  isLayerColumnKey,
  isLayerColumnVisible,
  layerColumnMenu,
  layerColumnDefaultWidth,
  layerColumnWidth,
  layerColumnWidthExpression,
  layerColumnsCustomized,
  layerGridTemplate,
  resetLayerColumnWidths,
  setLayerColumnWidth,
  toggleLayerColumn,
} from '../src/layers/layer-columns.ts';

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');

test('the default grid template matches the stylesheet and hiding drops one track', async () => {
  const css = await readModule('layers-palette.css');
  const defaultTemplate = '28px minmax(110px, 1fr) 30px 30px 30px 34px 82px 82px 66px 72px 56px';
  assert.ok(css.includes(`--layers-grid: ${defaultTemplate};`), 'CSS default stays the fixture grid');
  assert.equal(layerGridTemplate(DEFAULT_LAYER_COLUMN_VISIBILITY), defaultTemplate);
  assert.equal(layerColumnsCustomized(DEFAULT_LAYER_COLUMN_VISIBILITY), false);
  const noLinetype = toggleLayerColumn(DEFAULT_LAYER_COLUMN_VISIBILITY, 'linetype');
  assert.equal(isLayerColumnVisible(noLinetype, 'linetype'), false);
  assert.equal(isLayerColumnVisible(DEFAULT_LAYER_COLUMN_VISIBILITY, 'linetype'), true, 'inputs are not mutated');
  assert.equal(layerGridTemplate(noLinetype), '28px minmax(110px, 1fr) 30px 30px 30px 34px 82px 66px 72px 56px');
  assert.equal(layerColumnsCustomized(noLinetype), true);
  const hiddenAll = LAYER_COLUMNS.reduce((acc, column) => toggleLayerColumn(acc, column.key), DEFAULT_LAYER_COLUMN_VISIBILITY);
  assert.equal(layerGridTemplate(hiddenAll), '56px', 'the actions column always remains');
});

test('the column-label menu models real checked toggles and reset', () => {
  const menu = layerColumnMenu(DEFAULT_LAYER_COLUMN_VISIBILITY);
  assert.equal(menu.sections.length, 3);
  const visibilityItems = menu.sections[0].items;
  // The modelled columns are real checkboxes; the official columns this build
  // does not model follow as disabled pending rows (never toggles).
  assert.deepEqual(
    visibilityItems.map(item => item.id),
    [
      ...LAYER_COLUMNS.map(column => `${LAYER_COLUMN_MENU_IDS.togglePrefix}${column.key}`),
      ...LAYER_COLUMN_MENU_PENDING_IDS,
    ],
  );
  const toggles = visibilityItems.slice(0, LAYER_COLUMNS.length);
  const pendingItems = visibilityItems.slice(LAYER_COLUMNS.length);
  assert.ok(toggles.every(item => item.checked === true));
  assert.ok(toggles.every(item => item.enabled));
  assert.equal(pendingItems.length, LAYER_PENDING_COLUMNS.length);
  assert.ok(pendingItems.every(item => item.enabled === false), 'unmodelled columns are disabled');
  assert.ok(pendingItems.every(item => item.checked === undefined), 'a pending column is never checked');
  assert.ok(pendingItems.every(item => typeof item.pendingKey === 'string'), 'each pending column names its reason');
  assert.deepEqual(
    pendingItems.map(item => item.key),
    LAYER_PENDING_COLUMNS.map(column => column.labelKey),
  );
  // The official column names in official order, then their pending sentences.
  assert.deepEqual(
    LAYER_PENDING_COLUMNS.map(column => en[column.labelKey]),
    [
      'Plot Style', 'New VP Freeze', 'VP Freeze', 'VP Color', 'VP Linetype',
      'VP Lineweight', 'VP Transparency', 'VP Plot Style', 'Description',
    ],
  );
  for (const column of LAYER_PENDING_COLUMNS) {
    assert.equal(typeof zh[column.labelKey], 'string', `zh-CN ${column.labelKey}`);
    assert.equal(typeof zh[column.pendingKey], 'string', `zh-CN ${column.pendingKey}`);
    assert.equal(typeof en[column.pendingKey], 'string', `en ${column.pendingKey}`);
    assert.ok(zh[column.pendingKey].trim() && en[column.pendingKey].trim(), column.pendingKey);
  }
  assert.deepEqual(menu.sections[1].items.map(item => item.id), [
    LAYER_COLUMN_MENU_IDS.customize,
    LAYER_COLUMN_MENU_IDS.maximizeAll,
    LAYER_COLUMN_MENU_IDS.maximize,
    LAYER_COLUMN_MENU_IDS.optimizeAll,
    LAYER_COLUMN_MENU_IDS.optimize,
    LAYER_COLUMN_MENU_IDS.freeze,
  ]);
  assert.equal(menu.sections[2].items[0].id, LAYER_COLUMN_MENU_IDS.reset);
  // A pending id never shares the toggle prefix, so no dispatcher can toggle it.
  assert.equal(LAYER_COLUMN_MENU_PENDING_IDS.some(id => id.startsWith(LAYER_COLUMN_MENU_IDS.togglePrefix)), false);
  assert.equal(LAYER_PENDING_COLUMNS.some(column => isLayerColumnKey(column.key)), false,
    'a pending column has no modelled table track');
  const hidden = layerColumnMenu(toggleLayerColumn(DEFAULT_LAYER_COLUMN_VISIBILITY, 'color'));
  assert.equal(hidden.sections[0].items.find(item => item.id.endsWith('.color'))?.checked, false);
  for (const column of LAYER_COLUMNS) {
    assert.equal(typeof zh[column.labelKey], 'string', `zh-CN ${column.labelKey}`);
    assert.equal(typeof en[column.labelKey], 'string', `en ${column.labelKey}`);
  }
  assert.ok(zh['layers.columns.reset'].trim() && en['layers.columns.reset'].trim());
});

test('the palette wires the local column menu without touching host writes', async () => {
  const palette = await readModule('components/LayersPalette.tsx');
  const css = await readModule('layers-palette.css');
  assert.ok(palette.includes('onContextMenu={event => {'));
  assert.ok(palette.includes('layerColumnMenu(columnVisibility, { order: columnOrder, current: currentColumn, frozenThrough })'));
  assert.ok(palette.includes('toggleLayerColumn(current, key)'));
  assert.ok(palette.includes('DEFAULT_LAYER_COLUMN_VISIBILITY'));
  assert.ok(palette.includes('hiddenColumnClasses'));
  assert.ok(palette.includes('--layers-grid'));
  assert.ok(palette.includes('restoreColumnFocus'));
  assert.equal(palette.includes('cad_set_layer_column'), false, 'column visibility is a local view, never a host write');
  for (const key of LAYER_COLUMNS.map(column => column.key)) {
    assert.ok(css.includes(`.layers.is-hide-${key}`), `CSS hides ${key}`);
  }
});

test('column widths clamp to the supported range and keep the default template untouched', () => {
  assert.equal(LAYER_COLUMN_MIN_WIDTH, 24);
  assert.equal(LAYER_COLUMN_MAX_WIDTH, 480);
  assert.equal(LAYER_COLUMN_KEYBOARD_STEP, 8);
  assert.equal(clampLayerColumnWidth(0), 24);
  assert.equal(clampLayerColumnWidth(24), 24);
  assert.equal(clampLayerColumnWidth(82.6), 83);
  assert.equal(clampLayerColumnWidth(480), 480);
  assert.equal(clampLayerColumnWidth(9999), 480);
  assert.equal(clampLayerColumnWidth(Number.NaN), 24);
  const nameColumn = LAYER_COLUMNS.find(column => column.key === 'name');
  const colorColumn = LAYER_COLUMNS.find(column => column.key === 'color');
  assert.equal(layerColumnDefaultWidth(nameColumn), 110, 'the first px in minmax is the drag baseline');
  assert.equal(layerColumnDefaultWidth(colorColumn), 82);
  assert.equal(layerColumnWidth(DEFAULT_LAYER_COLUMN_WIDTHS, 'color'), null);
  assert.equal(layerColumnWidthExpression(colorColumn, DEFAULT_LAYER_COLUMN_WIDTHS), '82px');
  assert.equal(
    layerGridTemplate(DEFAULT_LAYER_COLUMN_VISIBILITY, DEFAULT_LAYER_COLUMN_WIDTHS),
    '28px minmax(110px, 1fr) 30px 30px 30px 34px 82px 82px 66px 72px 56px',
  );
  assert.equal(layerColumnsCustomized(DEFAULT_LAYER_COLUMN_VISIBILITY, DEFAULT_LAYER_COLUMN_WIDTHS), false);
});

test('resizing one column swaps only that track and resets with the default state', () => {
  const resized = setLayerColumnWidth(DEFAULT_LAYER_COLUMN_WIDTHS, 'color', 120);
  assert.deepEqual(resized, { color: 120 });
  assert.deepEqual(DEFAULT_LAYER_COLUMN_WIDTHS, {}, 'the input record is not mutated');
  assert.equal(layerColumnWidth(resized, 'color'), 120);
  assert.equal(layerColumnWidth(resized, 'linetype'), null);
  assert.equal(layerColumnsCustomized(DEFAULT_LAYER_COLUMN_VISIBILITY, resized), true);
  assert.equal(
    layerGridTemplate(DEFAULT_LAYER_COLUMN_VISIBILITY, resized),
    '28px minmax(110px, 1fr) 30px 30px 30px 34px 120px 82px 66px 72px 56px',
    'only the resized column becomes a fixed pixel track',
  );
  const clamped = setLayerColumnWidth(setLayerColumnWidth(DEFAULT_LAYER_COLUMN_WIDTHS, 'plot', 2), 'name', 9999);
  assert.equal(
    layerGridTemplate(DEFAULT_LAYER_COLUMN_VISIBILITY, clamped),
    '28px 480px 30px 30px 30px 24px 82px 82px 66px 72px 56px',
  );
  // A hidden column drops its track even when a width is stored for it.
  const hiddenWithWidth = toggleLayerColumn(DEFAULT_LAYER_COLUMN_VISIBILITY, 'linetype');
  const mixed = setLayerColumnWidth(DEFAULT_LAYER_COLUMN_WIDTHS, 'color', 150);
  assert.equal(
    layerGridTemplate(hiddenWithWidth, mixed),
    '28px minmax(110px, 1fr) 30px 30px 30px 34px 150px 66px 72px 56px',
  );
  // Restoring the defaults drops both visibility and width customizations.
  assert.equal(
    layerGridTemplate(DEFAULT_LAYER_COLUMN_VISIBILITY, DEFAULT_LAYER_COLUMN_WIDTHS),
    layerGridTemplate(DEFAULT_LAYER_COLUMN_VISIBILITY),
  );
  assert.equal(resetLayerColumnWidths(), DEFAULT_LAYER_COLUMN_WIDTHS);
  assert.deepEqual(resetLayerColumnWidths(), {});
});

test('the column resizer is keyboard reachable and never talks to the host', async () => {
  const resizer = await readModule('components/LayerColumnResizer.tsx');
  assert.ok(resizer.includes('role="separator"'));
  assert.ok(resizer.includes('aria-orientation="vertical"'));
  assert.ok(resizer.includes('aria-valuemin={minWidth}'));
  assert.ok(resizer.includes('aria-valuemax={maxWidth}'));
  assert.ok(resizer.includes('aria-valuenow='));
  assert.ok(resizer.includes('tabIndex={0}'));
  assert.ok(resizer.includes("event.key !== 'ArrowLeft' && event.key !== 'ArrowRight'"));
  assert.ok(resizer.includes('setPointerCapture'));
  assert.ok(resizer.includes('releasePointerCapture'));
  assert.ok(resizer.includes('onPointerCancel='));
  assert.ok(resizer.includes('onLostPointerCapture='));
  assert.ok(resizer.includes('onBlur='));
  assert.ok(resizer.includes('event.preventDefault()'));
  assert.ok(resizer.includes('event.stopPropagation()'));
  assert.equal(resizer.includes('invoke'), false, 'resizing never sends an IPC request');
  assert.equal(resizer.includes('localStorage'), false, 'column widths are not persisted');
  assert.equal(resizer.includes('cad_'), false, 'resizing never writes the host');
});

test('the palette wires local column widths, hides handles for hidden columns, and resets both', async () => {
  const palette = await readModule('components/LayersPalette.tsx');
  const css = await readModule('layers-palette.css');
  assert.ok(palette.includes("import { LayerColumnResizer } from './LayerColumnResizer.tsx';"));
  assert.ok(palette.includes('const [columnWidths, setColumnWidths] = useState<LayerColumnWidths>(DEFAULT_LAYER_COLUMN_WIDTHS);'));
  assert.ok(palette.includes("const [resizingColumn, setResizingColumn] = useState<LayerColumnKey | null>(null);"));
  assert.ok(palette.includes('const columnResizer = (key: LayerColumnKey) => {'));
  assert.ok(palette.includes('if (!column || !isLayerColumnVisible(columnVisibility, key)) return null;'));
  assert.ok(palette.includes('onResize={next => setColumnWidths(current => setLayerColumnWidth(current, key, next))}'));
  assert.ok(palette.includes('setColumnWidths(resetLayerColumnWidths())'), 'Restore All Columns to Defaults resets widths too');
  assert.ok(palette.includes('layerColumnsCustomized(columnVisibility, columnWidths, columnOrder)'));
  assert.ok(palette.includes('layerGridTemplate(columnVisibility, columnWidths, columnOrder)'));
  assert.ok(palette.includes("resizingColumn ? 'is-resizing-column' : ''"));
  assert.equal(palette.includes('localStorage'), false, 'column widths are not persisted');
  assert.equal(css.includes('.layers__resizer {'), true);
  assert.ok(css.includes('cursor: col-resize'));
  assert.ok(css.includes('touch-action: none'));
  assert.ok(css.includes('.layers.is-resizing-column'));
  assert.ok(css.includes('.layers__column {\n  display: flex; align-items: center;\n  position: relative;'));
});

test('the resize handle strings live in both catalogs with matching placeholders', () => {
  for (const key of ['layers.column.resize', 'layers.columns.resize_hint']) {
    assert.equal(typeof zh[key], 'string', `zh-CN ${key}`);
    assert.equal(typeof en[key], 'string', `en ${key}`);
    assert.ok(zh[key].trim() && en[key].trim());
  }
  assert.ok(zh['layers.column.resize'].includes('{column}'));
  assert.ok(en['layers.column.resize'].includes('{column}'));
});
