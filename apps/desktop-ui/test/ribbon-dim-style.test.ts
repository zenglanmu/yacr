// Annotate > Dimensions Dimension Style drop-down contract: the gallery
// descriptor on the panel, the pure `cad_status` projection (no data -> no
// control), and the component's real `DIMSTYLE SET` dispatch through the one
// command funnel.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readCss, readModule } from './helpers.ts';
import { DIM_STYLE_GALLERY, dimStyleGalleryView, galleryMenuId } from '../src/ribbon/gallery.ts';
import { ANNOTATE_DIMENSION_PANEL } from '../src/ribbon/panel-items.ts';
import { DIMEDIT_OPTION_ITEMS, DIMTEDIT_OPTION_ITEMS } from '../src/ribbon/contextual-dimension.ts';
import { RIBBON_TABS } from '../src/ribbon/ribbon-model.ts';
import { dimStyleSetCommand } from '../src/properties/dimension-style.ts';

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');

const row = (name, current = false) => ({
  name,
  current,
  textHeight: 2.5,
  arrowSize: 2.5,
  extOffset: 0.625,
  extBeyond: 1.25,
  textGap: 0.625,
  scale: 1,
  decimals: 2,
  centerMark: 2.5,
  linearFactor: 1,
  rounding: 0,
  textStyleName: 'Standard',
});

const loaded = { documentLabel: 'fixture.dwg', loading: false };

test('the Dimension Style gallery descriptor sits on the Annotate Dimension panel', () => {
  assert.equal(DIM_STYLE_GALLERY.kind, 'dimStyle');
  assert.equal(DIM_STYLE_GALLERY.id, 'dim-style-gallery');
  assert.equal(ANNOTATE_DIMENSION_PANEL.gallery, DIM_STYLE_GALLERY);
  assert.equal(galleryMenuId('dimension'), 'dimension:gallery');
  for (const key of [
    DIM_STYLE_GALLERY.labelKey,
    DIM_STYLE_GALLERY.hintKey,
    'ribbon.current_dim_style.current',
    'ribbon.current_dim_style.list',
  ]) {
    assert.equal(typeof zh[key], 'string', `zh-CN ${key}`);
    assert.equal(typeof en[key], 'string', `en ${key}`);
    assert.ok(zh[key].trim() && en[key].trim(), key);
  }
  assert.ok(en['ribbon.current_dim_style.current'].includes('{style}'));
  assert.ok(zh['ribbon.current_dim_style.current'].includes('{style}'));
  // The gallery is a panel control, not a command item: the eleven creation
  // buttons keep their exact slots and order, and the two editing heads close
  // the panel (they are the same caret lists the contextual Dimension tab
  // offers).
  assert.deepEqual(ANNOTATE_DIMENSION_PANEL.items.map(item => item.id), [
    'DIMLINEAR', 'DIMALIGNED', 'DIMRADIUS', 'DIMDIAMETER', 'DIMCENTER', 'DIMANGULAR',
    'DIMORDINATE', 'DIMBASELINE', 'DIMCONTINUE', 'DIMROTATED', 'DIMSPACE',
    'DIMEDIT', 'DIMTEDIT',
  ]);
  assert.equal(ANNOTATE_DIMENSION_PANEL.items.some(item => 'gallery' in item), false);
  // The two editing heads are real selectors with the host option lists as
  // their caret rows: `DIMEDIT`/`DIMTEDIT` are admitted on a dimension
  // selection and the selection gate owns their enablement elsewhere.
  for (const [id, command, variants] of [
    ['DIMEDIT', 'DIMEDIT', DIMEDIT_OPTION_ITEMS],
    ['DIMTEDIT', 'DIMTEDIT', DIMTEDIT_OPTION_ITEMS],
  ]) {
    const item = ANNOTATE_DIMENSION_PANEL.items.find(candidate => candidate.id === id);
    assert.ok(item, `the panel keeps the ${id} entry`);
    assert.equal(item.command, command);
    assert.equal(item.action, undefined, `${id} is a router command`);
    assert.deepEqual(item.variants, variants);
    for (const row of item.variants) {
      // No caret row is a bare label: it either dispatches or states why not.
      assert.equal(typeof row.command === 'string' || typeof row.pendingKey === 'string', true, row.id);
    }
  }
  const carriers = RIBBON_TABS.flatMap(tab => tab.panels).filter(panel => panel.gallery?.kind === 'dimStyle');
  assert.deepEqual(carriers.map(panel => panel.id), ['dimension']);
});

test('the gallery projection reads dimStyle/dimStyles and renders nothing without data', () => {
  assert.equal(dimStyleGalleryView(null), null);
  assert.equal(dimStyleGalleryView(undefined), null);
  assert.equal(dimStyleGalleryView({ ...loaded, loading: true, dimStyle: 'Standard', dimStyles: [row('Standard', true)] }), null);
  assert.equal(dimStyleGalleryView({ loading: false, dimStyle: 'Standard', dimStyles: [row('Standard', true)] }), null, 'no document');
  assert.equal(dimStyleGalleryView({ ...loaded, documentLabel: null, dimStyle: 'Standard', dimStyles: [row('Standard', true)] }), null);
  assert.equal(dimStyleGalleryView({ ...loaded, dimStyle: 'Standard', dimStyles: [] }), null, 'empty dimStyles');
  assert.equal(dimStyleGalleryView({ ...loaded }), null, 'older host omits both fields');
  assert.equal(dimStyleGalleryView({ ...loaded, dimStyles: [row('Standard')] }), null, 'no current name and no flagged row');

  const view = dimStyleGalleryView({
    ...loaded,
    dimStyle: 'Detail',
    dimStyles: [row('Standard', false), row('Detail', true), row('My "bad"')],
  });
  assert.ok(view);
  assert.equal(view.current, 'Detail');
  assert.deepEqual(view.rows.map(entry => [entry.name, entry.current, entry.selectable]), [
    ['Standard', false, true],
    ['Detail', true, true],
    ['My "bad"', false, false],
  ]);
  // The host's current flag wins when only the list was reported.
  const flagged = dimStyleGalleryView({ ...loaded, dimStyles: [row('Standard'), row('Detail', true)] });
  assert.equal(flagged.current, 'Detail');
  // When only dimStyle is reported, the matching row is marked current.
  const named = dimStyleGalleryView({ ...loaded, dimStyle: 'Detail', dimStyles: [row('Standard'), row('Detail')] });
  assert.deepEqual(named.rows.map(entry => entry.current), [false, true]);

  // The exact safe line comes from the existing DIMSTYLE builder, and an
  // unspellable name is refused (never re-quoted).
  assert.equal(dimStyleSetCommand('Detail'), 'DIMSTYLE SET Detail');
  assert.equal(dimStyleSetCommand('My "bad"'), null);
  assert.equal(dimStyleSetCommand('a\nb'), null);
});

test('the component dispatches DIMSTYLE SET through the shell funnel and never mirrors locally', async () => {
  const component = await readModule('components/RibbonDimStyle.tsx');
  const ribbon = await readModule('components/Ribbon.tsx');
  assert.ok(ribbon.includes("import { RibbonDimStyle } from './RibbonDimStyle.tsx'"));
  assert.ok(ribbon.includes("panel.gallery?.kind === 'dimStyle'"));
  assert.ok(ribbon.includes('<RibbonDimStyle'));
  assert.ok(ribbon.includes("closest?.('.ribbon-dstyle')"), 'clicks on the trigger stay in the ribbon menu state');
  assert.ok(ribbon.includes("closest?.('.ribbon-gallery__menu')"), 'clicks inside the portalled menu stay open');
  assert.ok(component.includes('dimStyleGalleryView(shell.status)'));
  assert.ok(component.includes('if (view === null) return null;'), 'no document/stored styles draws no fake control');
  assert.ok(component.includes('dimStyleSetCommand(row.name)'));
  assert.ok(component.includes('void shell.submitCommand(command)'));
  assert.ok(component.includes('if (!row.current)'), 'selecting the current row never re-sends a write');
  assert.equal(component.includes('invoke('), false, 'writes go through the shell command funnel');
  assert.equal(/selectedStyle|localCurrent|optimistic/.test(component), false, 'no optimistic local selection mirror');
  // Accessibility and popover mechanics mirror the other gallery controls.
  assert.ok(component.includes('aria-haspopup="menu"'));
  assert.ok(component.includes('aria-expanded={open}'));
  assert.ok(component.includes("t('ribbon.current_dim_style.current', { style: view.current })"));
  assert.ok(component.includes("t('ribbon.current_dim_style.list')"));
  assert.ok(component.includes('role="menu"'));
  assert.ok(component.includes('role="menuitemradio"'));
  assert.ok(component.includes('aria-checked={row.current}'));
  assert.ok(component.includes('[data-dim-style-current="true"]'));
  assert.ok(component.includes('createPortal'));
  assert.ok(component.includes('className="ribbon-gallery__menu ribbon-dstyle__menu"'));
  for (const key of ['ArrowDown', 'ArrowUp', 'Home', 'End', 'Escape']) {
    assert.ok(component.includes(`'${key}'`), key);
  }
});

test('the Dimension Style field fits the fixed ribbon band and has no hardcoded copy', async () => {
  const css = await readCss();
  const trigger = css.match(/\.ribbon-dstyle__trigger\s*\{([^}]*)\}/);
  assert.ok(trigger, 'expected the dimension style trigger rule');
  assert.match(trigger[1], /height:\s*26px/);
  assert.match(trigger[1], /background:\s*var\(--field\)/);
  const wrap = css.match(/\.ribbon-dstyle\s*\{([^}]*)\}/);
  assert.ok(wrap);
  assert.match(wrap[1], /flex:\s*none/);
  for (const file of ['components/RibbonDimStyle.tsx', 'ribbon/gallery.ts', 'ribbon/panel-items.ts']) {
    const source = await readModule(file);
    assert.equal(/[\u3400-\u9fff\uf900-\ufaff]/.test(source), false, `${file} must not hardcode CJK`);
  }
});
