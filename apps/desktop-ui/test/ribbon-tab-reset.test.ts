// CommandManager tab-layout reset (right-click "Reset Tab Layout to Default").
//
// The reset row restores the session display store's three presentation
// choices (hidden tabs, tab order and large-buttons-with-text) to their
// defaults. The pure row helper is imported directly; the band wiring is a
// source-level contract because the Node test runner has no JSX loader. No
// command, IPC or storage is involved.
import test, { afterEach, beforeEach } from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { readCatalog, readModule } from './helpers.ts';
import { MECHANICAL_RIBBON_TABS } from '../src/domains/mechanical/ribbon.ts';
import {
  ribbonDisplaySnapshot,
  resetRibbonDisplayState,
  setHiddenIds,
  setTabOrder,
  subscribeRibbonDisplay,
  toggleCommandManager,
  toggleLargeButtons,
} from '../src/domains/ui/ribbon-display-store.ts';
import {
  RIBBON_RESET_KEY,
  RIBBON_TAB_RESET_ITEM_ID,
  ribbonResetItem,
} from '../src/domains/ui/ribbon-tab-reset.ts';
import {
  RIBBON_TAB_VISIBILITY_PREFIX,
  ribbonTabIdFromVisibilityItemId,
  ribbonTabVisibilityItems,
  toggleRibbonTabVisibility,
  visibleRibbonTabs,
} from '../src/domains/ui/ribbon-tab-visibility.ts';

const STORE = 'domains/ui/ribbon-display-store.ts';
const RESET = 'domains/ui/ribbon-tab-reset.ts';
const BAND = 'domains/ui/DomainRibbonBand.tsx';
const VISIBILITY = 'domains/ui/ribbon-tab-visibility.ts';
const ORDER = 'domains/ui/ribbon-tab-order.ts';
const ids = MECHANICAL_RIBBON_TABS.map(tab => tab.id);

beforeEach(() => resetRibbonDisplayState());
afterEach(() => resetRibbonDisplayState());

function between(source, start, end) {
  const from = source.indexOf(start);
  assert.ok(from >= 0, `missing ${start}`);
  const to = source.indexOf(end, from);
  assert.ok(to > from, `missing ${end} after ${start}`);
  return source.slice(from, to);
}

function physicalLines(text) {
  return text.endsWith('\n') ? text.slice(0, -1).split('\n').length : text.split('\n').length;
}

test('ribbonResetItem is a command-free action disabled only at session defaults', () => {
  const defaults = ribbonDisplaySnapshot();
  const row = ribbonResetItem(defaults);
  assert.equal(row.id, 'ribbon-tab-reset');
  assert.equal(row.id, RIBBON_TAB_RESET_ITEM_ID);
  assert.equal(row.key, 'ribbon.reset_commandmanager');
  assert.equal(row.key, RIBBON_RESET_KEY);
  assert.equal(row.command, null, 'the reset row is an action, not a command');
  assert.equal(row.checked, false, 'the reset row is never a checkable state');
  assert.equal(row.enabled, false, 'the row is disabled when every layout choice is default');
  assert.equal(row.pendingKey, undefined);
  assert.equal(row.id.startsWith(RIBBON_TAB_VISIBILITY_PREFIX), false, 'the row id is outside the tab-row prefix');
  assert.equal(ribbonTabIdFromVisibilityItemId(row.id), null, 'the reset row never parses as a tab id');

  setHiddenIds(new Set([ids[1]]));
  const hidden = ribbonResetItem(ribbonDisplaySnapshot());
  assert.equal(hidden.enabled, true, 'any hidden tab enables the reset row');
  assert.equal(hidden.id, row.id, 'stable id across states');
  assert.equal(hidden.key, row.key, 'stable catalog key across states');
  assert.equal(hidden.command, null);
  assert.equal(hidden.checked, false);
  assert.notEqual(hidden, row, 'each menu build gets a fresh row');
  resetRibbonDisplayState();

  setTabOrder([ids[1], ids[0], ...ids.filter(id => id !== ids[1] && id !== ids[0])]);
  assert.equal(ribbonResetItem(ribbonDisplaySnapshot()).enabled, true, 'a non-default order enables the reset row');
  resetRibbonDisplayState();

  toggleLargeButtons();
  assert.equal(ribbonResetItem(ribbonDisplaySnapshot()).enabled, true, 'compact large-button mode enables the reset row');
  resetRibbonDisplayState();

  toggleCommandManager();
  assert.equal(ribbonResetItem(ribbonDisplaySnapshot()).enabled, true, 'a disabled CommandManager enables the reset row');
  resetRibbonDisplayState();
  assert.equal(ribbonResetItem(ribbonDisplaySnapshot()).enabled, false, 'reset disables the row again');
});

test('resetRibbonDisplayState restores all four layout choices and notifies once', () => {
  setHiddenIds(new Set([ids[0], ids[2]]));
  setTabOrder([ids[2], ids[0], ...ids.filter(id => id !== ids[2] && id !== ids[0])]);
  toggleLargeButtons();
  toggleCommandManager();
  const before = ribbonDisplaySnapshot();
  assert.equal(ribbonResetItem(before).enabled, true);

  let calls = 0;
  const unsubscribe = subscribeRibbonDisplay(() => { calls += 1; });
  resetRibbonDisplayState();
  unsubscribe();

  assert.equal(calls, 1, 'reset publishes one notification');
  const after = ribbonDisplaySnapshot();
  assert.equal(after.enabled, true, 'the CommandManager is enabled again');
  assert.equal(after.hiddenIds.size, 0, 'hidden tabs are cleared');
  assert.deepEqual(after.order, [], 'order returns to registration order');
  assert.equal(after.largeButtonsWithText, true, 'large buttons with text is restored');
  assert.equal(ribbonResetItem(after).enabled, false, 'the reset row disables after reset');
  assert.equal(Object.isFrozen(after), true);
  assert.equal(before.hiddenIds.has(ids[0]), true, 'the earlier snapshot is not mutated');
  assert.equal(before.largeButtonsWithText, false, 'the earlier snapshot keeps compact mode');
  assert.deepEqual(
    visibleRibbonTabs(MECHANICAL_RIBBON_TABS, after.hiddenIds).map(tab => tab.id),
    ids,
    'every real tab is visible after reset',
  );
});

test('show all and the large-button toggle keep their scopes while the visibility guard stays enforced', () => {
  setHiddenIds(new Set([ids[0], ids[2]]));
  toggleLargeButtons();
  setTabOrder([ids[1], ids[0], ...ids.filter(id => id !== ids[1] && id !== ids[0])]);
  // The exact call the band's show-all branch makes.
  setHiddenIds(new Set());
  const afterShowAll = ribbonDisplaySnapshot();
  assert.equal(afterShowAll.hiddenIds.size, 0, 'show all clears hidden tabs only');
  assert.equal(afterShowAll.largeButtonsWithText, false, 'show all keeps compact mode');
  assert.deepEqual(
    afterShowAll.order,
    [ids[1], ids[0], ...ids.filter(id => id !== ids[1] && id !== ids[0])],
    'show all keeps the saved order',
  );
  const rows = ribbonTabVisibilityItems(MECHANICAL_RIBBON_TABS, afterShowAll.hiddenIds);
  assert.ok(rows.every(row => row.checked && row.enabled), 'show all leaves every visibility row checked');

  toggleLargeButtons();
  const afterToggle = ribbonDisplaySnapshot();
  assert.equal(afterToggle.largeButtonsWithText, true, 'the large-button toggle still flips the display mode');
  assert.deepEqual(afterToggle.order, afterShowAll.order, 'the large-button toggle keeps the order');
  assert.equal(afterToggle.hiddenIds.size, 0, 'the large-button toggle keeps visibility');

  const onlyFirstVisible = new Set(ids.slice(1));
  assert.equal(
    toggleRibbonTabVisibility(MECHANICAL_RIBBON_TABS, onlyFirstVisible, ids[0]),
    null,
    'hiding the last visible tab is still refused',
  );
  const shown = toggleRibbonTabVisibility(MECHANICAL_RIBBON_TABS, onlyFirstVisible, ids[1]);
  assert.ok(shown);
  assert.deepEqual(
    [...shown],
    ids.filter(id => id !== ids[0] && id !== ids[1]),
    'hidden rows can still restore tabs',
  );
});

test('the band appends reset after button display and runs the store reset from its own row', async () => {
  const source = await readModule(BAND);
  assert.match(source, /import\s*\{[^}]*\bresetRibbonDisplayState\b[^}]*\}\s*from '\.\/ribbon-display-store\.ts';/);
  assert.match(source, /import\s*\{[^}]*\bRIBBON_TAB_RESET_ITEM_ID\b[^}]*\bribbonResetItem\b[^}]*\}\s*from '\.\/ribbon-tab-reset\.ts';/);
  const visibilityAt = source.indexOf("id: 'ribbon-tab-visibility'");
  const orderAt = source.indexOf("id: 'ribbon-tab-order'");
  const displayAt = source.indexOf("id: 'ribbon-button-display'");
  const commandManagerAt = source.indexOf("id: 'ribbon-commandmanager'");
  const resetAt = source.indexOf("id: 'ribbon-tab-reset'");
  assert.ok(
    visibilityAt >= 0 && orderAt > visibilityAt && displayAt > orderAt && commandManagerAt > displayAt && resetAt > commandManagerAt,
    'visibility → order → button display → commandmanager → reset',
  );
  assert.ok(
    source.includes('ribbonResetItem(ribbonDisplay, customTabs.tabs.length > 0 || builtInAdditionsTotal(customTabs) > 0)'),
    'the reset section is built from the whole display snapshot',
  );
  const menu = between(source, 'menu={{', 'anchor={tabMenu}');
  assert.equal((menu.match(/\{ id: '/g) ?? []).length, 6, 'exactly six sections');
  assert.equal((menu.match(/\bitems: /g) ?? []).length, 6, 'each section carries its own item list');
  assert.ok(
    source.includes("{ id: 'ribbon-commandmanager', items: [ribbonEnableCommandManagerItem(ribbonDisplay.enabled)] }"),
    'the enable row section reads the whole snapshot',
  );
  assert.ok(source.includes('{below && tabMenu ? ('), 'the reset row is below-placement only');

  const run = between(source, 'onRun={item => {', 'onDismiss=');
  const resetBranch = between(run, 'if (item.id === RIBBON_TAB_RESET_ITEM_ID) {', 'return;');
  assert.ok(resetBranch.includes('resetRibbonDisplayState();'), 'the reset row writes the store reset');
  assert.ok(resetBranch.includes('setTabMenu(null);'), 'the reset row closes the menu');
  assert.equal(resetBranch.includes('setActiveId'), false, 'reset keeps the active tab');
  assert.equal(resetBranch.includes('setHiddenIds'), false, 'reset does not touch hidden ids separately');
  assert.equal(resetBranch.includes('setTabOrder'), false, 'reset does not touch order separately');
  assert.equal(resetBranch.includes('toggleLargeButtons'), false, 'reset does not use the toggle');
  assert.equal(resetBranch.includes('document.'), false, 'reset writes no DOM state');
  assert.equal(resetBranch.includes('localStorage'), false, 'reset writes no storage');
  assert.equal(resetBranch.includes('invoke('), false, 'reset sends no IPC');
  assert.ok(
    run.indexOf('if (item.id === RIBBON_TAB_RESET_ITEM_ID) {') < run.indexOf('const id = ribbonTabIdFromVisibilityItemId(item.id);'),
    'reset is handled before the visibility-id parse',
  );
  assert.equal(source.split('resetRibbonDisplayState()').length - 1, 1, 'the store reset is called exactly once');
  assert.equal(between(source, 'onDismiss=', '/>').includes('resetRibbonDisplayState'), false, 'dismissing the menu never resets');

  // Existing rows and shortcuts keep their branches.
  assert.ok(run.includes('const moveDirection = ribbonTabOrderDirection(item.id);'));
  assert.ok(run.includes('if (next !== null) setTabOrder(next);'));
  assert.ok(run.includes('if (item.id === RIBBON_LARGE_BUTTONS_ITEM_ID) {'));
  assert.ok(run.includes('toggleLargeButtons();'));
  assert.ok(run.includes('if (item.id === RIBBON_SHOW_ALL_TABS_ITEM_ID) {'));
  assert.ok(run.includes('setHiddenIds(new Set<string>());'));
  assert.ok(run.includes('const id = ribbonTabIdFromVisibilityItemId(item.id);'));
  assert.ok(run.includes('const next = toggleRibbonTabVisibility(realTabs, hiddenIds, id);'));
  assert.ok(source.includes('if (tabMenu !== null) return;'), 'the open menu still owns the shortcut');
  assert.ok(source.includes('const nextId = nextRibbonTabId(visibleTabs, currentId, direction);'), 'Ctrl+Page cycling is untouched');
  assert.ok(source.includes('}, [below, commandManagerEnabled, visibleTabs, activeId, shell.popupOpen, tabMenu]);'), 'shortcut effect dependencies are intact');

  const handler = between(source, 'onContextMenu={event => {', '}}');
  assert.equal(handler.includes('resetRibbonDisplayState'), false, 'right-click alone never resets');
  assert.equal(handler.includes('setActiveId'), false, 'right-click still keeps the active tab');
  assert.equal((source.match(/onContextMenu=/g) ?? []).length, 1, 'still one tab handler template');

  const visibility = await readModule(VISIBILITY);
  assert.ok(
    visibility.includes('if (visibleRibbonTabs(tabs, next).length <= 1) return null;'),
    'the last-visible guard is not relaxed',
  );
});

test('the reset helper is framework-free and adds no command, IPC or storage', async () => {
  const reset = await readModule(RESET);
  assert.equal(/from 'react'|@tauri-apps/.test(reset), false, 'the reset helper uses no framework');
  assert.ok(reset.includes('command: null'), 'the reset row carries no command');
  assert.ok(reset.includes('checked: false'), 'the reset row is never a checkable state');
  for (const token of ['invoke(', 'queueCadCommand', 'localStorage', 'sessionStorage', 'indexedDB', 'cad_', 'cad_command', 'window.', 'document.', 'fetch(', "from 'react'"]) {
    assert.equal(reset.includes(token), false, `the reset helper must not use ${token}`);
  }
  for (const name of ['RIBBON_TAB_RESET_ITEM_ID', 'RIBBON_RESET_KEY']) {
    assert.ok(reset.includes(`export const ${name}`), `the reset module exports ${name}`);
  }
  assert.ok(reset.includes('export function ribbonResetItem'), 'the reset module exports the row helper');

  const sources = [
    ['band', await readModule(BAND)],
    ['reset', reset],
    ['store', await readModule(STORE)],
    ['visibility', await readModule(VISIBILITY)],
    ['order', await readModule(ORDER)],
  ];
  for (const [label, source] of sources) {
    for (const token of ['invoke(', 'queueCadCommand', 'localStorage', 'sessionStorage', 'indexedDB', 'cad_', 'cad_command', 'fetch(']) {
      assert.equal(source.includes(token), false, `${label} must not add ${token}`);
    }
  }
});

test('the reset row label exists in both catalogs and the key sets stay identical', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  assert.equal(zh[RIBBON_RESET_KEY], '恢复默认页签设置');
  assert.equal(en[RIBBON_RESET_KEY], 'Reset Tab Layout to Default');
  assert.equal(typeof zh[RIBBON_RESET_KEY], 'string');
  assert.equal(typeof en[RIBBON_RESET_KEY], 'string');
  assert.ok(zh[RIBBON_RESET_KEY].trim().length > 0);
  assert.ok(en[RIBBON_RESET_KEY].trim().length > 0);
  assert.deepEqual(Object.keys(zh).sort(), Object.keys(en).sort(), 'both catalogs keep the same key set');
  assert.equal(zh['ribbon.show_all_tabs'], '显示全部页签');
  assert.equal(en['ribbon.show_all_tabs'], 'Show All Tabs');
  assert.equal(zh['ribbon.move_tab_left'], '向左移动页签');
  assert.equal(en['ribbon.move_tab_left'], 'Move Tab Left');
  assert.equal(zh['ribbon.use_large_buttons_text'], '使用大按钮带文字');
  assert.equal(en['ribbon.use_large_buttons_text'], 'Use Large Buttons with Text');
});

test('the reset helper, band and this suite stay within the file-size gate', async () => {
  const files = [
    ['DomainRibbonBand.tsx', await readModule(BAND)],
    ['ribbon-tab-reset.ts', await readModule(RESET)],
    ['ribbon-display-store.ts', await readModule(STORE)],
    ['this suite', await readFile(new URL(import.meta.url), 'utf8')],
  ];
  for (const [label, text] of files) {
    const lines = physicalLines(text);
    assert.ok(lines > 0 && lines <= 1000, `${label} has ${lines} lines`);
  }
});
