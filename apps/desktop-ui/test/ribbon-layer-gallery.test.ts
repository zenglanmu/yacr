// Ribbon current-layer gallery contract: the pure layer projections, the panel
// wiring that carries the gallery without changing the item dispatch model, and
// the component's host/accessibility obligations read as source (no DOM).
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readCss, readModule } from './helpers.ts';
import {
  LAYER_GALLERY,
  currentGalleryLayer,
  galleryLayerMarks,
  galleryMenuId,
  galleryMenuPlacement,
  orderGalleryLayers,
} from '../src/ribbon/gallery.ts';
import { HOME_LAYERS_PANEL } from '../src/ribbon/panel-items.ts';
import { RIBBON_TABS, offeredItems, offeredPanels } from '../src/ribbon/ribbon-model.ts';

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');

function row(name, overrides = {}) {
  return {
    name,
    visible: true,
    databaseVisible: true,
    overridden: false,
    current: false,
    color: { aci: 7, rgb: '#ffffff' },
    linetype: 'Continuous',
    lineweight: 'ByLayer',
    transparency: '0',
    locked: false,
    frozen: false,
    off: false,
    plottable: true,
    ...overrides,
  };
}

const ROWS = [
  row('0', { current: true, color: { aci: 7, rgb: '#ffffff' } }),
  row('WALLS', { color: { aci: 1, rgb: '#ff0000' } }),
  row('LOCKED', { locked: true, off: true, frozen: true }),
];

test('the layer gallery descriptor is panel data on the Home Layers panel', () => {
  assert.equal(LAYER_GALLERY.kind, 'layers');
  assert.equal(HOME_LAYERS_PANEL.gallery, LAYER_GALLERY);
  assert.equal(galleryMenuId('layers'), 'layers:gallery');
  for (const key of [LAYER_GALLERY.labelKey, LAYER_GALLERY.hintKey]) {
    assert.equal(typeof zh[key], 'string', `zh-CN ${key}`);
    assert.equal(typeof en[key], 'string', `en ${key}`);
    assert.ok(zh[key].trim() && en[key].trim(), key);
  }
  const carriers = RIBBON_TABS.flatMap(tab => tab.panels).filter(panel => panel.gallery !== undefined);
  assert.deepEqual(carriers.map(panel => panel.gallery.id).sort(), ['current-color-gallery', 'dim-style-gallery', 'layer-gallery', 'text-style-gallery', 'visual-style-gallery']);
  // A gallery is not a command item: it adds no dispatch token and does not
  // change the palette-only carrier rule for the panel's item list.
  assert.equal(HOME_LAYERS_PANEL.items.some(item => item.gallery !== undefined), false);
  assert.deepEqual(offeredItems(HOME_LAYERS_PANEL.items, false), []);
  assert.equal(offeredItems(HOME_LAYERS_PANEL.items, true), HOME_LAYERS_PANEL.items);
  const home = RIBBON_TABS.find(tab => tab.id === 'home');
  assert.equal(offeredPanels(home.panels, false).some(panel => panel.id === 'layers'), false);
});

test('the gallery projection puts the current layer first and keeps host order', () => {
  const state = { layers: ROWS, active: '0' };
  assert.equal(currentGalleryLayer(state)?.name, '0');
  const ordered = orderGalleryLayers(state);
  assert.deepEqual(ordered.map(entry => entry.name), ['0', 'WALLS', 'LOCKED']);
  assert.notEqual(ordered, ROWS, 'a fresh array is returned');
  assert.equal(ROWS[0].name, '0', 'the host row order is untouched');

  // The fallback reads `active` when no row carries the current flag.
  const noFlag = { layers: [row('A'), row('B', { current: false })], active: 'B' };
  assert.equal(currentGalleryLayer(noFlag)?.name, 'B');
  assert.deepEqual(orderGalleryLayers(noFlag).map(entry => entry.name), ['B', 'A']);

  // No current row and no matching active name: host order, no invented row.
  const none = { layers: [row('A'), row('B')], active: 'GONE' };
  assert.equal(currentGalleryLayer(none), null);
  assert.deepEqual(orderGalleryLayers(none).map(entry => entry.name), ['A', 'B']);
  assert.equal(currentGalleryLayer({ layers: [], active: null }), null);
});

test('gallery state marks are read from the host row, never guessed', () => {
  assert.deepEqual(galleryLayerMarks(ROWS[0]), []);
  assert.deepEqual(galleryLayerMarks(ROWS[2]).map(mark => [mark.key, mark.icon, mark.labelKey]), [
    ['off', 'lightbulbOff', 'layers.off'],
    ['frozen', 'snowflake', 'layers.frozen'],
    ['locked', 'lock', 'layers.locked'],
  ]);
  assert.deepEqual(galleryLayerMarks(null), []);
});

test('the gallery shares the palette store and writes the active layer through it', async () => {
  const component = await readModule('components/RibbonLayerGallery.tsx');
  const palette = await readModule('components/LayersPalette.tsx');
  const shared = await readModule('layers/shared-store.ts');
  assert.ok(shared.includes('createLayersStore(invoke)'));
  assert.ok(shared.includes('export function sharedLayersStore()'));
  assert.ok(component.includes('sharedLayersStore()'), 'the gallery subscribes to the shared store');
  assert.ok(palette.includes('sharedLayersStore()'), 'the palette subscribes to the same store');
  assert.equal(palette.includes('createLayersStore(invoke)'), false, 'the palette no longer owns a private store');
  assert.ok(component.includes('useSyncExternalStore(store.subscribe, store.getState)'));
  assert.ok(component.includes('void store.load()'), 'opening/mounting refreshes from the host');
  assert.ok(component.includes('store.setActive(name)'), 'choosing a row writes the host active layer');
  assert.ok(component.includes('layersPaletteMessage(t, null, { kind: \'mutation\', reason })'),
    'failures reuse the palette refusal wording');
  assert.equal(/[\u3400-\u9fff\uf900-\ufaff]/.test(component), false, 'no hardcoded CJK');
  assert.equal(/[\u3400-\u9fff\uf900-\ufaff]/.test(shared), false, 'no hardcoded CJK');
});

test('the gallery is an accessible portalled popover wired by the ribbon', async () => {
  const component = await readModule('components/RibbonLayerGallery.tsx');
  const ribbon = await readModule('components/Ribbon.tsx');
  const domainBand = await readModule('domains/ui/DomainRibbonBand.tsx');
  assert.ok(ribbon.includes("import { RibbonLayerGallery } from './RibbonLayerGallery.tsx'"));
  assert.ok(ribbon.includes("panel.gallery?.kind === 'layers' && palettesOffered(shell)"));
  assert.ok(ribbon.includes('galleryMenuId(panel.id)'));
  assert.ok(ribbon.includes('<RibbonLayerGallery'));
  assert.ok(ribbon.includes("closest?.('.ribbon-gallery__menu')"), 'clicks inside the portalled menu stay open');
  assert.ok(domainBand.includes("closest?.('.ribbon-gallery__menu')"));
  assert.equal(ribbon.includes('runCommand(\'LAYER\')'), false, 'no ad-hoc palette command in the ribbon');

  assert.ok(component.includes('aria-haspopup="menu"'));
  assert.ok(component.includes('aria-expanded={open}'));
  assert.ok(component.includes("t('layers.gallery.current', { name: current.name })"));
  assert.ok(component.includes('role="menu"'));
  assert.ok(component.includes('role="menuitemradio"'));
  assert.ok(component.includes('aria-checked={isCurrent}'));
  assert.ok(component.includes("t('layers.gallery.list')"));
  assert.ok(component.includes("t('layers.gallery.loading')"));
  assert.ok(component.includes("t('layers.manager_title')"), 'the footer opens the Layer Properties Manager');
  assert.ok(component.includes("shell.runCommand('LAYER')"));
  for (const key of ['ArrowDown', 'ArrowUp', 'Home', 'End']) {
    assert.ok(component.includes(`event.key === '${key}'`) || component.includes('moveFocus('), key);
  }
  assert.ok(component.includes('createPortal'), 'the popover is portalled to the viewport like the QAT menu');
  assert.ok(component.includes('document.body'));
  assert.ok(component.includes('className="ribbon-gallery__menu"'));
  assert.ok(component.includes("window.addEventListener('resize', placeMenu)"), 're-anchored on resize');
  assert.ok(component.includes('galleryMenuPlacement('), 'placement uses the shared viewport clamp helper');
  const narrow = galleryMenuPlacement({
    anchor: { left: 40, bottom: 26 },
    preferredWidth: 232,
    viewport: { width: 150, height: 120 },
  });
  assert.equal(narrow.width, 134, 'the preferred width shrinks to the narrow viewport');
  assert.equal(narrow.left, 8, 'clamped to the viewport margin');
  assert.ok(narrow.left + narrow.width <= 150 - 8, 'never overflows the right edge');
  assert.ok(narrow.top + narrow.maxHeight <= 120 - 8, 'never overflows the bottom edge');
  assert.ok(component.includes('[data-layer-current="true"]'), 'focus lands on the current row when opened');
});

test('the gallery popover floats over the drawing without changing the fixed band', async () => {
  const css = await readCss();
  assert.match(css, /\.ribbon-gallery\s*\{[^}]*flex:\s*none/);
  const trigger = css.match(/\.ribbon-gallery__trigger\s*\{([^}]*)\}/);
  assert.ok(trigger, 'expected the gallery trigger rule');
  assert.match(trigger[1], /height:\s*26px/);
  assert.match(trigger[1], /background:\s*var\(--field\)/);
  const menu = css.match(/\.ribbon-gallery__menu\s*\{([^}]*)\}/);
  assert.ok(menu, 'expected the gallery dropdown rule');
  assert.match(menu[1], /position:\s*fixed/);
  assert.match(menu[1], /z-index:\s*50/);
  assert.match(menu[1], /overflow-y:\s*auto/);
  assert.match(menu[1], /animation:\s*none/);
  // The existing in-band variant menu keeps its own band-confined contract.
  const variant = css.match(/\.ribbon-panel__menu\s*\{([^}]*)\}/);
  assert.ok(variant);
  assert.match(variant[1], /position:\s*absolute/);
  assert.match(variant[1], /max-height:\s*100%/);
});
