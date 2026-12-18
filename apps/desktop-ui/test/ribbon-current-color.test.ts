// Home > Properties current-colour combo: descriptor, real host/status wiring
// and no fabricated value without a document.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readCss, readModule } from './helpers.ts';
import { CURRENT_COLOR_GALLERY } from '../src/ribbon/gallery.ts';
import { HOME_PROPERTIES_PANEL } from '../src/ribbon/panel-items.ts';

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');

test('the current-colour gallery descriptor sits on the Home Properties panel', () => {
  assert.equal(CURRENT_COLOR_GALLERY.kind, 'currentColor');
  assert.equal(HOME_PROPERTIES_PANEL.gallery, CURRENT_COLOR_GALLERY);
  for (const key of [CURRENT_COLOR_GALLERY.labelKey, CURRENT_COLOR_GALLERY.hintKey]) {
    assert.equal(typeof zh[key], 'string', `zh-CN ${key}`);
    assert.equal(typeof en[key], 'string', `en ${key}`);
    assert.ok(zh[key].trim() && en[key].trim(), key);
  }
  // The panel's real command items stay intact.
  assert.ok(HOME_PROPERTIES_PANEL.items.some(item => item.id === 'PROPERTIES'));
  assert.equal(HOME_PROPERTIES_PANEL.items.some(item => 'gallery' in item), false);
});

test('the combo writes the real COLOR command and renders nothing without host status', async () => {
  const component = await readModule('components/RibbonCurrentColor.tsx');
  const ribbon = await readModule('components/Ribbon.tsx');
  assert.ok(ribbon.includes("panel.gallery?.kind === 'currentColor' ? <RibbonCurrentColor /> : null"));
  assert.ok(component.includes('shell.status?.currentProperties'));
  assert.ok(component.includes('if (aci === null) return null;'), 'no document/old host draws no fake value');
  assert.ok(component.includes('currentColorCommand(picked)'));
  assert.ok(component.includes("void shell.submitCommand(command)"));
  assert.ok(component.includes('<ColorChooser'));
  assert.ok(component.includes("symbols={['ByLayer', 'ByBlock']}"));
  assert.ok(component.includes('createPortal'));
  assert.ok(component.includes('ribbon-props__select'));
  assert.ok(component.includes('currentLinetypeCommand(event.target.value)'));
  assert.ok(component.includes('currentLineweightCommand(event.target.value)'));
  assert.ok(component.includes("t('ribbon.current_linetype.hint')"));
  assert.ok(component.includes("t('ribbon.current_lineweight.hint')"));
  assert.equal(component.includes('custom='), false, 'no free-form entry the COLOR grammar would refuse');
  assert.equal(component.includes('invoke('), false, 'writes go through the shell command funnel');
  const css = await readCss();
  assert.ok(css.includes('.ribbon-color__trigger'));
  assert.ok(css.includes('.ribbon-props__select'));
  assert.ok(css.includes('width: 132px; height: 20px;'));
});
