// The mechanical View > Workspace submenu (round 51).
//
// The reference keeps the interface and window switches under View > Workspace,
// with Simplified Interface inside it. The six existing rows move verbatim from
// View > Display and one existing real command (`TOOLBAR`) closes the panel so
// its seven offered rows cross `RIBBON_MENU_SUBMENU_MIN`. No command, action,
// IPC payload, storage key or CSS rule is added.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { readCatalog, readModule } from './helpers.ts';
import { MECHANICAL_MENU } from '../src/domains/mechanical/menu.ts';
import {
  MECHANICAL_HELP_ENTRIES,
  mechanicalHelpEntryFor,
} from '../src/domains/mechanical/mechanical-help.ts';
import { ribbonMenuEntriesFor, RIBBON_MENU_SUBMENU_MIN } from '../src/ribbon/ribbon-menu.ts';
import { SHELL_ACTIONS } from '../src/ribbon/actions.ts';
import { COMMAND_CATALOG } from '../src/commands/catalog.ts';
import { LOCAL_CHROME_COMMANDS } from '../src/commands/gating.ts';

const VIEW_ID = 'mechanical.menu.view';
const DISPLAY_IDS = [
  'mechanical.menu.vscurrent',
  'mechanical.menu.projection',
  'mechanical.menu.grid',
];
const WORKSPACE_IDS = [
  'mechanical.menu.clean',
  'mechanical.menu.tray',
  'mechanical.menu.command_manager',
  'mechanical.menu.task_pane',
  'mechanical.menu.headsup_toolbar',
  'mechanical.menu.simplified_interface',
  'mechanical.menu.toolbar',
];

function viewTab() {
  const view = MECHANICAL_MENU.find(tab => tab.id === VIEW_ID);
  assert.ok(view, 'the mechanical View menu exists');
  return view;
}

function workspacePanel() {
  const workspace = viewTab().panels.find(panel => panel.id === 'mechanical.menu.view_workspace');
  assert.ok(workspace, 'the View workspace panel exists');
  return workspace;
}

function physicalLines(text) {
  return text.endsWith('\n') ? text.slice(0, -1).split('\n').length : text.split('\n').length;
}

test('View projects Workspace as a real submenu holding Simplified Interface', () => {
  const view = viewTab();
  assert.deepEqual(view.panels.map(panel => panel.id), [
    'mechanical.menu.view_display',
    'mechanical.menu.view_workspace',
    'mechanical.menu.view_standard',
    'mechanical.menu.view_zoom',
  ], 'Workspace follows Display and leads the remaining View sections');

  const entries = ribbonMenuEntriesFor(view);
  assert.deepEqual(entries.map(entry => [entry.id, entry.kind, entry.rows.length]), [
    ['mechanical.menu.view_display', 'section', 3],
    ['mechanical.menu.view_workspace', 'panel', 7],
    ['mechanical.menu.view_standard', 'panel', 8],
    ['mechanical.menu.view_zoom', 'section', 6],
  ], 'the shared projection keeps Display inline and turns Workspace into a submenu');
  assert.equal(RIBBON_MENU_SUBMENU_MIN, 7, 'seven offered rows is the real submenu threshold');

  const displayEntry = entries.find(entry => entry.id === 'mechanical.menu.view_display');
  assert.ok(displayEntry);
  assert.deepEqual(displayEntry.rows.map(row => row.id), DISPLAY_IDS,
    'Display keeps only the three pure display rows');
  const workspaceEntry = entries.find(entry => entry.id === 'mechanical.menu.view_workspace');
  assert.ok(workspaceEntry);
  assert.equal(workspaceEntry.kind, 'panel');
  assert.equal(workspaceEntry.titleKey, 'mechanical.panel.workspace');
  assert.deepEqual(workspaceEntry.rows.map(row => row.id), WORKSPACE_IDS,
    'the real submenu rows keep the moved order and close with TOOLBAR');
  assert.ok(
    workspaceEntry.rows.some(row => row.item.action === SHELL_ACTIONS.simplifiedInterface
      && row.item.labelKey === 'mechanical.menu.simplified_interface'),
    'View > Workspace > Simplified Interface is a real nested row',
  );
});

test('the moved rows keep their real labels/icons/actions and TOOLBAR is the shared command', () => {
  const items = workspacePanel().items;
  assert.deepEqual(items.map(item => [item.id, item.labelKey, item.icon]), [
    ['mechanical.menu.clean', 'status.clean_screen', 'cleanScreen'],
    ['mechanical.menu.tray', 'domain.tray_toggle', 'menu'],
    ['mechanical.menu.command_manager', 'mechanical.menu.command_manager', 'menu'],
    ['mechanical.menu.task_pane', 'mechanical.menu.task_pane', 'menu'],
    ['mechanical.menu.headsup_toolbar', 'mechanical.headsup.label', 'view'],
    ['mechanical.menu.simplified_interface', 'mechanical.menu.simplified_interface', 'view'],
    ['mechanical.menu.toolbar', 'draw.kind.toolbar', 'app'],
  ], 'every moved row keeps its id, label key and glyph');
  assert.deepEqual(items.map(item => item.action ?? null), [
    SHELL_ACTIONS.cleanScreen,
    SHELL_ACTIONS.domainTray,
    SHELL_ACTIONS.commandManager,
    SHELL_ACTIONS.taskPane,
    SHELL_ACTIONS.headsupToolbar,
    SHELL_ACTIONS.simplifiedInterface,
    null,
  ], 'the six moved action rows keep their real shell actions');
  assert.deepEqual(items.map(item => item.command ?? null), [
    null,
    null,
    null,
    null,
    null,
    null,
    'TOOLBAR',
  ], 'only the appended row is a command');
  assert.ok(items.every(item => item.pendingKey === undefined), 'no Workspace row is a pending placeholder');

  const toolbar = items[items.length - 1];
  assert.equal(toolbar.id, 'mechanical.menu.toolbar');
  assert.equal(toolbar.command, 'TOOLBAR');
  assert.equal(toolbar.action, undefined, 'TOOLBAR dispatches through the command funnel');
  const catalog = COMMAND_CATALOG.filter(entry => entry.id === 'TOOLBAR');
  assert.equal(catalog.length, 1, 'TOOLBAR is one existing shared catalog command');
  assert.equal(catalog[0].labelKey, 'draw.kind.toolbar');
  assert.ok(LOCAL_CHROME_COMMANDS.includes('TOOLBAR'), 'TOOLBAR is an existing chrome-local command');
  assert.equal(
    MECHANICAL_MENU.flatMap(tab => tab.panels).flatMap(panel => [...panel.items])
      .filter(item => item.command === 'TOOLBAR').length,
    1,
    'the menu adds TOOLBAR once rather than a second command row',
  );
});

test('menu item ids stay unique and Help Center derives TOOLBAR from this real row', () => {
  const ids = MECHANICAL_MENU
    .flatMap(tab => tab.panels)
    .flatMap(panel => [...panel.items])
    .map(item => item.id);
  assert.equal(new Set(ids).size, ids.length, 'no menu item id appears twice');
  assert.equal(
    DISPLAY_IDS.some(id => WORKSPACE_IDS.includes(id)),
    false,
    'the moved rows were removed from Display instead of duplicated',
  );

  const help = mechanicalHelpEntryFor('command', 'TOOLBAR');
  assert.ok(help, 'TOOLBAR becomes a real Help Center row from the menu');
  assert.equal(help.kind, 'command');
  assert.equal(help.id, 'mechanical.menu.toolbar');
  assert.equal(help.labelKey, 'draw.kind.toolbar');
  assert.equal(help.icon, 'app');
  assert.equal(help.category, 'mechanical.menu.view');
  assert.equal(help.hintKey, 'draw.kind.toolbar.hint');
  assert.equal(
    MECHANICAL_HELP_ENTRIES.filter(entry => entry.kind === 'command' && entry.command === 'TOOLBAR').length,
    1,
    'the Help catalog keeps the single real TOOLBAR row',
  );
});

test('Workspace is catalog-backed and the menu adds no IPC/storage or oversized file', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  assert.equal(zh['mechanical.panel.workspace'], '工作区');
  assert.equal(en['mechanical.panel.workspace'], 'Workspace');
  assert.equal(zh['mechanical.menu.simplified_interface'], '简化界面');
  assert.equal(en['mechanical.menu.simplified_interface'], 'Simplified Interface');
  assert.deepEqual(Object.keys(zh).sort(), Object.keys(en).sort(), 'both catalogs keep the same key set');

  const source = await readModule('domains/mechanical/menu.ts');
  assert.ok(source.includes(
    "const VIEW_WORKSPACE = panel('mechanical.menu.view_workspace', 'mechanical.panel.workspace'",
  ));
  assert.ok(source.includes('[VIEW_DISPLAY, VIEW_WORKSPACE, VIEW_STANDARD, VIEW_ZOOM]'));
  for (const token of [
    'invoke(',
    'queueCadCommand',
    'cad_command',
    'localStorage',
    'sessionStorage',
    'indexedDB',
    'fetch(',
    '@tauri-apps',
  ]) {
    assert.equal(source.includes(token), false, `menu.ts must not add ${token}`);
  }
  assert.ok(physicalLines(source) <= 1000, `menu.ts has ${physicalLines(source)} lines`);
  const suite = await readFile(new URL(import.meta.url), 'utf8');
  assert.ok(physicalLines(suite) <= 1000, `this suite has ${physicalLines(suite)} lines`);
});
