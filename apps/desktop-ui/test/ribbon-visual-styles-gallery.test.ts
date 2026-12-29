// Visual Styles gallery contract: the VSCURRENT-backed card model, pending
// reference cards that never dispatch, and the gallery component read as source.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readCss, readModule } from './helpers.ts';
import { VISUAL_STYLES_GALLERY, galleryMenuId } from '../src/ribbon/gallery.ts';
import { VIEW_VISUALIZE_PANEL } from '../src/ribbon/panel-items.ts';
import { RIBBON_TABS } from '../src/ribbon/ribbon-model.ts';
import {
  VISUAL_STYLE_CARDS,
  activeVisualStyleCard,
  visualStyleCommand,
  visualStyleRaw,
  visualStyleToken,
} from '../src/ribbon/visual-styles-gallery.ts';

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');

test('the gallery descriptor is panel data on View > Visualize', () => {
  assert.equal(VISUAL_STYLES_GALLERY.kind, 'visualStyles');
  assert.equal(VIEW_VISUALIZE_PANEL.gallery, VISUAL_STYLES_GALLERY);
  assert.equal(galleryMenuId('view3d'), 'view3d:gallery');
  const carriers = RIBBON_TABS.flatMap(tab => tab.panels).filter(panel => panel.gallery !== undefined);
  assert.equal(carriers.filter(panel => panel.gallery.kind === 'visualStyles').length, 1);
  for (const key of [
    VISUAL_STYLES_GALLERY.labelKey,
    VISUAL_STYLES_GALLERY.hintKey,
    'view.gallery.visual_styles.current',
    'view.gallery.visual_styles.list',
    'view.gallery.visual_styles.none',
    'view.gallery.visual_styles.pending',
  ]) {
    assert.equal(typeof zh[key], 'string', `zh-CN ${key}`);
    assert.equal(typeof en[key], 'string', `en ${key}`);
    assert.ok(zh[key].trim() && en[key].trim(), key);
  }
  // The gallery stays a panel control: it adds no command item and does not
  // reorder or drop the existing 2D/3D, Projection or IBL buttons.
  assert.deepEqual(VIEW_VISUALIZE_PANEL.items.map(item => item.id), ['SWITCH2D3D', 'PROJECTION', 'IBL']);
});

test('the three host tokens are live; the other reference styles are pending', () => {
  const live = VISUAL_STYLE_CARDS.filter(card => card.kind === 'live');
  const pending = VISUAL_STYLE_CARDS.filter(card => card.kind === 'pending');
  assert.deepEqual(live.map(card => [card.token, card.command]), [
    ['WIREFRAME', 'VSCURRENT WIREFRAME'],
    ['SHADED', 'VSCURRENT SHADED'],
    ['XRAY', 'VSCURRENT XRAY'],
  ]);
  assert.deepEqual(VISUAL_STYLE_CARDS.map(card => card.id), [
    'wireframe', 'conceptual', 'hidden', 'realistic', 'shaded', 'sketchy', 'xray',
  ]);
  assert.equal(pending.length, 4);
  for (const card of pending) {
    assert.equal(card.command, null, `${card.id} has no dispatch line`);
    assert.equal(card.token, null, `${card.id} has no token`);
    assert.equal(card.pendingKey, 'view.gallery.visual_styles.pending');
    for (const catalog of [zh, en]) {
      assert.ok(catalog[card.labelKey], card.labelKey);
    }
  }
  for (const card of live) {
    assert.equal(typeof zh[card.labelKey], 'string', card.labelKey);
    assert.equal(typeof en[card.labelKey], 'string', card.labelKey);
    assert.equal(card.pendingKey, undefined);
  }
  assert.deepEqual(
    live.find(card => card.id === 'xray'),
    {
      kind: 'live',
      id: 'xray',
      labelKey: 'view.gallery.visual_styles.xray',
      preview: 'xray',
      command: 'VSCURRENT XRAY',
      token: 'XRAY',
      icon: 'view',
    },
  );
});

test('host visualStyle values map only through the documented tokens', () => {
  assert.equal(visualStyleCommand('WIREFRAME'), 'VSCURRENT WIREFRAME');
  assert.equal(visualStyleCommand('SHADED'), 'VSCURRENT SHADED');
  assert.equal(visualStyleCommand('XRAY'), 'VSCURRENT XRAY');
  for (const [value, token] of [
    ['WIREFRAME', 'WIREFRAME'], ['2dwiframe', null], ['2D', 'WIREFRAME'],
    ['2DWIREFRAME', 'WIREFRAME'], ['SHADED', 'SHADED'],
    ['SHADEDWITHEDGES', 'SHADED'], ['  shaded  ', 'SHADED'],
    ['XRAY', 'XRAY'], ['X-RAY', 'XRAY'], ['x-ray', 'XRAY'], ['  xray  ', 'XRAY'],
    ['SKETCHY', null], ['', null], [null, null], [42, null],
  ]) {
    assert.equal(visualStyleToken(value), token, String(value));
  }
  assert.equal(activeVisualStyleCard('SHADED')?.id, 'shaded');
  assert.equal(activeVisualStyleCard('WIREFRAME')?.id, 'wireframe');
  assert.equal(activeVisualStyleCard('XRAY')?.id, 'xray');
  assert.equal(activeVisualStyleCard('X-RAY')?.id, 'xray');
  assert.equal(activeVisualStyleCard('SKETCHY'), null);
  assert.equal(activeVisualStyleCard(undefined), null);
  assert.equal(visualStyleRaw('  SHADED '), 'SHADED');
  assert.equal(visualStyleRaw('   '), null);
  assert.equal(visualStyleRaw(null), null);
});

test('the component portals a card grid and dispatches only live admitted cards', async () => {
  const component = await readModule('components/RibbonVisualStylesGallery.tsx');
  const ribbon = await readModule('components/Ribbon.tsx');
  assert.ok(component.includes('createPortal'));
  assert.ok(component.includes('document.body'));
  assert.ok(component.includes('aria-haspopup="menu"'));
  assert.ok(component.includes('aria-expanded={open}'));
  assert.ok(component.includes('role="menu"'));
  assert.ok(component.includes('role="menuitemradio"'));
  assert.ok(component.includes('aria-checked={isActive}'));
  assert.ok(component.includes("shell.canCommand(card.command)"), 'admission gates every card');
  assert.ok(component.includes("card.kind === 'live'"));
  assert.ok(component.includes("card.kind === 'pending'"));
  assert.ok(component.includes('disabled={!isEnabled}'));
  assert.ok(component.includes('shell.runCommand(card.command)'));
  assert.ok(component.includes("card.pendingKey"), 'pending cards word their refusal');
  assert.ok(component.includes('DOCUMENT_SCOPED_COMMANDS.includes(card.command)'));
  assert.ok(component.includes("window.addEventListener('resize', placeMenu)"));
  assert.ok(component.includes('[data-visual-style-current="true"]'));
  assert.ok(component.includes('data-visual-style={card.id}'));
  assert.equal(/[\u3400-\u9fff\uf900-\ufaff]/.test(component), false, 'no hardcoded CJK');
  // The ribbon renders both gallery kinds through the shared open-menu state.
  assert.ok(ribbon.includes("import { RibbonVisualStylesGallery } from './RibbonVisualStylesGallery.tsx'"));
  assert.ok(ribbon.includes("panel.gallery?.kind === 'visualStyles'"));
  assert.ok(ribbon.includes('<RibbonVisualStylesGallery'));
  assert.ok(ribbon.includes("closest?.('.ribbon-vstyle')"));
});

test('the visual styles gallery CSS keeps cards readable in both themes', async () => {
  const css = await readCss();
  const trigger = css.match(/\.ribbon-vstyle__trigger\s*\{([^}]*)\}/);
  assert.ok(trigger, 'expected the visual styles trigger rule');
  assert.match(trigger[1], /height:\s*26px/);
  assert.match(trigger[1], /background:\s*var\(--field\)/);
  const menu = css.match(/\.ribbon-vstyle__menu\s*\{([^}]*)\}/);
  assert.ok(menu, 'expected the card-grid menu rule');
  assert.match(menu[1], /grid-template-columns:\s*repeat\(2/);
  const card = css.match(/\.ribbon-vstyle__card\s*\{([^}]*)\}/);
  assert.ok(card, 'expected the card rule');
  assert.match(card[1], /background:\s*var\(--field\)/);
  assert.match(css, /\.ribbon-vstyle__card:disabled\s*\{[^}]*cursor:\s*not-allowed/);
  assert.match(css, /\.ribbon-vstyle__card\.is-current\s*\{[^}]*border-color:\s*var\(--accent\)/);
  assert.match(css, /\.ribbon-vstyle__preview\.is-shaded \.ribbon-vstyle__face\s*\{[^}]*fill:\s*currentColor/);
  assert.match(css, /\.ribbon-vstyle__card\.is-pending \.ribbon-vstyle__face\s*\{[^}]*stroke-dasharray/);
});
