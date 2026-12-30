// Drawing-tab context menu contract.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';
import { DOC_TAB_MENU_IDS, docTabMenu } from '../src/cad/doc-tab-menu.ts';

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');

test('the drawing-tab menu lists real New/Open/Save/Close commands in one fixed order', () => {
  const all = docTabMenu(() => true);
  assert.deepEqual(all.sections.map(section => section.id), ['doc.file', 'doc.output', 'doc.close']);
  const items = all.sections.flatMap(section => section.items);
  assert.deepEqual(items.map(item => [item.id, item.key, item.command, item.enabled]), [
    [DOC_TAB_MENU_IDS.new, 'qat.new', 'NEW', true],
    [DOC_TAB_MENU_IDS.open, 'file.open', 'OPEN', true],
    [DOC_TAB_MENU_IDS.save, 'qat.save', 'SAVE', true],
    [DOC_TAB_MENU_IDS.plot, 'file.plot', 'PLOT', true],
    [DOC_TAB_MENU_IDS.export, 'file.export', 'EXPORT', true],
    [DOC_TAB_MENU_IDS.close, 'doctabs.close', 'CLOSE', true],
  ]);
  const denied = docTabMenu(command => command !== 'SAVE' && command !== 'CLOSE');
  const byId = id => denied.sections.flatMap(section => section.items).find(item => item.id === id);
  assert.equal(byId(DOC_TAB_MENU_IDS.new).enabled, true);
  assert.equal(byId(DOC_TAB_MENU_IDS.open).enabled, true);
  assert.equal(byId(DOC_TAB_MENU_IDS.save).enabled, false, 'no SAVE admission => disabled');
  assert.equal(byId(DOC_TAB_MENU_IDS.close).enabled, false, 'no CLOSE admission => disabled');
});

test('DocTabs wires right-click through the shared menu and command funnel', async () => {
  const component = await readModule('components/DocTabs.tsx');
  assert.ok(component.includes("import { ContextMenu } from './ContextMenu.tsx'"));
  assert.ok(component.includes("import { docTabMenu } from '../cad/doc-tab-menu.ts'"));
  assert.ok(component.includes('onContextMenu={event => {'));
  assert.ok(component.includes('event.preventDefault();'));
  assert.ok(component.includes('setMenu({ x: event.clientX, y: event.clientY });'));
  assert.ok(component.includes('menu={docTabMenu(command => shell.canCommand(command))}'));
  assert.ok(component.includes('if (item.command !== null) shell.runCommand(item.command);'));
  assert.ok(component.includes('onDismiss={({ restoreFocus }) => {'));
  assert.ok(component.includes('setMenu(null);'));
  assert.ok(component.includes('if (restoreFocus) tabRef.current?.focus?.({ preventScroll: true });'));
  assert.equal(/[\u3400-\u9fff\uf900-\ufaff]/.test(component), false, 'no hardcoded CJK');
  for (const key of ['qat.new', 'file.open', 'qat.save', 'file.plot', 'file.export', 'doctabs.close']) {
    assert.equal(typeof zh[key], 'string', `zh-CN ${key}`);
    assert.equal(typeof en[key], 'string', `en ${key}`);
    assert.ok(zh[key].trim() && en[key].trim(), key);
  }
});
