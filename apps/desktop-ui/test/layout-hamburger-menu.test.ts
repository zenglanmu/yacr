// AutoCAD 2024 layout tab strip hamburger menu contract: the pure menu model
// (official order, real vs pending, real layout list), the LayoutTabs wiring
// and the bilingual catalog entries.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readCss, readModule } from './helpers.ts';
import {
  LAYOUT_MENU_IDS,
  layoutHamburgerMenu,
  layoutPublishPreselection,
} from '../src/layout/layout-menu.ts';

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');

function tab(overrides = {}) {
  return {
    id: 1, name: 'Layout1', supported: true, active: false, viewportCount: 1,
    reasonCode: null, command: 'SPACE #1', ...overrides,
  };
}

function flat(menu) {
  return menu.sections.flatMap(section => section.items);
}

test('the hamburger menu keeps the official 2024 order with real and pending entries', () => {
  const model = tab({ id: null, name: null, active: true, command: null, viewportCount: null });
  const layout1 = tab({ id: 1, name: 'Layout1', active: false, command: 'SPACE #1' });
  const layout2 = tab({ id: 2, name: 'Layout2', active: false, command: 'SPACE #2' });
  const menu = layoutHamburgerMenu([model, layout1, layout2], true);
  const items = flat(menu);
  assert.deepEqual(items.map(item => item.id), [
    LAYOUT_MENU_IDS.create,
    LAYOUT_MENU_IDS.fromTemplate,
    LAYOUT_MENU_IDS.pageSetupManager,
    LAYOUT_MENU_IDS.selectAllLayouts,
    LAYOUT_MENU_IDS.publishSelected,
    LAYOUT_MENU_IDS.dockAboveStatusBar,
    LAYOUT_MENU_IDS.dockInlineStatusBar,
    'layout.switch.model', 'layout.switch.1', 'layout.switch.2',
  ]);
  assert.deepEqual(menu.sections.map(section => section.id), [
    'layout.hamburger.create', 'layout.hamburger.manage', 'layout.hamburger.dock', 'layout.switch',
  ]);
  const byId = id => items.find(item => item.id === id);

  assert.equal(byId(LAYOUT_MENU_IDS.create).key, 'layout.menu.new_layout');
  assert.equal(byId(LAYOUT_MENU_IDS.create).enabled, true, 'New Layout reuses the inline new-layout form');
  assert.equal(byId(LAYOUT_MENU_IDS.pageSetupManager).key, 'layout.menu.page_setup_manager');
  assert.equal(byId(LAYOUT_MENU_IDS.pageSetupManager).enabled, true, 'Page Setup Manager is real');

  for (const [id, key, pendingKey] of [
    [LAYOUT_MENU_IDS.fromTemplate, 'layout.menu.from_template', 'layout.menu.pending.from_template'],
    [LAYOUT_MENU_IDS.selectAllLayouts, 'layout.menu.select_all_layouts', 'layout.menu.pending.select_all_layouts'],
    [LAYOUT_MENU_IDS.dockAboveStatusBar, 'layout.menu.dock_above_status_bar', 'layout.menu.pending.dock'],
    [LAYOUT_MENU_IDS.dockInlineStatusBar, 'layout.menu.dock_inline_status_bar', 'layout.menu.pending.dock'],
  ]) {
    const pending = byId(id);
    assert.equal(pending.key, key);
    assert.equal(pending.enabled, false, `${id} is disabled`);
    assert.equal(pending.command, null, `${id} has no fake action`);
    assert.equal(pending.pendingKey, pendingKey);
    assert.ok(zh[key]?.trim() && en[key]?.trim(), `${key} is translated in both catalogs`);
    assert.ok(zh[pendingKey]?.trim() && en[pendingKey]?.trim(), `${pendingKey} is translated in both catalogs`);
  }
  // Publish Selected Layouts... is real now: it opens the Publish Sheets
  // dialog with the active paper layout preselected (the dialog owns submit).
  const publish = byId(LAYOUT_MENU_IDS.publishSelected);
  assert.equal(publish.key, 'layout.menu.publish_selected');
  assert.equal(publish.enabled, true);
  assert.equal(publish.command, null, 'opens the dialog; no direct dispatch string');
  assert.equal(publish.pendingKey, undefined);
  assert.deepEqual(layoutPublishPreselection(layout1), [1]);
  assert.equal(layoutPublishPreselection(model), null, 'the model tab is not a sheet');

  const modelRow = byId('layout.switch.model');
  assert.deepEqual([modelRow.key, modelRow.enabled, modelRow.command, modelRow.checked], [
    'layout.tab.model', true, null, true,
  ]);
  const layout1Row = byId('layout.switch.1');
  assert.deepEqual([layout1Row.key, layout1Row.enabled, layout1Row.command, layout1Row.checked], [
    'Layout1', true, 'SPACE #1', false,
  ]);
  const layout2Row = byId('layout.switch.2');
  assert.equal(layout2Row.command, 'SPACE #2', 'a layout row dispatches the same SPACE line as its tab');

  // Without LAYOUT admission, New Layout disables while the rest of the menu
  // stays visible; with no tabs there is no invented layout list.
  const noCreate = layoutHamburgerMenu([], false);
  assert.equal(noCreate.sections.length, 3, 'empty tabs => no layout list section');
  const createItem = flat(noCreate).find(item => item.id === LAYOUT_MENU_IDS.create);
  assert.equal(createItem.enabled, false);
  assert.equal(flat(noCreate).some(item => item.id.startsWith('layout.switch.')), false);
});

test('the hamburger button and menu are wired in LayoutTabs through the shared ContextMenu', async () => {
  const component = await readModule('components/LayoutTabs.tsx');
  // Button is left of the tablist, official hamburger icon, menu popup
  // semantics and expanded state driven by the open menu's kind.
  assert.ok(component.includes('className="layouttabs__menu"'));
  assert.ok(component.includes('icon="menu"'));
  assert.ok(component.includes("label={t('layout.menu.label')}"));
  assert.ok(component.includes('aria-haspopup="menu"'));
  assert.ok(component.includes("aria-expanded={menu?.kind === 'hamburger'}"));
  assert.ok(component.includes('onClick={openHamburger}'));
  assert.ok(component.indexOf('<IconButton') < component.indexOf('className="layouttabs__list"'));
  assert.ok(component.includes("setMenu({ kind: 'hamburger', x: rect.left, y: rect.top })"));
  assert.ok(component.includes('layoutHamburgerMenu(tabs, canCreate)'));
  assert.ok(component.includes('kind: \'tab\''));
  assert.ok(component.includes('onRun={runMenu}'));
  assert.ok(component.includes('<ContextMenu'));

  // Real entries reach the existing paths: New Layout opens the inline form,
  // Page Setup Manager opens the shared surface, layout rows dispatch the
  // tab's own switch command.
  assert.ok(component.includes('case LAYOUT_MENU_IDS.create:'));
  assert.ok(component.includes('setCreating(true)'));
  assert.ok(component.includes('case LAYOUT_MENU_IDS.pageSetupManager:'));
  assert.ok(component.includes('openPageSetup();'));
  assert.ok(component.includes('item.id.startsWith(LAYOUT_SWITCH_PREFIX)'));
  assert.ok(component.includes('previous: previousTab'));

  // Pending entries never reach an action switch in the component.
  for (const id of [
    'fromTemplate', 'selectAllLayouts',
    'dockAboveStatusBar', 'dockInlineStatusBar',
  ]) {
    assert.equal(component.includes(`LAYOUT_MENU_IDS.${id}`), false, `${id} stays a disabled menu row`);
  }
  // Publish Selected Layouts... reaches the same openPublish surface as the
  // layout right-click menu, with the active tab preselected.
  assert.ok(component.includes('case LAYOUT_MENU_IDS.publishSelected:'));
  assert.ok(component.includes("openPublish(layoutPublishPreselection(current.kind === 'tab' ? current.tab : activeTab));"));
  assert.equal(/[\u3400-\u9fff\uf900-\ufaff]/.test(component), false, 'no hardcoded CJK');
  const model = await readModule('layout/layout-menu.ts');
  assert.equal(/[\u3400-\u9fff\uf900-\ufaff]/.test(model), false, 'no hardcoded CJK in the menu model');
});

test('the hamburger button styling keeps the 26px strip and has a real expanded state', async () => {
  const css = await readCss();
  const button = css.match(/\.layouttabs__menu\s*\{[^}]*\}/);
  assert.ok(button, 'the layout tab menu button has its own rule');
  assert.match(button[0], /width:\s*22px/);
  assert.match(button[0], /height:\s*22px/);
  assert.match(css, /\.layouttabs__menu\[aria-expanded="true"\]\s*\{[^}]*var\(--accent\)/);
  const strip = css.match(/\.layouttabs\s*\{[^}]*\}/);
  assert.match(strip[0], /height:\s*26px/);
});

test('every hamburger and right-click menu label has a bilingual catalog entry', () => {
  const keys = [
    'layout.menu.label',
    'layout.menu.new_layout', 'layout.menu.from_template', 'layout.menu.pending.from_template',
    'layout.menu.page_setup_manager',
    'layout.menu.select_all_layouts', 'layout.menu.pending.select_all_layouts',
    'layout.menu.publish_selected', 'layout.menu.pending.publish_selected',
    'layout.menu.dock_above_status_bar', 'layout.menu.dock_inline_status_bar', 'layout.menu.pending.dock',
    'layout.menu.activate_model_tab', 'layout.menu.activate_previous',
    'layout.menu.move_or_copy', 'layout.menu.pending.move_or_copy',
    'layout.menu.drafting_standard_setup', 'layout.menu.pending.drafting_standard_setup',
    'layout.menu.import_as_sheet', 'layout.menu.pending.import_as_sheet',
    'layout.menu.export_to_model', 'layout.menu.pending.export_to_model',
  ];
  for (const key of keys) {
    assert.equal(typeof zh[key], 'string', `zh-CN ${key}`);
    assert.equal(typeof en[key], 'string', `en ${key}`);
    assert.ok(zh[key].trim() && en[key].trim(), `${key} is non-empty in both catalogs`);
  }
  // The English labels carry the official 2024 wording (with the trailing ...
  // wherever the official menu has one).
  assert.equal(en['layout.menu.new_layout'], 'New Layout');
  assert.equal(en['layout.menu.from_template'], 'From Template...');
  assert.equal(en['layout.menu.page_setup_manager'], 'Page Setup Manager...');
  assert.equal(en['layout.menu.select_all_layouts'], 'Select All Layouts');
  assert.equal(en['layout.menu.publish_selected'], 'Publish Selected Layouts...');
  assert.equal(en['layout.menu.dock_above_status_bar'], 'Dock above Status Bar');
  assert.equal(en['layout.menu.dock_inline_status_bar'], 'Dock Inline with Status Bar');
  assert.equal(en['layout.menu.activate_model_tab'], 'Activate Model Tab');
  assert.equal(en['layout.menu.activate_previous'], 'Activate Previous Layout');
  assert.equal(en['layout.menu.move_or_copy'], 'Move or Copy...');
  assert.equal(en['layout.menu.drafting_standard_setup'], 'Drafting Standard Setup...');
  assert.equal(en['layout.menu.import_as_sheet'], 'Import Layout as Sheet...');
  assert.equal(en['layout.menu.export_to_model'], 'Export Layout to Model...');
});
