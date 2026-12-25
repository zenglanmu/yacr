// The mechanical heads-up view toolbar's official "View (Heads-Up)" switch.
//
// Round 29 adds the real show/hide entry the reference keeps under
// `View > Toolbars > View (Heads-Up)`: a chrome-local session store (default
// visible) shared by the mechanical View menu row, its checkmark and the
// floating toolbar. Hiding the toolbar removes only the 13-row toolbar and its
// dropdown portals; the Confirmation Corner keeps its own gate and stays
// mounted. The same View menu row shows the toolbar again. No CAD command, IPC
// payload, browser storage or new i18n key is added.
import test, { afterEach, beforeEach } from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { readCatalog, readModule } from './helpers.ts';
import { MECHANICAL_MENU } from '../src/domains/mechanical/menu.ts';
import { MECHANICAL_HEADSUP_ITEMS } from '../src/domains/mechanical/headsup.ts';
import { mechanicalMenuChecked } from '../src/domains/mechanical/menu-state.ts';
import {
  headsupToolbarVisible,
  headsupVisibleSnapshot,
  resetHeadsUpVisibleState,
  setHeadsUpVisible,
  subscribeHeadsUpVisible,
  toggleHeadsUpVisible,
} from '../src/domains/mechanical/headsup-visible-store.ts';
import {
  resetTaskPaneUiState,
  taskPaneUiSnapshot,
} from '../src/domains/mechanical/taskpane-ui-store.ts';
import {
  resetRibbonDisplayState,
  ribbonDisplaySnapshot,
} from '../src/domains/ui/ribbon-display-store.ts';
import { resetDomainStore, trayHidden } from '../src/domains/store.ts';
import { SHELL_ACTIONS } from '../src/ribbon/actions.ts';
import { COMMAND_CATALOG } from '../src/commands/catalog.ts';
import { LOCAL_CHROME_COMMANDS } from '../src/commands/gating.ts';

const STORE = 'domains/mechanical/headsup-visible-store.ts';
const TOOLBAR = 'domains/mechanical/HeadsUpToolbar.tsx';
const MENU = 'domains/mechanical/menu.ts';
const MENU_STATE = 'domains/mechanical/menu-state.ts';
const DOMAIN_MENU = 'domains/ui/DomainMenuBar.tsx';
const ACTIONS = 'ribbon/actions.ts';
const SHELL_VALUE = 'shell/shell-value.ts';
const ROW_ID = 'mechanical.menu.headsup_toolbar';

beforeEach(() => {
  resetHeadsUpVisibleState();
  resetTaskPaneUiState();
  resetRibbonDisplayState();
  resetDomainStore();
});

afterEach(() => {
  resetHeadsUpVisibleState();
  resetTaskPaneUiState();
  resetRibbonDisplayState();
  resetDomainStore();
});

function between(source, start, end) {
  const from = source.indexOf(start);
  assert.ok(from >= 0, `missing ${start}`);
  const to = source.indexOf(end, from);
  assert.ok(to > from, `missing ${end} after ${start}`);
  return source.slice(from, to);
}

function viewDisplay() {
  const view = MECHANICAL_MENU.find(tab => tab.id === 'mechanical.menu.view');
  assert.ok(view, 'the mechanical View menu exists');
  const display = view.panels.find(panel => panel.id === 'mechanical.menu.view_display');
  assert.ok(display, 'the View display panel exists');
  return display;
}

function headsupRow() {
  const item = viewDisplay().items.find(entry => entry.id === ROW_ID);
  assert.ok(item, 'the heads-up toolbar visibility row exists');
  return item;
}

function physicalLines(text) {
  return text.endsWith('\n') ? text.slice(0, -1).split('\n').length : text.split('\n').length;
}

test('the visibility store defaults visible, is immutable and notifies only on real changes', () => {
  const first = headsupVisibleSnapshot();
  assert.deepEqual(first, { visible: true }, 'the toolbar starts visible');
  assert.equal(Object.isFrozen(first), true);
  assert.equal(headsupVisibleSnapshot(), first, 'the snapshot is stable until it changes');

  let calls = 0;
  const unsubscribe = subscribeHeadsUpVisible(() => { calls += 1; });
  setHeadsUpVisible(true);
  assert.equal(calls, 0, 'setting the current state publishes nothing');
  setHeadsUpVisible(false);
  assert.equal(calls, 1);
  const hidden = headsupVisibleSnapshot();
  assert.deepEqual(hidden, { visible: false });
  assert.notEqual(hidden, first, 'a change publishes a fresh object');
  assert.deepEqual(first, { visible: true }, 'earlier snapshots are never mutated');
  assert.equal(Object.isFrozen(hidden), true);
  setHeadsUpVisible(false);
  assert.equal(calls, 1, 'repeating hidden publishes nothing');

  toggleHeadsUpVisible();
  assert.equal(calls, 2);
  assert.deepEqual(headsupVisibleSnapshot(), { visible: true });
  toggleHeadsUpVisible();
  assert.equal(calls, 3);
  assert.deepEqual(headsupVisibleSnapshot(), { visible: false });

  unsubscribe();
  toggleHeadsUpVisible();
  assert.equal(calls, 3, 'unsubscribed listeners stay silent');
  assert.deepEqual(headsupVisibleSnapshot(), { visible: true });

  resetHeadsUpVisibleState();
  assert.deepEqual(headsupVisibleSnapshot(), { visible: true });
});

test('the store is chrome-local: no storage, DOM, IPC, command or React', async () => {
  const source = await readModule(STORE);
  for (const name of [
    'headsupVisibleSnapshot',
    'headsupToolbarVisible',
    'subscribeHeadsUpVisible',
    'setHeadsUpVisible',
    'toggleHeadsUpVisible',
    'resetHeadsUpVisibleState',
  ]) {
    assert.ok(source.includes(`export function ${name}`), `the store exports ${name}`);
  }
  for (const banned of [
    'invoke(',
    'queueCadCommand',
    'cad_command',
    'cad_',
    '@tauri-apps',
    'localStorage',
    'sessionStorage',
    'indexedDB',
    'fetch(',
    "from 'react'",
    "from 'react-dom'",
    'document.',
    'window.',
    'useState',
  ]) {
    assert.equal(source.includes(banned), false, `the store must not reference ${banned}`);
  }
  assert.equal(/[\u3400-\u9fff\uf900-\ufaff]/.test(source), false, 'no hardcoded CJK');
  assert.ok(physicalLines(source) <= 1000, 'the store stays under the code-file ceiling');
});

test('the toolbar gate selector returns a boolean, never the truthy snapshot object', () => {
  resetHeadsUpVisibleState();
  assert.equal(typeof headsupVisibleSnapshot(), 'object', 'the published snapshot is an object');
  assert.equal(Boolean(headsupVisibleSnapshot()), true, 'the snapshot object is always truthy');
  assert.equal(typeof headsupToolbarVisible(), 'boolean', 'the gate selector returns a primitive');
  assert.equal(headsupToolbarVisible(), true, 'the selector reports visible by default');

  setHeadsUpVisible(false);
  assert.equal(
    Boolean(headsupVisibleSnapshot()),
    true,
    'the hidden snapshot object would still pass a truthiness gate',
  );
  assert.equal(
    headsupToolbarVisible(),
    false,
    'the selector reports hidden, so the toolbar gate is a real false',
  );

  toggleHeadsUpVisible();
  assert.equal(headsupToolbarVisible(), true);
  setHeadsUpVisible(false);
  assert.equal(headsupToolbarVisible(), false);
  resetHeadsUpVisibleState();
  assert.equal(headsupToolbarVisible(), true);
});

test('SHELL_ACTIONS gains the headsupToolbar token and adds no CAD command', async () => {
  assert.equal(SHELL_ACTIONS.headsupToolbar, 'headsupToolbar');
  assert.equal(
    Object.values(SHELL_ACTIONS).filter(value => value === 'headsupToolbar').length,
    1,
    'the action token is unique',
  );
  assert.equal(
    COMMAND_CATALOG.some(command => command.id === 'headsupToolbar' || command.id === 'HEADSUPTOOLBAR'),
    false,
    'no CAD command is added',
  );
  assert.equal(
    LOCAL_CHROME_COMMANDS.includes('headsupToolbar'),
    false,
    'the toggle is a shell action, not a command-line selector',
  );
  const actions = await readModule(ACTIONS);
  assert.ok(actions.includes("headsupToolbar: 'headsupToolbar'"), 'the action token is declared');
});

test('runAction flips the shared store and sends no CAD command, IPC or storage', async () => {
  const shell = await readModule(SHELL_VALUE);
  assert.match(
    shell,
    /import\s*\{\s*toggleHeadsUpVisible\s*\}\s*from '\.\.\/domains\/mechanical\/headsup-visible-store\.ts';/,
  );
  const run = between(shell, 'runAction: action => {', '// Suspend the CAD pointer lane');
  assert.ok(
    run.includes("else if (action === 'headsupToolbar') toggleHeadsUpVisible();"),
    'the shell action toggles the session store the toolbar reads',
  );
  for (const banned of [
    'submitCommand',
    'queueCadCommand',
    'cad_command',
    'invoke(',
    'localStorage',
    'sessionStorage',
    'indexedDB',
    'fetch(',
  ]) {
    assert.equal(run.includes(banned), false, `the headsupToolbar branch must not add ${banned}`);
  }
  const commandManagerAt = run.indexOf("action === 'commandManager'");
  const taskPaneAt = run.indexOf("action === 'taskPane'");
  const headsupAt = run.indexOf("action === 'headsupToolbar'");
  const sceneAt = run.indexOf("action === 'sceneManager'");
  assert.ok(
    commandManagerAt >= 0 && taskPaneAt > commandManagerAt && headsupAt > taskPaneAt && sceneAt > headsupAt,
    'the toggle follows Task Pane and stays its own action before the Scenes branch',
  );

  // The action and the store agree: the default is visible, one click hides,
  // the next click shows.
  assert.equal(headsupVisibleSnapshot().visible, true);
  toggleHeadsUpVisible();
  assert.equal(headsupVisibleSnapshot().visible, false);
  toggleHeadsUpVisible();
  assert.equal(headsupVisibleSnapshot().visible, true);
});

test('the View menu appends the visibility row after Task Pane and keeps the existing order', () => {
  const display = viewDisplay();
  assert.deepEqual(
    display.items.map(item => item.id),
    [
      'mechanical.menu.vscurrent',
      'mechanical.menu.projection',
      'mechanical.menu.grid',
      'mechanical.menu.clean',
      'mechanical.menu.tray',
      'mechanical.menu.command_manager',
      'mechanical.menu.task_pane',
      ROW_ID,
    ],
    'the new row appends after Task Pane without disturbing the existing rows',
  );
  const item = headsupRow();
  assert.equal(item.labelKey, 'mechanical.headsup.label', 'the row reuses the existing toolbar label');
  assert.equal(item.icon, 'view');
  assert.equal(item.action, SHELL_ACTIONS.headsupToolbar);
  assert.equal(item.command, undefined, 'the row adds no CAD command');
  assert.equal(item.pendingKey, undefined, 'the row is a real entry, not pending');
  assert.equal(item.variants, undefined, 'the row is a plain toggle');
  assert.equal(MECHANICAL_HEADSUP_ITEMS.length, 13, 'the floating toolbar keeps its 13 rows');
});

test('mechanicalMenuChecked follows the same store the toolbar reads', () => {
  const item = headsupRow();
  assert.equal(mechanicalMenuChecked(item), true, 'a visible toolbar is checked');
  setHeadsUpVisible(false);
  assert.equal(mechanicalMenuChecked(item), false, 'a hidden toolbar is unchecked');
  toggleHeadsUpVisible();
  assert.equal(mechanicalMenuChecked(item), true, 'the next toggle checks it again');
  toggleHeadsUpVisible();
  assert.equal(mechanicalMenuChecked(item), false);
  setHeadsUpVisible(true);
  assert.equal(mechanicalMenuChecked(item), true);
});

test('the floating toolbar reads the store, hides only itself while hidden and keeps the Corner mounted', async () => {
  const source = await readModule(TOOLBAR);
  assert.match(source, /import React, \{[^}]*\buseSyncExternalStore\b[^}]*\} from 'react';/);
  assert.match(
    source,
    /import \{[\s\S]*?\bheadsupToolbarVisible\b[\s\S]*?\bsubscribeHeadsUpVisible\b[\s\S]*?\} from '\.\/headsup-visible-store\.ts';/,
  );
  assert.ok(
    source.includes('headsupToolbarVisible,'),
    'the getSnapshot selector returns a boolean, not the snapshot object',
  );
  assert.equal(
    source.includes('headsupVisibleSnapshot,'),
    false,
    'the snapshot object is never passed as the truthy toolbar gate',
  );
  const hookAt = source.indexOf('useSyncExternalStore(');
  const shellGateAt = source.indexOf('if (!shellVisible) return null;');
  const gateStart = source.indexOf('{toolbarVisible ? (');
  const gateEnd = source.indexOf(') : null}', gateStart);
  const rowsAt = source.indexOf('headsupEntries(MECHANICAL_HEADSUP_ITEMS)');
  const cornerAt = source.indexOf('<MechanicalConfirmationCorner />');
  assert.ok(hookAt > 0 && shellGateAt > hookAt, 'the store hook runs before the shell gate');
  assert.ok(
    gateStart > shellGateAt && rowsAt > gateStart && gateEnd > rowsAt,
    'the 13 rows live inside the toolbar-only gate and disappear while hidden',
  );
  assert.ok(
    cornerAt > gateEnd,
    'the Confirmation Corner stays mounted outside the toolbar gate while the toolbar is hidden',
  );
  assert.equal(
    source.includes('if (!toolbarVisible) return null;'),
    false,
    'the toolbar flag never unmounts the whole component',
  );
  assert.ok(
    source.includes("const shellVisible = renderedDomain(shell.status) === 'mechanical' && shell.documentVisible;"),
    'the existing mechanical/document gate stays',
  );
  assert.ok(
    source.includes('const toolbarVisible = headsUpVisible && shellVisible;'),
    'the store gates only the toolbar',
  );
  assert.ok(
    source.includes('!toolbarVisible || orientationAnchor === null'),
    'the dropdown portals close with the toolbar',
  );
  assert.equal(source.includes('.filter('), false, 'no row filter hides individual buttons');

  setHeadsUpVisible(false);
  assert.equal(headsupVisibleSnapshot().visible, false);
  assert.equal(MECHANICAL_HEADSUP_ITEMS.length, 13, 'hiding leaves the 13-row model intact');
  assert.deepEqual(
    MECHANICAL_HEADSUP_ITEMS.map(item => item.id),
    [
      'mechanical.headsup.fit',
      'mechanical.headsup.previous',
      'mechanical.headsup.section',
      'mechanical.headsup.isometric',
      'mechanical.headsup.style',
      'mechanical.headsup.hide_show',
      'mechanical.headsup.appearance',
      'mechanical.headsup.scene',
      'mechanical.headsup.view_settings',
      'mechanical.headsup.orbit',
      'mechanical.headsup.pan',
      'mechanical.headsup.zoomin',
      'mechanical.headsup.zoomout',
    ],
    'hiding changes no row, order or menu entry',
  );
  setHeadsUpVisible(true);
  assert.equal(headsupVisibleSnapshot().visible, true);
  assert.equal(MECHANICAL_HEADSUP_ITEMS.length, 13, 'showing restores the same 13-row model');
});

test('the View (Heads-Up) switch leaves the Task Pane, CommandManager and tray stores untouched', () => {
  toggleHeadsUpVisible();
  assert.equal(headsupVisibleSnapshot().visible, false);
  assert.deepEqual(taskPaneUiSnapshot(), { collapsed: false, openContent: null }, 'Task Pane state is unchanged');
  assert.equal(ribbonDisplaySnapshot().enabled, true, 'CommandManager stays enabled');
  assert.equal(trayHidden(), false, 'the domain tray stays visible');
  toggleHeadsUpVisible();
  assert.equal(headsupVisibleSnapshot().visible, true);
  assert.deepEqual(taskPaneUiSnapshot(), { collapsed: false, openContent: null });
  assert.equal(ribbonDisplaySnapshot().enabled, true);
  assert.equal(trayHidden(), false);
});

test('the menu bar subscribes to the visibility store only for mechanical', async () => {
  const source = await readModule(DOMAIN_MENU);
  assert.match(
    source,
    /import \{[\s\S]*?\bsubscribeHeadsUpVisible\b[\s\S]*?\bheadsupVisibleSnapshot\b[\s\S]*?\} from '\.\.\/mechanical\/headsup-visible-store\.ts';/,
  );
  assert.ok(source.includes('mechanical ? subscribeHeadsUpVisible : NO_MECHANICAL_SUBSCRIBE'));
  assert.ok(source.includes('mechanical ? headsupVisibleSnapshot : NO_MECHANICAL_SNAPSHOT'));
  assert.ok(source.includes('const NO_MECHANICAL_SUBSCRIBE = () => () => undefined;'));
  assert.ok(source.includes('const NO_MECHANICAL_SNAPSHOT = () => null;'));
  const earlyReturn = source.indexOf('if (!layout.menu || layout.menu.length === 0) return null;');
  const subscription = source.indexOf('mechanical ? subscribeHeadsUpVisible');
  assert.ok(earlyReturn > 0 && subscription > 0 && subscription < earlyReturn, 'the subscription is unconditional');
  assert.doesNotMatch(source, /useState|useReducer/, 'the checkmark is never a local mirror');
});

test('the row reuses the existing i18n label and both catalogs keep the same key set', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  assert.equal(headsupRow().labelKey, 'mechanical.headsup.label');
  assert.equal(zh['mechanical.headsup.label'], '视图工具栏');
  assert.equal(en['mechanical.headsup.label'], 'View toolbar');
  assert.deepEqual(Object.keys(zh).sort(), Object.keys(en).sort(), 'no key is added to only one catalog');
});

test('the changed modules and this suite stay within the file-size gate', async () => {
  const files = [
    ['mechanical/headsup-visible-store.ts', await readModule(STORE)],
    ['mechanical/HeadsUpToolbar.tsx', await readModule(TOOLBAR)],
    ['mechanical/menu.ts', await readModule(MENU)],
    ['mechanical/menu-state.ts', await readModule(MENU_STATE)],
    ['ui/DomainMenuBar.tsx', await readModule(DOMAIN_MENU)],
    ['ribbon/actions.ts', await readModule(ACTIONS)],
    ['shell/shell-value.ts', await readModule(SHELL_VALUE)],
    ['this suite', await readFile(new URL(import.meta.url), 'utf8')],
  ];
  for (const [label, text] of files) {
    const lines = physicalLines(text);
    assert.ok(lines > 0 && lines <= 1000, `${label} has ${lines} lines`);
  }
});
