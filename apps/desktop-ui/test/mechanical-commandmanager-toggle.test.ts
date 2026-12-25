// CommandManager session-level enable/disable.
//
// The mechanical CommandManager can be hidden from its tab right-click menu and
// shown again from the mechanical View menu. The state lives in the shared
// `ribbon-display-store` (session-only, no storage or IPC); the band stops
// rendering and stops registering its Ctrl+Page listener while disabled, then
// restores the existing visibility/order/compact state when enabled again.
import test, { afterEach, beforeEach } from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { readCatalog, readModule } from './helpers.ts';
import { MECHANICAL_MENU } from '../src/domains/mechanical/menu.ts';
import { MECHANICAL_RIBBON_TABS } from '../src/domains/mechanical/ribbon.ts';
import { SHELL_ACTIONS } from '../src/ribbon/actions.ts';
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
  RIBBON_ENABLE_COMMANDMANAGER_ITEM_ID,
  RIBBON_ENABLE_COMMANDMANAGER_KEY,
  RIBBON_TAB_VISIBILITY_PREFIX,
  ribbonEnableCommandManagerItem,
  ribbonTabIdFromVisibilityItemId,
} from '../src/domains/ui/ribbon-tab-visibility.ts';
import { RIBBON_RESET_KEY, ribbonResetItem } from '../src/domains/ui/ribbon-tab-reset.ts';

const BAND = 'domains/ui/DomainRibbonBand.tsx';
const STORE = 'domains/ui/ribbon-display-store.ts';
const VISIBILITY = 'domains/ui/ribbon-tab-visibility.ts';
const RESET = 'domains/ui/ribbon-tab-reset.ts';
const MENU = 'domains/mechanical/menu.ts';
const ACTIONS = 'ribbon/actions.ts';
const SHELL_VALUE = 'shell/shell-value.ts';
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

test('the store starts enabled, toggles immutably and restores enabled on reset', () => {
  const initial = ribbonDisplaySnapshot();
  assert.equal(initial.enabled, true, 'the CommandManager starts enabled');
  assert.equal(Object.isFrozen(initial), true);

  setHiddenIds(new Set([ids[1]]));
  setTabOrder([ids[2], ids[0]]);
  toggleLargeButtons();
  let calls = 0;
  const unsubscribe = subscribeRibbonDisplay(() => { calls += 1; });
  const beforeToggle = ribbonDisplaySnapshot();
  assert.equal(beforeToggle.enabled, true);

  toggleCommandManager();
  assert.equal(calls, 1, 'the toggle notifies subscribers once');
  const disabled = ribbonDisplaySnapshot();
  assert.equal(disabled.enabled, false);
  assert.equal(beforeToggle.enabled, true, 'the previous snapshot is not mutated');
  assert.notEqual(disabled, beforeToggle, 'a fresh snapshot is published');
  assert.equal(Object.isFrozen(disabled), true);
  assert.deepEqual([...disabled.hiddenIds], [ids[1]]);
  assert.deepEqual(disabled.order, [ids[2], ids[0]]);
  assert.equal(disabled.largeButtonsWithText, false);

  toggleCommandManager();
  assert.equal(calls, 2, 're-enabling notifies subscribers once');
  const restored = ribbonDisplaySnapshot();
  assert.equal(restored.enabled, true);
  assert.deepEqual([...restored.hiddenIds], [ids[1]]);
  assert.deepEqual(restored.order, [ids[2], ids[0]]);
  assert.equal(restored.largeButtonsWithText, false);
  assert.equal(disabled.enabled, false, 'the disabled snapshot stays disabled');

  toggleCommandManager();
  assert.equal(ribbonResetItem(ribbonDisplaySnapshot()).enabled, true, 'a disabled CommandManager makes reset meaningful');
  calls = 0;
  resetRibbonDisplayState();
  unsubscribe();
  assert.equal(calls, 1, 'reset publishes one notification');
  const reset = ribbonDisplaySnapshot();
  assert.equal(reset.enabled, true, 'reset enables the CommandManager again');
  assert.equal(reset.hiddenIds.size, 0);
  assert.deepEqual(reset.order, []);
  assert.equal(reset.largeButtonsWithText, true);
});

test('the tab menu Enable CommandManager row is checkable and mirrors the store', () => {
  const on = ribbonEnableCommandManagerItem(true);
  assert.equal(on.id, RIBBON_ENABLE_COMMANDMANAGER_ITEM_ID);
  assert.equal(on.id, 'ribbon-enable-commandmanager');
  assert.equal(on.key, RIBBON_ENABLE_COMMANDMANAGER_KEY);
  assert.equal(on.key, 'ribbon.enable_commandmanager');
  assert.equal(on.command, null, 'the enable row is not a CAD command');
  assert.equal(on.enabled, true, 'the row can always be clicked');
  assert.equal(on.checked, true, 'checked mirrors enabled');
  assert.equal(on.pendingKey, undefined);
  assert.equal(on.id.startsWith(RIBBON_TAB_VISIBILITY_PREFIX), false);
  assert.equal(ribbonTabIdFromVisibilityItemId(on.id), null, 'the row never parses as a tab id');

  const off = ribbonEnableCommandManagerItem(false);
  assert.equal(off.id, on.id, 'stable id across states');
  assert.equal(off.key, on.key, 'stable catalog key across states');
  assert.equal(off.command, null);
  assert.equal(off.enabled, true, 'an unchecked row can re-enable the band');
  assert.equal(off.checked, false, 'unchecked means the band is disabled');
  assert.notEqual(off, on, 'each menu build gets a fresh row');
});

test('the mechanical View menu carries the show/hide CommandManager shell action', async () => {
  const view = MECHANICAL_MENU.find(tab => tab.id === 'mechanical.menu.view');
  assert.ok(view, 'the mechanical View menu exists');
  assert.deepEqual(
    view.panels.map(panel => panel.id),
    [
      'mechanical.menu.view_display',
      'mechanical.menu.view_workspace',
      'mechanical.menu.view_standard',
      'mechanical.menu.view_zoom',
    ],
    'the Workspace panel follows Display and leads the remaining View sections',
  );
  const workspace = view.panels.find(panel => panel.id === 'mechanical.menu.view_workspace');
  const item = workspace?.items.find(entry => entry.id === 'mechanical.menu.command_manager');
  assert.ok(item, 'the View workspace panel has the CommandManager row');
  assert.equal(item.labelKey, 'mechanical.menu.command_manager');
  assert.equal(item.icon, 'menu', 'the row reuses the menu glyph');
  assert.equal(item.action, SHELL_ACTIONS.commandManager);
  assert.equal(SHELL_ACTIONS.commandManager, 'commandManager');
  assert.equal(item.command, undefined, 'the row adds no CAD command');
  assert.equal(item.pendingKey, undefined);
  assert.equal(item.action !== SHELL_ACTIONS.domainTray, true, 'the tray toggle stays distinct');

  const menuSource = await readModule(MENU);
  assert.ok(
    menuSource.includes("labelKey: 'mechanical.menu.command_manager', icon: 'menu', action: SHELL_ACTIONS.commandManager"),
    'the menu row is declared with the catalog key and shared action',
  );
});

test('runAction switches the shared store and adds no CAD command or IPC', async () => {
  const shell = await readModule(SHELL_VALUE);
  assert.match(
    shell,
    /import\s*\{[^}]*\btoggleCommandManager\b[^}]*\}\s*from '\.\.\/domains\/ui\/ribbon-display-store\.ts';/,
  );
  const run = between(shell, 'runAction: action => {', '// Suspend the CAD pointer lane');
  assert.ok(
    run.includes("else if (action === 'commandManager') toggleCommandManager();"),
    'the shell action toggles the session store',
  );
  assert.equal(run.includes('submitCommand'), false, 'the toggle sends no rule command');
  assert.equal(run.includes('queueCadCommand'), false, 'the toggle queues no CAD command');
  assert.equal(run.includes('cad_command'), false, 'the toggle sends no command IPC');
  assert.equal(run.includes('invoke('), false, 'the toggle sends no IPC');
  assert.equal(run.includes('localStorage'), false, 'the toggle writes no storage');
});

test('the band hides only the below CommandManager, drops its listener and keeps its layout state', async () => {
  const source = await readModule(BAND);
  assert.match(
    source,
    /import\s*\{[^}]*\btoggleCommandManager\b[^}]*\}\s*from '\.\/ribbon-display-store\.ts';/,
  );
  assert.match(
    source,
    /import\s*\{[^}]*\bRIBBON_ENABLE_COMMANDMANAGER_ITEM_ID\b[^}]*\bribbonEnableCommandManagerItem\b[^}]*\}\s*from '\.\/ribbon-tab-visibility\.ts';/,
  );
  assert.ok(
    source.includes('const commandManagerEnabled = below ? ribbonDisplay.enabled : true;'),
    'only the below placement owns the enable switch',
  );
  assert.ok(
    source.includes('if (!below || !commandManagerEnabled) return undefined;'),
    'the Ctrl+Page listener is not registered while disabled',
  );
  assert.ok(
    source.includes('if (!commandManagerEnabled) return customizeDialog;'),
    'a disabled CommandManager renders no ribbon but keeps the Customize dialog',
  );
  assert.ok(
    source.indexOf('if (!active) return null;') < source.indexOf('if (!commandManagerEnabled) return customizeDialog;'),
    'both render guards sit after all hooks',
  );
  assert.ok(
    source.includes('}, [below, commandManagerEnabled, visibleTabs, activeId, shell.popupOpen, tabMenu]);'),
    'the chord listener re-registers when the CommandManager is enabled again',
  );
  assert.ok(
    source.includes('if (commandManagerEnabled) return;'),
    'disabling closes transient menu state',
  );
  assert.ok(source.includes("below && !largeButtonsWithText ? 'domain-ribbon--compact-buttons' : ''"));
  assert.ok(source.includes('const hiddenIds = below ? ribbonDisplay.hiddenIds : EMPTY_HIDDEN;'));
  assert.ok(source.includes('const tabOrder = below ? ribbonDisplay.order : EMPTY_ORDER;'));
  assert.ok(source.includes("id: 'ribbon-commandmanager', items: [ribbonEnableCommandManagerItem(ribbonDisplay.enabled)]"));

  const run = between(source, 'onRun={item => {', 'onDismiss=');
  const enable = between(run, 'if (item.id === RIBBON_ENABLE_COMMANDMANAGER_ITEM_ID) {', 'return;');
  assert.ok(enable.includes('toggleCommandManager();'), 'clicking the row toggles the store');
  assert.ok(enable.includes('setTabMenu(null);'), 'clicking the row closes the menu');
  assert.ok(
    run.indexOf('RIBBON_ENABLE_COMMANDMANAGER_ITEM_ID') < run.indexOf('RIBBON_TAB_RESET_ITEM_ID'),
    'the enable row is handled before reset',
  );
  assert.ok(
    run.indexOf('RIBBON_ENABLE_COMMANDMANAGER_ITEM_ID') < run.indexOf('const id = ribbonTabIdFromVisibilityItemId(item.id);'),
    'the enable row is handled before the visibility-id parse',
  );
  assert.ok(run.includes('if (item.id === RIBBON_TAB_RESET_ITEM_ID) {'));
  assert.ok(run.includes('resetRibbonDisplayState();'));
});

test('the View menu row and the tab row both use the session store without new storage or IPC', async () => {
  const sources = [
    ['band', await readModule(BAND)],
    ['store', await readModule(STORE)],
    ['visibility', await readModule(VISIBILITY)],
    ['reset', await readModule(RESET)],
    ['menu', await readModule(MENU)],
  ];
  for (const [label, source] of sources) {
    for (const token of ['invoke(', 'queueCadCommand', 'localStorage', 'sessionStorage', 'indexedDB', 'cad_', 'cad_command', 'fetch(', '@tauri-apps', "from 'react'"]) {
      if (label === 'band' && token === "from 'react'") continue;
      assert.equal(source.includes(token), false, `${label} must not add ${token}`);
    }
  }
  const actions = await readModule(ACTIONS);
  assert.ok(actions.includes("commandManager: 'commandManager'"));
  assert.ok(actions.includes('no router command'));
  assert.ok(actions.includes('host payload'));
});

test('both catalogs define the new View-menu and tab-menu labels with identical keys', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  assert.equal(zh['mechanical.menu.command_manager'], '显示/隐藏 CommandManager');
  assert.equal(en['mechanical.menu.command_manager'], 'Show/Hide CommandManager');
  assert.equal(zh['ribbon.enable_commandmanager'], '启用 CommandManager');
  assert.equal(en['ribbon.enable_commandmanager'], 'Enable CommandManager');
  assert.equal(RIBBON_ENABLE_COMMANDMANAGER_KEY, 'ribbon.enable_commandmanager');
  assert.ok(RIBBON_RESET_KEY in zh && RIBBON_RESET_KEY in en);
  assert.deepEqual(Object.keys(zh).sort(), Object.keys(en).sort(), 'both catalogs keep the same key set');
});

test('the changed modules and this suite stay within the file-size gate', async () => {
  const files = [
    ['DomainRibbonBand.tsx', await readModule(BAND)],
    ['ribbon-display-store.ts', await readModule(STORE)],
    ['ribbon-tab-visibility.ts', await readModule(VISIBILITY)],
    ['ribbon-tab-reset.ts', await readModule(RESET)],
    ['mechanical/menu.ts', await readModule(MENU)],
    ['ribbon/actions.ts', await readModule(ACTIONS)],
    ['shell/shell-value.ts', await readModule(SHELL_VALUE)],
    ['this suite', await readFile(new URL(import.meta.url), 'utf8')],
  ];
  for (const [label, text] of files) {
    const lines = physicalLines(text);
    assert.ok(lines > 0 && lines <= 1000, `${label} has ${lines} lines`);
  }
});
