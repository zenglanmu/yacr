// Status-bar right-click customization menu contract.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readCss, readModule } from './helpers.ts';
import {
  DEFAULT_STATUS_BAR_ITEMS,
  STATUS_BAR_ACTION_IDS,
  STATUS_BAR_ITEM_IDS,
  STATUS_BAR_ITEM_KEYS,
  STATUS_BAR_MENU_IDS,
  resetStatusBarItems,
  resetStatusBarItemsForTests,
  setStatusBarItemVisible,
  applyStatusBarItems,
  statusBarCustomizeMenu,
  statusBarItemFromMenuId,
  statusBarItemsSnapshot,
  subscribeStatusBarItems,
  toggleStatusBarItem,
} from '../src/chrome/statusbar-items.ts';

import {
  requestApplyWorkspace,
  resetWorkspaces,
  saveWorkspace,
  workspacePreset,
} from '../src/chrome/workspaces.ts';

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');

test('status-bar item visibility defaults to all visible and toggles one item at a time', () => {
  resetStatusBarItemsForTests();
  assert.deepEqual({ ...statusBarItemsSnapshot() }, { ...DEFAULT_STATUS_BAR_ITEMS });
  let notified = 0;
  const off = subscribeStatusBarItems(() => { notified += 1; });
  toggleStatusBarItem('grid');
  assert.equal(statusBarItemsSnapshot().grid, false);
  assert.equal(statusBarItemsSnapshot().ortho, true, 'only the toggled chip hides');
  assert.equal(notified, 1);
  setStatusBarItemVisible('grid', false);
  assert.equal(notified, 1, 'a no-op set publishes nothing');
  setStatusBarItemVisible('coordinates', false);
  assert.equal(statusBarItemsSnapshot().coordinates, false);
  assert.equal(notified, 2);
  off();
  toggleStatusBarItem('osnap');
  assert.equal(notified, 2, 'unsubscribed listeners stop hearing updates');
  resetStatusBarItems();
  assert.deepEqual({ ...statusBarItemsSnapshot() }, { ...DEFAULT_STATUS_BAR_ITEMS });
  assert.equal(statusBarItemFromMenuId(STATUS_BAR_MENU_IDS.grid), 'grid');
  assert.equal(statusBarItemFromMenuId(STATUS_BAR_MENU_IDS.reset), null);
  assert.equal(statusBarItemFromMenuId('unknown'), null);
  resetStatusBarItemsForTests();
});

test('the customization menu is checkable, keeps its order and disables unavailable chips', () => {
  const all = statusBarCustomizeMenu(DEFAULT_STATUS_BAR_ITEMS);
  assert.deepEqual(all.sections.map(section => section.id), [
    'statusbar.display', 'statusbar.drafting', 'statusbar.utilities', 'statusbar.actions', 'statusbar.reset',
  ]);
  const items = all.sections.flatMap(section => section.items);
  assert.deepEqual(items.map(item => item.id), STATUS_BAR_ITEM_IDS.map(id => STATUS_BAR_MENU_IDS[id])
    .concat([STATUS_BAR_ACTION_IDS.draftingSettings, STATUS_BAR_ACTION_IDS.options, STATUS_BAR_MENU_IDS.reset]));
  for (const item of items.slice(0, STATUS_BAR_ITEM_IDS.length)) {
    assert.equal(item.checked, true);
    assert.equal(item.enabled, true);
    assert.equal(item.command, null);
  }
  const drafting = items.find(item => item.id === STATUS_BAR_ACTION_IDS.draftingSettings);
  const options = items.find(item => item.id === STATUS_BAR_ACTION_IDS.options);
  assert.equal(drafting.command, 'DSETTINGS');
  assert.equal(drafting.key, 'status.customize.drafting_settings');
  assert.equal(drafting.enabled, true);
  assert.equal(options.command, 'OPTIONS');
  assert.equal(options.key, 'status.customize.options');
  assert.equal(options.enabled, true);
  const actionsOff = statusBarCustomizeMenu(DEFAULT_STATUS_BAR_ITEMS, {}, { draftingSettings: false, options: true });
  const actionById = id => actionsOff.sections.flatMap(section => section.items).find(item => item.id === id);
  assert.equal(actionById(STATUS_BAR_ACTION_IDS.draftingSettings).enabled, false);
  assert.equal(actionById(STATUS_BAR_ACTION_IDS.options).enabled, true);
  assert.equal(items.at(-1).checked, undefined, 'Show all is an action, not a checkbox');
  assert.equal(items.at(-1).enabled, false, 'nothing hidden => Show all disabled');
  const hidden = statusBarCustomizeMenu({ ...DEFAULT_STATUS_BAR_ITEMS, grid: false, viewMode: false }, {
    hoverPreview: false,
  });
  const byId = id => hidden.sections.flatMap(section => section.items).find(item => item.id === id);
  assert.equal(byId(STATUS_BAR_MENU_IDS.grid).checked, false);
  assert.equal(byId(STATUS_BAR_MENU_IDS.viewMode).checked, false);
  assert.equal(byId(STATUS_BAR_MENU_IDS.hoverPreview).enabled, false, 'unavailable chip cannot be re-shown');
  assert.equal(byId(STATUS_BAR_MENU_IDS.reset).enabled, true, 'any hidden chip enables Show all');
  for (const id of STATUS_BAR_ITEM_IDS) {
    for (const catalog of [zh, en]) {
      assert.equal(typeof catalog[STATUS_BAR_ITEM_KEYS[id]], 'string', STATUS_BAR_ITEM_KEYS[id]);
    }
  }
  for (const catalog of [zh, en]) {
    for (const key of ['status.customize.show_all', 'status.customize.drafting_settings', 'status.customize.options']) {
      assert.equal(typeof catalog[key], 'string', key);
      assert.ok(catalog[key].trim().length > 0, key);
    }
  }
});

test('StatusBar reads the visibility store and opens the shared menu on right-click', async () => {
  const bar = await readModule('components/StatusBar.tsx');
  assert.ok(bar.includes("import { useStatusBarContextMenu } from './StatusBarContextMenu.tsx'"));
  assert.ok(bar.includes('useStatusBarItems'));
  assert.ok(bar.includes('onContextMenu={statusBarMenu.onContextMenu}'));
  assert.ok(bar.includes('{statusBarMenu.menu}'));
  assert.ok(bar.includes('statusItems.coordinates ? ('));
  assert.ok(bar.includes('viewMode && statusItems.viewMode ? ('));
  for (const id of ['grid', 'ortho', 'snap', 'osnap', 'hoverPreview']) {
    assert.ok(bar.includes(`statusItems.${id} ? (`), `missing visibility gate ${id}`);
  }
  for (const id of ['commandLine', 'dynamicPrompt', 'cleanScreen', 'properties', 'fileInfo', 'diagnostics']) {
    assert.ok(bar.includes(`statusItems.${id} && (`) || bar.includes(`statusItems.${id} ? (`), `missing utility visibility gate ${id}`);
  }
  assert.equal(bar.includes('useState'), false, 'menu state lives in the hook, not the bar');
  assert.equal(/[\u3400-\u9fff\uf900-\ufaff]/.test(bar), false, 'no hardcoded CJK');

  const hook = await readModule('components/StatusBarContextMenu.tsx');
  assert.ok(hook.includes("import { ContextMenu } from './ContextMenu.tsx'"));
  assert.ok(hook.includes('statusBarCustomizeMenu(visible, available)'));
  assert.ok(hook.includes('item.id === STATUS_BAR_MENU_IDS.reset'));
  assert.ok(hook.includes('resetStatusBarItems()'));
  assert.ok(hook.includes('statusBarItemFromMenuId(item.id)'));
  assert.ok(hook.includes('toggleStatusBarItem(id)'));
  assert.ok(hook.includes('if (item.command !== null) {'));
  assert.ok(hook.includes('shell.runCommand(item.command)'));
  assert.equal(/[\u3400-\u9fff\uf900-\ufaff]/.test(hook), false, 'no hardcoded CJK');
  assert.ok(hook.includes('onCustomizeClick'), 'the hook exposes a button anchor');
  assert.ok(hook.includes('return { onContextMenu, onCustomizeClick, menu }'));

  const component = await readModule('components/ContextMenu.tsx');
  assert.ok(component.includes('context-menu__check'));
  assert.ok(component.includes("item.checked === undefined ? 'menuitem' : 'menuitemcheckbox'"));
  assert.ok(component.includes('aria-checked={item.checked === undefined ? undefined : item.checked}'));
  const css = await readCss();
  assert.match(css, /\.context-menu__check\s*\{[^}]*width:\s*12px/);
});

test('the Customization button opens the same shared menu anchored at its own rect', async () => {
  const hook = await readModule('components/StatusBarContextMenu.tsx');
  // The button computes its anchor from the real button rect and reuses the
  // one `statusBarCustomizeMenu` model; no menu logic is copied.
  assert.ok(hook.includes('event.currentTarget.getBoundingClientRect()'));
  assert.ok(hook.includes('setAnchor({ x: rect.left, y: rect.top })'));
  assert.ok(hook.includes('statusBarCustomizeMenu(visible, available)'));
  assert.ok(hook.includes('if (item.id === STATUS_BAR_MENU_IDS.reset)'));

  const bar = await readModule('components/StatusBar.tsx');
  assert.ok(bar.includes('onClick={statusBarMenu.onCustomizeClick}'));
  assert.ok(bar.includes('className="statusbar__customize"'));
  assert.ok(bar.includes('icon="menu"'));
  assert.ok(bar.includes("label={t('status.customize.title')}"));
  assert.ok(bar.includes("title={t('status.customize.title')}"));
  assert.equal(bar.split('{statusBarMenu.menu}').length - 1, 1, 'one menu instance per bar');
  const end = bar.slice(bar.indexOf('statusbar__group--end'));
  const tray = end.indexOf('statusbar__tray-settings');
  const customize = end.indexOf('statusbar__customize');
  assert.ok(tray > 0 && customize > tray, 'Customization is the rightmost entry');
  for (const catalog of [zh, en]) {
    assert.equal(typeof catalog['status.customize.title'], 'string');
    assert.ok(catalog['status.customize.title'].trim().length > 0);
  }
  const css = await readCss();
  assert.match(css, /\.statusbar__customize\s*\{[^}]*width:\s*22px/);
  assert.match(css, /\.statusbar__customize:hover:not\(:disabled\)\s*\{[^}]*background:\s*var\(--hover\)/);
});

test('workspace presets capture and re-apply the status-bar item visibility', async () => {
  resetStatusBarItemsForTests();
  resetWorkspaces();
  const custom = { ...DEFAULT_STATUS_BAR_ITEMS, coordinates: false, grid: false };
  const saved = saveWorkspace('Status compact', {
    ribbon: true, palettes: true, fileTabs: true,
  }, 320, custom);
  assert.equal(saved.ok, true);
  const preset = workspacePreset(saved.id);
  assert.equal(preset.statusBarItems.coordinates, false);
  assert.equal(preset.statusBarItems.grid, false);
  assert.equal(preset.statusBarItems.ortho, true);
  assert.equal(Object.keys(preset.statusBarItems).length, 14, 'only the fourteen status item ids are stored');
  applyStatusBarItems(preset.statusBarItems);
  assert.equal(statusBarItemsSnapshot().coordinates, false);
  assert.equal(statusBarItemsSnapshot().grid, false);
  assert.equal(statusBarItemsSnapshot().ortho, true);
  assert.equal(requestApplyWorkspace('drafting-annotation'), true);
  applyStatusBarItems(workspacePreset('drafting-annotation').statusBarItems);
  assert.deepEqual({ ...statusBarItemsSnapshot() }, { ...DEFAULT_STATUS_BAR_ITEMS });
  resetWorkspaces();
  resetStatusBarItemsForTests();

  const surfaces = await readModule('components/WorkspaceSurfaces.tsx');
  assert.ok(surfaces.includes('statusBarItemsSnapshot()'));
  assert.ok(surfaces.includes('saveWorkspace(name, shell.chromeVisibility, clampWorkspaceWidth(width), statusBarItemsSnapshot())'));
  const app = await readModule('App.tsx');
  assert.ok(app.includes("import { applyStatusBarItems } from './chrome/statusbar-items.ts'"));
  assert.ok(app.includes('applyStatusBarItems(preset.statusBarItems);'));
});
