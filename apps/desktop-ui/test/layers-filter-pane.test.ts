// Layer Properties Manager collapsible filter-list pane (AutoCAD 2024 anatomy).
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';
import { LAYER_FILTER_KEYS, layerFilterLabelKey } from '../src/layers/layer-filter.ts';

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');

test('the filter pane lists every real filter key from the catalog and keeps invert', async () => {
  const pane = await readModule('components/LayersFilterPane.tsx');
  assert.ok(pane.includes('LAYER_FILTER_KEYS.map'));
  assert.ok(pane.includes('t(layerFilterLabelKey(key))'));
  assert.ok(pane.includes('aria-pressed={active}'));
  assert.ok(pane.includes('data-filter={key}'));
  assert.ok(pane.includes('className="layers__invert-box"'));
  for (const key of LAYER_FILTER_KEYS) {
    const labelKey = layerFilterLabelKey(key);
    assert.equal(typeof zh[labelKey], 'string', `zh-CN ${labelKey}`);
    assert.equal(typeof en[labelKey], 'string', `en ${labelKey}`);
  }
  assert.ok(zh['layers.filters.title'].trim() && en['layers.filters.title'].trim());
  assert.ok(zh['layers.filters.toggle'].trim() && en['layers.filters.toggle'].trim());
  assert.equal(zh['layers.filter.all'], '全部');
  assert.equal(en['layers.filter.all'], 'All');
});

test('the palette renders the pane beside the table and the toolbar toggles it', async () => {
  const palette = await readModule('components/LayersPalette.tsx');
  const tools = await readModule('components/LayersPaletteTools.tsx');
  const css = await readModule('layers-palette.css');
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
});
