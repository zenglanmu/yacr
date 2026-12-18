// Layer Properties Manager collapsible filter-list pane (AutoCAD 2024 anatomy):
// official predefined order, pending placeholders, toolbar buttons, invert and
// the shared ContextMenu wiring.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readCss, readModule } from './helpers.ts';
import {
  LAYER_FILTER_KEYS,
  LAYER_PREDEFINED_FILTERS,
  LAYER_STATE_FILTER_KEYS,
  layerFilterLabelKey,
} from '../src/layers/layer-filter.ts';

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');

test('the filter pane lists the official predefined filters first and then the state group', async () => {
  const pane = await readModule('components/LayersFilterPane.tsx');
  assert.ok(pane.includes('LAYER_PREDEFINED_FILTERS.map'));
  assert.ok(pane.includes('LAYER_STATE_FILTER_KEYS.map'));
  assert.ok(pane.includes('t(entry.labelKey)'));
  assert.ok(pane.includes('t(layerFilterLabelKey(key))'));
  assert.ok(pane.includes('data-filter={key}'));
  assert.ok(pane.includes('data-filter-pending={entry.id}'));
  assert.ok(pane.includes('aria-pressed={active}'));
  assert.ok(pane.includes('layers__filter-item--root'));
  assert.ok(pane.includes('layers__filter-item is-pending'));
  assert.ok(pane.includes('disabled'), 'the unmodelled predefined entries are disabled');
  assert.ok(pane.includes("t('layers.filters.state_group')"));
  assert.ok(pane.includes('className="layers__invert-box"'));
  assert.ok(pane.includes("t('layers.filter.invert')"));
  for (const entry of LAYER_PREDEFINED_FILTERS) {
    assert.equal(typeof zh[entry.labelKey], 'string', `zh-CN ${entry.labelKey}`);
    assert.equal(typeof en[entry.labelKey], 'string', `en ${entry.labelKey}`);
    if (entry.pendingKey) {
      assert.equal(typeof zh[entry.pendingKey], 'string', `zh-CN ${entry.pendingKey}`);
      assert.equal(typeof en[entry.pendingKey], 'string', `en ${entry.pendingKey}`);
    }
    if (entry.hintKey) {
      assert.equal(typeof zh[entry.hintKey], 'string', `zh-CN ${entry.hintKey}`);
      assert.equal(typeof en[entry.hintKey], 'string', `en ${entry.hintKey}`);
    }
  }
  for (const key of LAYER_FILTER_KEYS) {
    const labelKey = layerFilterLabelKey(key);
    assert.equal(typeof zh[labelKey], 'string', `zh-CN ${labelKey}`);
    assert.equal(typeof en[labelKey], 'string', `en ${labelKey}`);
  }
  assert.equal(zh['layers.filter.all'], '全部');
  assert.equal(en['layers.filter.all'], 'All');
  assert.equal(en['layers.filter.used'], 'All Used Layers');
  assert.ok(LAYER_STATE_FILTER_KEYS.length === 5);
  assert.ok(zh['layers.filters.title'].trim() && en['layers.filters.title'].trim());
  assert.ok(zh['layers.filters.toggle'].trim() && en['layers.filters.toggle'].trim());
  assert.ok(zh['layers.filters.state_group'].trim() && en['layers.filters.state_group'].trim());
});

test('the Filters toolbar carries the disabled pending New Property/Group Filter buttons', async () => {
  const pane = await readModule('components/LayersFilterPane.tsx');
  assert.ok(pane.includes('layers__filters-tools'));
  assert.ok(pane.includes('role="toolbar"'));
  assert.ok(pane.includes("t('layers.filters.toolbar')"));
  assert.ok(pane.includes("t('layers.filters.new_property_filter')"));
  assert.ok(pane.includes("t('layers.filters.new_group_filter')"));
  assert.ok(pane.includes('layers__filter-tool'));
  assert.ok(pane.includes('data-pending-key="layers.filters.pending.filter_model"'));
  assert.ok(pane.includes('title={toolPending}'));
  assert.ok(pane.includes("const toolPending = t('layers.filters.pending.filter_model');"));
  // Both toolbar buttons are disabled pending controls and carry no onClick:
  // there is no fake create action and no dialog to open.
  const toolButtons = pane.split('className="layers__filter-tool"').slice(1);
  assert.equal(toolButtons.length, 2, 'two official toolbar buttons');
  for (const chunk of toolButtons) {
    const button = chunk.slice(0, chunk.indexOf('</button>'));
    assert.ok(button.includes('disabled'), 'the toolbar button is disabled');
    assert.equal(button.includes('onClick'), false, 'a pending toolbar button has no fake handler');
  }
  for (const key of ['layers.filters.new_property_filter', 'layers.filters.new_group_filter',
    'layers.filters.toolbar', 'layers.filters.pending.filter_model']) {
    assert.equal(typeof zh[key], 'string', `zh-CN ${key}`);
    assert.equal(typeof en[key], 'string', `en ${key}`);
    assert.ok(zh[key].trim() && en[key].trim(), key);
  }
  assert.equal(en['layers.filters.new_property_filter'], 'New Property Filter');
  assert.equal(en['layers.filters.new_group_filter'], 'New Group Filter');
});

test('the pane portals the shared ContextMenu for the filter list and writes real flag actions', async () => {
  const pane = await readModule('components/LayersFilterPane.tsx');
  assert.ok(pane.includes("import { createPortal } from 'react-dom';"));
  assert.ok(pane.includes("import { ContextMenu } from './ContextMenu.tsx';"));
  assert.ok(pane.includes("import { filterListContextMenu, runLayerFilterMenuAction } from '../layers/layer-filter-menu.ts';"));
  assert.ok(pane.includes('onContextMenu={openFilterMenu}'));
  assert.ok(pane.includes('onKeyDown={onFilterListKeyDown}'));
  assert.ok(pane.includes('event.preventDefault();'));
  assert.ok(pane.includes('event.clientX'));
  assert.ok(pane.includes('event.clientY'));
  assert.ok(pane.includes("event.key !== 'ContextMenu'"));
  assert.ok(pane.includes("event.shiftKey && event.key === 'F10'"));
  assert.ok(pane.includes('filterListContextMenu({ busy: layersState.busy, layerCount: matchedCount })'));
  assert.ok(pane.includes('createPortal('));
  assert.ok(pane.includes('document.body'));
  assert.ok(pane.includes('onRun={runFilterMenu}'));
  assert.ok(pane.includes('onDismiss={options => dismissFilterMenu(options.restoreFocus === true)}'));
  assert.ok(pane.includes('runLayerFilterMenuAction(item.id, {'));
  assert.ok(pane.includes('store.setProperty(name, flag, payload)'));
  assert.ok(pane.includes('sharedLayersStore()'));
  assert.ok(pane.includes('useSyncExternalStore(store.subscribe, store.getState)'));
  assert.ok(pane.includes('filterLayersByState(store.getState().layers, filter)'));
});

test('the palette renders the pane beside the table and the toolbar toggles it', async () => {
  const palette = await readModule('components/LayersPalette.tsx');
  const tools = await readModule('components/LayersPaletteTools.tsx');
  const css = await readCss();
  assert.ok(palette.includes('const [filtersOpen, setFiltersOpen] = useState(true);'));
  assert.ok(palette.includes('<div className="layers__split">'));
  assert.ok(palette.includes('{filtersOpen ? ('));
  assert.ok(palette.includes('<LayersFilterPane'));
  assert.ok(tools.includes('pressed={filtersOpen}'));
  assert.ok(tools.includes('onClick={onToggleFilters}'));
  assert.equal(tools.includes('layers__filter-select'), false, 'the compact select moved into the pane');
  assert.ok(css.includes('.layers__split'));
  assert.ok(css.includes('.layers__filters'));
  assert.ok(css.includes('flex: 0 0 150px'));
  assert.ok(css.includes('.layers__filter-item.is-active'));
  assert.ok(css.includes('.layers__filters-tools'));
  assert.ok(css.includes('.layers__filter-tool'));
  assert.ok(css.includes('.layers__filter-group'));
  assert.ok(css.includes('.layers__filter-item.is-pending'));
  assert.ok(css.includes('cad-context-item-layer_filter.visibility.'));
});

test('the filter pane and its model carry no hardcoded CJK', async () => {
  const cjk = /[\u3400-\u9fff]/;
  assert.equal(cjk.test(await readModule('components/LayersFilterPane.tsx')), false);
  assert.equal(cjk.test(await readModule('layers/layer-filter.ts')), false);
  assert.equal(cjk.test(await readModule('layers/layer-filter-menu.ts')), false);
});
