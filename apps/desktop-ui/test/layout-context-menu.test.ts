// Layout tab context menu contract: rename/delete command builders, the pure
// menu model and the LayoutTabs wiring.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readCss, readModule } from './helpers.ts';
import { layoutCopyCommand, layoutDeleteCommand, layoutRenameCommand } from '../src/layout/layout-tabs.ts';
import {
  LAYOUT_MENU_IDS,
  LAYOUT_SWITCH_PREFIX,
  layoutDeleteConfirmMenu,
  layoutPublishPreselection,
  layoutSwitchItemId,
  layoutSwitchLabelKey,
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

test('the tab menu keeps the official 2024 order, enables only real actions and asks once for delete', () => {
  const paper = layoutTabMenu(tab(), true);
  assert.deepEqual(paper.sections.flatMap(section => section.items.map(item => item.id)), [
    LAYOUT_MENU_IDS.activate, LAYOUT_MENU_IDS.rename, LAYOUT_MENU_IDS.copy, LAYOUT_MENU_IDS.delete,
    LAYOUT_MENU_IDS.moveOrCopy, LAYOUT_MENU_IDS.selectAllLayouts,
    LAYOUT_MENU_IDS.activatePrevious, LAYOUT_MENU_IDS.activateModelTab,
    LAYOUT_MENU_IDS.pageSetupManager,
    LAYOUT_MENU_IDS.plot, LAYOUT_MENU_IDS.publishSelected, LAYOUT_MENU_IDS.draftingStandardSetup,
    LAYOUT_MENU_IDS.importAsSheet, LAYOUT_MENU_IDS.exportToModel,
    LAYOUT_MENU_IDS.export, LAYOUT_MENU_IDS.create,
  ]);
  const paperItems = paper.sections.flatMap(section => section.items);
  const itemById = id => paperItems.find(item => item.id === id);
  for (const id of [
    LAYOUT_MENU_IDS.activate, LAYOUT_MENU_IDS.rename, LAYOUT_MENU_IDS.copy, LAYOUT_MENU_IDS.delete,
    LAYOUT_MENU_IDS.pageSetupManager, LAYOUT_MENU_IDS.plot, LAYOUT_MENU_IDS.export, LAYOUT_MENU_IDS.create,
    LAYOUT_MENU_IDS.publishSelected,
  ]) {
    assert.equal(itemById(id).enabled, true, `${id} is real`);
  }
  // Publish Selected Layouts... is now a real row: it opens the Publish Sheets
  // dialog (which owns the submit), carries no dispatch string and no pending
  // refusal sentence.
  assert.equal(itemById(LAYOUT_MENU_IDS.publishSelected).command, null);
  assert.equal(itemById(LAYOUT_MENU_IDS.publishSelected).pendingKey, undefined);
  for (const id of [
    LAYOUT_MENU_IDS.moveOrCopy, LAYOUT_MENU_IDS.selectAllLayouts,
    LAYOUT_MENU_IDS.draftingStandardSetup, LAYOUT_MENU_IDS.importAsSheet, LAYOUT_MENU_IDS.exportToModel,
  ]) {
    const pending = itemById(id);
    assert.equal(pending.enabled, false, `${id} is pending`);
    assert.equal(pending.command, null, `${id} has no fake action`);
    assert.equal(typeof zh[pending.key], 'string', `zh-CN ${pending.key}`);
    assert.equal(typeof en[pending.key], 'string', `en ${pending.key}`);
    assert.equal(typeof pending.pendingKey, 'string', `${id} explains why it cannot run`);
    assert.ok(zh[pending.pendingKey]?.trim(), `zh-CN ${pending.pendingKey}`);
    assert.ok(en[pending.pendingKey]?.trim(), `en ${pending.pendingKey}`);
  }
  assert.equal(itemById(LAYOUT_MENU_IDS.activateModelTab).enabled, true, 'paper tab can go to the model tab');
  assert.equal(itemById(LAYOUT_MENU_IDS.activateModelTab).command, 'MODEL', 'same MODEL selector as the Model tab');
  assert.equal(itemById(LAYOUT_MENU_IDS.activatePrevious).enabled, false, 'no previous tab is known yet');
  assert.equal(itemById(LAYOUT_MENU_IDS.activatePrevious).command, null);
  const pageSetup = paper.sections[0].items.find(item => item.id === LAYOUT_MENU_IDS.pageSetupManager);
  assert.equal(pageSetup?.key, 'layout.menu.page_setup_manager');
  assert.equal(pageSetup?.enabled, true, 'Page Setup Manager is a real entry in every tab state');
  assert.equal(paper.sections[2].items[0].key, 'layout.menu.new');
  assert.equal(paper.sections[0].items[4].id, LAYOUT_MENU_IDS.moveOrCopy, 'Move or Copy... follows Delete');
  assert.equal(paper.sections[1].items[0].id, LAYOUT_MENU_IDS.plot);
  assert.equal(paper.sections[1].items.at(-1).id, LAYOUT_MENU_IDS.export, 'real Export stays last in the output section');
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
  assert.equal(modelItems.find(item => item.id === LAYOUT_MENU_IDS.activateModelTab).enabled, false, 'model is already active');

  const unsupported = layoutTabMenu(tab({ supported: false, command: null }), true);
  const unsupportedItems = unsupported.sections.flatMap(section => section.items);
  assert.equal(unsupportedItems.find(item => item.id === LAYOUT_MENU_IDS.activate).enabled, false);
  assert.equal(unsupportedItems.find(item => item.id === LAYOUT_MENU_IDS.delete).enabled, false);
  assert.equal(unsupportedItems.find(item => item.id === LAYOUT_MENU_IDS.pageSetupManager).enabled, true);
  assert.equal(unsupportedItems.find(item => item.id === LAYOUT_MENU_IDS.activateModelTab).enabled, true);

  const confirm = layoutDeleteConfirmMenu();
  assert.deepEqual(confirm.sections[0].items.map(item => [item.id, item.key]), [
    [LAYOUT_MENU_IDS.deleteYes, 'layout.delete_yes'],
    [LAYOUT_MENU_IDS.deleteNo, 'dialog.options.cancel'],
  ]);
});

test('Publish Selected Layouts preselects the menu tab in the Publish Sheets dialog', () => {
  // A paper layout tab (the right-clicked one) is the preselected sheet.
  assert.deepEqual(layoutPublishPreselection(tab()), [1]);
  assert.deepEqual(layoutPublishPreselection(tab({ id: 7, name: 'QA Sheet' })), [7]);
  // The model tab is not a sheet: the dialog keeps its default all-layouts
  // selection instead of inventing a row.
  assert.equal(layoutPublishPreselection(tab({ id: null, name: null, command: 'MODEL' })), null);
  assert.equal(layoutPublishPreselection(null), null);
  assert.equal(layoutPublishPreselection(undefined), null);
});

test('Activate Previous, Activate Model Tab and the layout list use the real tab data', () => {
  const model = tab({ id: null, name: null, command: 'MODEL', active: false, viewportCount: null });
  const layout1 = tab({ id: 1, name: 'Layout1', active: true, command: null });
  const layout2 = tab({ id: 2, name: 'Layout2', active: false, command: 'SPACE #2' });
  const unnamed = tab({ id: 3, name: '', active: false, command: 'SPACE #3' });
  const broken = tab({ id: 4, name: 'Broken', supported: false, active: false, command: null });
  const tabs = [model, layout1, layout2, unnamed, broken];
  const menu = layoutTabMenu(layout1, true, { plot: true, export: true, tabs, previous: layout2 });
  const items = menu.sections.flatMap(section => section.items);
  const byId = id => items.find(item => item.id === id);

  assert.equal(byId(LAYOUT_MENU_IDS.activateModelTab).enabled, true);
  assert.equal(byId(LAYOUT_MENU_IDS.activateModelTab).command, 'MODEL');
  assert.equal(byId(LAYOUT_MENU_IDS.activatePrevious).enabled, true);
  assert.equal(byId(LAYOUT_MENU_IDS.activatePrevious).command, 'SPACE #2');

  const switchSection = menu.sections.find(section => section.id === 'layout.switch');
  assert.ok(switchSection, 'the official bottom layout list is present');
  assert.deepEqual(switchSection.items.map(item => item.id), [
    'layout.switch.model', 'layout.switch.1', 'layout.switch.2', 'layout.switch.3', 'layout.switch.4',
  ]);
  assert.deepEqual(switchSection.items.map(item => item.key), [
    'layout.tab.model', 'Layout1', 'Layout2', 'layout.tab.unnamed', 'Broken',
  ]);
  const [modelRow, activeRow, layout2Row, unnamedRow, brokenRow] = switchSection.items;
  assert.deepEqual([modelRow.enabled, modelRow.command, modelRow.checked], [true, 'MODEL', false]);
  assert.deepEqual([activeRow.enabled, activeRow.command, activeRow.checked], [true, null, true]);
  assert.deepEqual([layout2Row.enabled, layout2Row.command, layout2Row.checked], [true, 'SPACE #2', false]);
  assert.deepEqual([unnamedRow.enabled, unnamedRow.command], [true, 'SPACE #3']);
  assert.deepEqual([brokenRow.enabled, brokenRow.command], [false, null], 'unsupported rows stay disabled');

  // When model is active, Activate Model Tab is disabled; an inactive layout
  // tab is still a real switch target in the bottom list.
  const layout1Inactive = tab({ id: 1, name: 'Layout1', active: false, command: 'SPACE #1' });
  const onModel = [tab({ id: null, name: null, command: null, active: true, viewportCount: null }), layout1Inactive];
  const modelMenu = layoutTabMenu(layout1Inactive, true, { plot: true, export: true, tabs: onModel });
  const modelById = id => modelMenu.sections.flatMap(section => section.items).find(item => item.id === id);
  assert.equal(modelById(LAYOUT_MENU_IDS.activateModelTab).enabled, false, 'model is already active');
  assert.equal(modelById(LAYOUT_MENU_IDS.activateModelTab).command, null);
  assert.equal(modelById(LAYOUT_MENU_IDS.activate).enabled, true);

  // A previous tab that is itself active or has no command cannot be activated.
  const stale = layoutTabMenu(layout1, true, { plot: true, export: true, tabs, previous: layout1 });
  assert.equal(
    stale.sections.flatMap(section => section.items).find(item => item.id === LAYOUT_MENU_IDS.activatePrevious).enabled,
    false,
  );
  const noCommand = layoutTabMenu(layout1, true, { plot: true, export: true, tabs, previous: broken });
  assert.equal(
    noCommand.sections.flatMap(section => section.items).find(item => item.id === LAYOUT_MENU_IDS.activatePrevious).enabled,
    false,
  );

  assert.equal(layoutSwitchItemId(model), `${LAYOUT_SWITCH_PREFIX}model`);
  assert.equal(layoutSwitchItemId(layout2), `${LAYOUT_SWITCH_PREFIX}2`);
  assert.equal(layoutSwitchLabelKey(model), 'layout.tab.model');
  assert.equal(layoutSwitchLabelKey(unnamed), 'layout.tab.unnamed');
  assert.equal(layoutSwitchLabelKey(layout2), 'Layout2');
});

test('LayoutTabs wires right-click rename/delete/activate through the shared menu', async () => {
  const component = await readModule('components/LayoutTabs.tsx');
  assert.ok(component.includes("import { ContextMenu } from './ContextMenu.tsx'"));
  assert.ok(component.includes('LAYOUT_MENU_IDS,'));
  assert.ok(component.includes('LAYOUT_SWITCH_PREFIX,'));
  assert.ok(component.includes('layoutDeleteConfirmMenu,'));
  assert.ok(component.includes('layoutHamburgerMenu,'));
  assert.ok(component.includes('layoutSwitchItemId,'));
  assert.ok(component.includes('layoutTabMenu,'));
  assert.ok(component.includes("} from '../layout/layout-menu.ts';"));
  assert.ok(component.includes("import type { ContextMenuItem } from '../commands/context-menu.ts';"));
  assert.ok(component.includes("import { openPageSetup, openPublish } from '../chrome/surfaces.ts';"));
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
  assert.ok(component.includes('case LAYOUT_MENU_IDS.activateModelTab:'));
  assert.ok(component.includes('case LAYOUT_MENU_IDS.activatePrevious:'));
  assert.ok(component.includes('shell.runCommand(item.command)'));
  assert.ok(component.includes('item.id.startsWith(LAYOUT_SWITCH_PREFIX)'));
  assert.ok(component.includes('previous: previousTab'));
  assert.equal(component.includes('layout.menu.move_or_copy'), false, 'pending rows have no fake action');
  assert.equal(component.includes('layout.menu.publish_selected'), false, 'pending rows have no fake action');
  assert.ok(component.includes('layoutPublishPreselection,'));
  assert.ok(component.includes('case LAYOUT_MENU_IDS.publishSelected:'));
  assert.ok(component.includes("openPublish(layoutPublishPreselection(current.kind === 'tab' ? current.tab : activeTab));"));
  assert.ok(component.includes('case LAYOUT_MENU_IDS.pageSetupManager:'));
  assert.ok(component.includes('openPageSetup();'));
  assert.ok(component.includes('shell.runCommand(current.tab.command)'));
  assert.ok(component.includes('className="layout-tab is-editing"'));
  assert.ok(component.includes("t('layout.rename')"));
  assert.equal(/[\u3400-\u9fff\uf900-\ufaff]/.test(component), false, 'no hardcoded CJK');
  for (const key of ['layout.menu.activate', 'layout.menu.rename', 'layout.menu.delete',
    'layout.menu.new', 'layout.menu.copy', 'layout.menu.page_setup_manager',
    'layout.menu.move_or_copy', 'layout.menu.select_all_layouts', 'layout.menu.activate_previous',
    'layout.menu.activate_model_tab', 'layout.menu.publish_selected', 'layout.menu.drafting_standard_setup',
    'layout.menu.import_as_sheet', 'layout.menu.export_to_model',
    'layout.menu.pending.move_or_copy', 'layout.menu.pending.select_all_layouts',
    'layout.menu.pending.publish_selected', 'layout.menu.pending.drafting_standard_setup',
    'layout.menu.pending.import_as_sheet', 'layout.menu.pending.export_to_model',
    'layout.rename', 'layout.copy_name', 'layout.delete_yes', 'dialog.options.cancel']) {
    assert.equal(typeof zh[key], 'string', `zh-CN ${key}`);
    assert.equal(typeof en[key], 'string', `en ${key}`);
  }
  const css = await readCss();
  const menuRule = css.match(/\.context-menu\s*\{[^}]*\}/);
  assert.ok(menuRule, 'the shared context menu rule exists');
  assert.equal(/animation\s*:/.test(menuRule[0]), false, 'no entrance animation: deterministic in an unfocused WebView');
});
