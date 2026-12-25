// The mechanical View menu's Show/Hide Task Pane row.
//
// The Task Pane's collapse state already lives in the chrome-local session
// store (`taskpane-ui-store.ts`). The View menu row is one more entry into that
// store: it flips the collapsed flag, adds no CAD command/IPC/storage and
// leaves the dock's own toggle on the same store. Collapsing clears the open
// content drawer; expanding shows the rail with the drawer closed. The state
// updates even while the dock is hidden (no document), and the host gate is
// what shows the pane once a document is visible; there is no second switch.
import test, { afterEach, beforeEach } from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { readCatalog, readModule } from './helpers.ts';
import { MECHANICAL_MENU } from '../src/domains/mechanical/menu.ts';
import { SHELL_ACTIONS } from '../src/ribbon/actions.ts';
import {
  resetTaskPaneUiState,
  setCollapsed,
  setOpenContent,
  subscribeTaskPaneUi,
  taskPaneUiSnapshot,
  toggleCollapsed,
} from '../src/domains/mechanical/taskpane-ui-store.ts';
import {
  resetTaskPaneTabsState,
  setTaskPaneDefault,
  setTaskPaneTabVisible,
  taskPaneDefaultContent,
  taskPaneDefaultIdSnapshot,
  taskPaneTabVisible,
} from '../src/domains/mechanical/taskpane-tabs-store.ts';

const MENU = 'domains/mechanical/menu.ts';
const ACTIONS = 'ribbon/actions.ts';
const SHELL_VALUE = 'shell/shell-value.ts';
const STORE = 'domains/mechanical/taskpane-ui-store.ts';
const COMPONENT = 'domains/mechanical/MechanicalTaskPane.tsx';

beforeEach(() => {
  resetTaskPaneUiState();
  resetTaskPaneTabsState();
});
afterEach(() => {
  resetTaskPaneUiState();
  resetTaskPaneTabsState();
});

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

test('the mechanical View menu carries the Show/Hide Task Pane shell action', async () => {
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
  const display = view.panels.find(panel => panel.id === 'mechanical.menu.view_display');
  assert.ok(display, 'the View display panel exists');
  assert.deepEqual(
    display.items.map(entry => entry.id),
    [
      'mechanical.menu.vscurrent',
      'mechanical.menu.projection',
      'mechanical.menu.grid',
    ],
    'the Display panel keeps only its three pure display rows',
  );
  assert.equal(display.items.length, 3, 'the Display panel has exactly three rows');
  const workspace = view.panels.find(panel => panel.id === 'mechanical.menu.view_workspace');
  assert.ok(workspace, 'the View workspace panel exists');
  assert.deepEqual(
    workspace.items.map(entry => entry.id),
    [
      'mechanical.menu.clean',
      'mechanical.menu.tray',
      'mechanical.menu.command_manager',
      'mechanical.menu.task_pane',
      'mechanical.menu.headsup_toolbar',
      'mechanical.menu.simplified_interface',
      'mechanical.menu.toolbar',
    ],
    'the Workspace panel preserves the moved order and appends the real TOOLBAR command',
  );
  assert.equal(workspace.items.length, 7, 'the Workspace panel has seven rows');
  const item = workspace.items.find(entry => entry.id === 'mechanical.menu.task_pane');
  assert.ok(item, 'the View workspace panel has the Task Pane row');
  assert.equal(item.labelKey, 'mechanical.menu.task_pane');
  assert.equal(item.icon, 'menu', 'the row reuses the menu glyph');
  assert.equal(item.action, SHELL_ACTIONS.taskPane);
  assert.equal(SHELL_ACTIONS.taskPane, 'taskPane');
  assert.equal(item.command, undefined, 'the row adds no CAD command');
  assert.equal(item.pendingKey, undefined);
  assert.equal(item.action !== SHELL_ACTIONS.domainTray, true, 'the tray toggle stays distinct');
  assert.equal(item.action !== SHELL_ACTIONS.commandManager, true, 'the CommandManager toggle stays distinct');

  const menuSource = await readModule(MENU);
  assert.ok(
    menuSource.includes("id: 'mechanical.menu.task_pane', labelKey: 'mechanical.menu.task_pane', icon: 'menu', action: SHELL_ACTIONS.taskPane"),
    'the menu row is declared with the catalog key and shared action',
  );
});

test('runAction toggles the Task Pane session store and adds no CAD command or IPC', async () => {
  const shell = await readModule(SHELL_VALUE);
  assert.match(
    shell,
    /import\s*\{[^}]*\btoggleCollapsed\b[^}]*\}\s*from '\.\.\/domains\/mechanical\/taskpane-ui-store\.ts';/,
  );
  const run = between(shell, 'runAction: action => {', '// Suspend the CAD pointer lane');
  assert.ok(
    run.includes("else if (action === 'taskPane') toggleCollapsed();"),
    'the shell action toggles the session store the dock reads',
  );
  assert.equal(run.includes('submitCommand'), false, 'the toggle sends no rule command');
  assert.equal(run.includes('queueCadCommand'), false, 'the toggle queues no CAD command');
  assert.equal(run.includes('cad_command'), false, 'the toggle sends no command IPC');
  assert.equal(run.includes('invoke('), false, 'the toggle sends no IPC');
  assert.equal(run.includes('localStorage'), false, 'the toggle writes no storage');
  assert.ok(
    run.indexOf("action === 'commandManager'") < run.indexOf("action === 'taskPane'"),
    'the Task Pane branch follows the CommandManager branch and is its own action',
  );

  const actions = await readModule(ACTIONS);
  assert.ok(actions.includes("taskPane: 'taskPane'"));
  const store = await readModule(STORE);
  assert.ok(store.includes('export function toggleCollapsed'), 'the imported toggle is the existing store export');
});

test('toggling the store while the dock is hidden follows the same collapse/expand semantics', () => {
  // No document is involved in the store: the View-menu action flips it no
  // matter whether the dock's host gate (document visible) is currently open.
  assert.deepEqual(taskPaneUiSnapshot(), { collapsed: false, openContent: null });
  toggleCollapsed();
  assert.deepEqual(taskPaneUiSnapshot(), { collapsed: true, openContent: null }, 'the first toggle collapses');
  toggleCollapsed();
  assert.deepEqual(taskPaneUiSnapshot(), { collapsed: false, openContent: null }, 'the second toggle expands the rail');

  setOpenContent('view_palette');
  toggleCollapsed();
  assert.deepEqual(taskPaneUiSnapshot(), { collapsed: true, openContent: null }, 'collapsing clears the open content');
  toggleCollapsed();
  assert.deepEqual(
    taskPaneUiSnapshot(),
    { collapsed: false, openContent: null },
    'expanding restores the rail with the drawer still closed',
  );

  setOpenContent('parameters');
  setCollapsed(true);
  assert.deepEqual(taskPaneUiSnapshot(), { collapsed: true, openContent: null });
  setCollapsed(false);
  assert.deepEqual(taskPaneUiSnapshot(), { collapsed: false, openContent: null });

  // The store notifies subscribers once per real transition, like the dock's
  // own toggle button.
  let calls = 0;
  const unsubscribe = subscribeTaskPaneUi(() => { calls += 1; });
  toggleCollapsed();
  assert.equal(calls, 1, 'the View-menu toggle publishes one notification');
  toggleCollapsed();
  assert.equal(calls, 2);
  unsubscribe();
});

test('the Task Pane row and the store add no command, IPC, storage or second switch', async () => {
  const sources = [
    ['menu', await readModule(MENU)],
    ['store', await readModule(STORE)],
  ];
  for (const [label, source] of sources) {
    for (const token of ['invoke(', 'queueCadCommand', 'localStorage', 'sessionStorage', 'indexedDB', 'cad_', 'cad_command', 'fetch(', '@tauri-apps', "from 'react'"]) {
      assert.equal(source.includes(token), false, `${label} must not add ${token}`);
    }
  }
  const component = await readModule(COMPONENT);
  assert.ok(component.includes('toggleCollapsed'), 'the dock keeps its own toggle on the same store');
  assert.equal(component.includes('setCollapsed(false)'), false, 'the dock still never expands the collapse flag directly');
  assert.equal(
    (component.match(/setCollapsed\(/g) ?? []).length,
    2,
    'only the unpinned canvas and new-document auto-collapse set the collapse flag directly',
  );
  const store = await readModule(STORE);
  for (const name of ['toggleCollapsed', 'setCollapsed', 'setOpenContent', 'resetTaskPaneUiState']) {
    assert.ok(store.includes(`export function ${name}`), `the store still exports ${name}`);
  }
});

test('both catalogs carry the View-menu Task Pane label with identical keys', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  assert.equal(zh['mechanical.menu.task_pane'], '显示/隐藏任务窗格');
  assert.equal(en['mechanical.menu.task_pane'], 'Show/Hide Task Pane');
  assert.deepEqual(Object.keys(zh).sort(), Object.keys(en).sort(), 'both catalogs keep the same key set');
});

test('the View-menu toggle is independent of the Customize hidden set and still clears the drawer', () => {
  assert.equal(setTaskPaneTabVisible('view_palette', false), true);
  assert.equal(setTaskPaneTabVisible('diagnostics', false), true);
  setOpenContent('fileinfo');
  toggleCollapsed();
  assert.deepEqual(taskPaneUiSnapshot(), { collapsed: true, openContent: null });
  assert.equal(taskPaneTabVisible('view_palette'), false, 'collapsing does not restore hidden tabs');
  assert.equal(taskPaneTabVisible('diagnostics'), false);
  toggleCollapsed();
  assert.deepEqual(taskPaneUiSnapshot(), { collapsed: false, openContent: null });
  assert.equal(taskPaneTabVisible('view_palette'), false, 'expanding keeps the hidden set');
  assert.equal(taskPaneTabVisible('diagnostics'), false);
});

test('the View-menu toggle keeps the default tab preference across collapse and expand', () => {
  assert.equal(setTaskPaneDefault('parameters'), true);
  toggleCollapsed();
  assert.equal(taskPaneDefaultIdSnapshot(), 'parameters');
  assert.equal(taskPaneDefaultContent(), 'parameters');
  toggleCollapsed();
  assert.equal(taskPaneUiSnapshot().openContent, null, 'the store still expands with no session content; the pane applies the default once');
  assert.equal(taskPaneDefaultContent(), 'parameters');
  assert.equal(setTaskPaneTabVisible('parameters', false), true);
  assert.equal(taskPaneDefaultIdSnapshot(), null, 'hiding default content clears the preference even through the View-menu session state');
});

test('the changed modules and this suite stay within the file-size gate', async () => {
  const files = [
    ['mechanical/menu.ts', await readModule(MENU)],
    ['ribbon/actions.ts', await readModule(ACTIONS)],
    ['shell/shell-value.ts', await readModule(SHELL_VALUE)],
    ['mechanical/taskpane-ui-store.ts', await readModule(STORE)],
    ['this suite', await readFile(new URL(import.meta.url), 'utf8')],
  ];
  for (const [label, text] of files) {
    const lines = physicalLines(text);
    assert.ok(lines > 0 && lines <= 1000, `${label} has ${lines} lines`);
  }
});
