// Layout tab context menu contract: rename/delete command builders, the pure
// menu model and the LayoutTabs wiring.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readCss, readModule } from './helpers.ts';
import { layoutCopyCommand, layoutDeleteCommand, layoutRenameCommand } from '../src/layout/layout-tabs.ts';
import {
  LAYOUT_MENU_IDS,
  layoutDeleteConfirmMenu,
  layoutTabMenu,
} from '../src/layout/layout-menu.ts';
import { ARGUMENT_COMMANDS } from '../src/commands/argument-commands.ts';

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');

function tab(overrides = {}) {
  return {
    id: 1, name: 'Layout1', supported: true, active: false, viewportCount: 1,
    reasonCode: null, command: 'SPACE #1', ...overrides,
  };
}

test('layout rename/delete builders follow the host LAYOUT grammar', () => {
  assert.equal(layoutRenameCommand('Layout1', 'QA Sheet'), 'LAYOUT RENAME Layout1 QA Sheet');
  assert.equal(layoutRenameCommand(' Layout1 ', ' Layout2 '), 'LAYOUT RENAME Layout1 Layout2');
  assert.equal(layoutRenameCommand('Layout1', 'layout1'), null, 'unchanged name is a no-op');
  assert.equal(layoutRenameCommand('', 'X'), null);
  assert.equal(layoutRenameCommand('Layout1', '   '), null);
  assert.equal(layoutRenameCommand('Layout1', 'A\nB'), null);
  assert.equal(layoutCopyCommand('Layout1', 'Layout Copy'), 'LAYOUT COPY Layout1 Layout Copy');
  assert.equal(layoutCopyCommand(' Layout1 ', ' Layout2 '), 'LAYOUT COPY Layout1 Layout2');
  assert.equal(layoutCopyCommand('Layout1', 'layout1'), null, 'same name is a no-op');
  assert.equal(layoutCopyCommand('', 'X'), null);
  assert.equal(layoutCopyCommand('Layout1', '   '), null);
  assert.equal(layoutCopyCommand('Layout1', 'A\nB'), null);
  assert.equal(layoutDeleteCommand('Layout1'), 'LAYOUT DELETE Layout1');
  assert.equal(layoutDeleteCommand('  QA Sheet  '), 'LAYOUT DELETE QA Sheet');
  assert.equal(layoutDeleteCommand(''), null);
  assert.equal(layoutDeleteCommand('A\tB'), null);
  assert.equal(ARGUMENT_COMMANDS.LAYOUT.parse('RENAME Layout1 QA Sheet'), true);
  assert.equal(ARGUMENT_COMMANDS.LAYOUT.parse('DELETE Layout1'), true);
});

test('the tab menu enables only real actions and delete asks once', () => {
  const paper = layoutTabMenu(tab(), true);
  assert.deepEqual(paper.sections.flatMap(section => section.items.map(item => item.id)), [
    LAYOUT_MENU_IDS.activate, LAYOUT_MENU_IDS.rename, LAYOUT_MENU_IDS.copy, LAYOUT_MENU_IDS.delete,
    LAYOUT_MENU_IDS.pageSetupManager,
    LAYOUT_MENU_IDS.plot, LAYOUT_MENU_IDS.export, LAYOUT_MENU_IDS.create,
  ]);
  assert.ok(paper.sections[0].items.every(item => item.enabled));
  const pageSetup = paper.sections[0].items.find(item => item.id === LAYOUT_MENU_IDS.pageSetupManager);
  assert.equal(pageSetup?.key, 'layout.menu.page_setup_manager');
  assert.equal(pageSetup?.enabled, true, 'Page Setup Manager is a real entry in every tab state');
  assert.equal(paper.sections[2].items[0].key, 'layout.menu.new');
  const output = layoutTabMenu(tab(), true, { plot: false, export: true });
  const outputById = id => output.sections.flatMap(section => section.items).find(item => item.id === id);
  assert.equal(outputById(LAYOUT_MENU_IDS.plot).enabled, false);
  assert.equal(outputById(LAYOUT_MENU_IDS.plot).command, 'PLOT');
  assert.equal(outputById(LAYOUT_MENU_IDS.export).enabled, true);
  assert.equal(outputById(LAYOUT_MENU_IDS.export).command, 'EXPORT');

  const active = layoutTabMenu(tab({ active: true, command: null }), false);
  const byId = id => active.sections.flatMap(section => section.items).find(item => item.id === id);
  assert.equal(byId(LAYOUT_MENU_IDS.activate).enabled, false, 'active tab cannot re-activate');
  assert.equal(byId(LAYOUT_MENU_IDS.create).enabled, false, 'no LAYOUT command => no create');

  const model = layoutTabMenu(tab({ id: null, name: null, command: 'MODEL' }), true);
  const modelItems = model.sections.flatMap(section => section.items);
  assert.equal(modelItems.find(item => item.id === LAYOUT_MENU_IDS.activate).enabled, true);
  assert.equal(modelItems.find(item => item.id === LAYOUT_MENU_IDS.rename).enabled, false);
  assert.equal(modelItems.find(item => item.id === LAYOUT_MENU_IDS.delete).enabled, false);
  assert.equal(modelItems.find(item => item.id === LAYOUT_MENU_IDS.pageSetupManager).enabled, true);

  const unsupported = layoutTabMenu(tab({ supported: false, command: null }), true);
  const unsupportedItems = unsupported.sections.flatMap(section => section.items);
  assert.equal(unsupportedItems.find(item => item.id === LAYOUT_MENU_IDS.activate).enabled, false);
  assert.equal(unsupportedItems.find(item => item.id === LAYOUT_MENU_IDS.delete).enabled, false);
  assert.equal(unsupportedItems.find(item => item.id === LAYOUT_MENU_IDS.pageSetupManager).enabled, true);

  const confirm = layoutDeleteConfirmMenu();
  assert.deepEqual(confirm.sections[0].items.map(item => [item.id, item.key]), [
    [LAYOUT_MENU_IDS.deleteYes, 'layout.delete_yes'],
    [LAYOUT_MENU_IDS.deleteNo, 'dialog.options.cancel'],
  ]);
});

test('LayoutTabs wires right-click rename/delete/activate through the shared menu', async () => {
  const component = await readModule('components/LayoutTabs.tsx');
  assert.ok(component.includes("import { ContextMenu } from './ContextMenu.tsx'"));
  assert.ok(component.includes("import { LAYOUT_MENU_IDS, layoutDeleteConfirmMenu, layoutTabMenu } from '../layout/layout-menu.ts'"));
  assert.ok(component.includes("import { openPageSetup } from '../chrome/surfaces.ts'"));
  assert.ok(component.includes('onContextMenu={event => {'));
  assert.ok(component.includes("phase: 'main'"));
  assert.ok(component.includes('layoutRenameCommand(tab.name ?? \'\', renaming.draft)'));
  assert.ok(component.includes('layoutCopyCommand(tab.name ?? \'\', copying.draft)'));
  assert.ok(component.includes("t('layout.copy_name')"));
  assert.ok(component.includes('layoutDeleteCommand(current.tab.name ?? \'\')'));
  assert.ok(component.includes('layoutDeleteConfirmMenu()'));
  assert.ok(component.includes('layoutTabMenu(menu.tab, canCreate, {'));
  assert.ok(component.includes("plot: shell.canCommand('PLOT')"));
  assert.ok(component.includes("export: shell.canCommand('EXPORT')"));
  assert.ok(component.includes("shell.runCommand('PLOT')"));
  assert.ok(component.includes("shell.runCommand('EXPORT')"));
  assert.ok(component.includes('case LAYOUT_MENU_IDS.pageSetupManager:'));
  assert.ok(component.includes('openPageSetup();'));
  assert.ok(component.includes('shell.runCommand(current.tab.command)'));
  assert.ok(component.includes('className="layout-tab is-editing"'));
  assert.ok(component.includes("t('layout.rename')"));
  assert.equal(/[\u3400-\u9fff\uf900-\ufaff]/.test(component), false, 'no hardcoded CJK');
  for (const key of ['layout.menu.activate', 'layout.menu.rename', 'layout.menu.delete',
    'layout.menu.new', 'layout.menu.copy', 'layout.menu.page_setup_manager',
    'layout.rename', 'layout.copy_name', 'layout.delete_yes', 'dialog.options.cancel']) {
    assert.equal(typeof zh[key], 'string', `zh-CN ${key}`);
    assert.equal(typeof en[key], 'string', `en ${key}`);
  }
  const css = await readCss();
  const menuRule = css.match(/\.context-menu\s*\{[^}]*\}/);
  assert.ok(menuRule, 'the shared context menu rule exists');
  assert.equal(/animation\s*:/.test(menuRule[0]), false, 'no entrance animation: deterministic in an unfocused WebView');
});
