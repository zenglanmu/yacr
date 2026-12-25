// Mechanical Task Pane Resources content panel.
//
// `resources` is the first real content entry, before File Explorer, and the
// first official reference Task Pane tab. Its drawer body lists four existing
// SHELL_ACTIONS rows (Help
// Center, Search commands, Options, About) and dispatches each through the real
// `shell.runAction` entry; it adds no command, IPC, storage key, action token or
// fabricated help/tutorial/forum content. The pure model/store are imported and
// executed; the body/component/stylesheet/i18n contracts read the shipped
// source. No test/build command was run for this change (see the validation
// document).
import test, { afterEach, beforeEach } from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { readCatalog, readModule } from './helpers.ts';
import {
  MECHANICAL_TASKPANE_ENTRIES,
  MECHANICAL_TASKPANE_SIMPLIFIED_IDS,
  MECHANICAL_TASKPANE_SIMPLIFIED_PENDING,
  runTaskPaneEntry,
  taskPaneClick,
  taskPaneContentInMode,
  taskPaneEntry,
  taskPaneEntryVisibleInSimplified,
  taskPanePendingEntries,
  taskPaneVisibleEntryIds,
} from '../src/domains/mechanical/taskpane.ts';
import { SHELL_ACTIONS } from '../src/ribbon/actions.ts';
import {
  resetTaskPaneTabsState,
  taskPaneTabOrderSnapshot,
  taskPaneTabsSnapshot,
} from '../src/domains/mechanical/taskpane-tabs-store.ts';

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');

const MODEL = 'domains/mechanical/taskpane.ts';
const BODY = 'domains/mechanical/ResourcesBody.tsx';
const COMPONENT = 'domains/mechanical/MechanicalTaskPane.tsx';
const CSS = 'domains/mechanical/mechanical-taskpane-resources.css';
const SCOPE = ':root[data-domain="mechanical"]';

const FULL_ENTRY_IDS = [
  'resources', 'file_explorer', 'view_palette', 'appearance', 'custom_properties',
  'properties', 'parameters', 'fileinfo', 'recent', 'options',
  'action_recorder', 'diagnostics',
];

const RESOURCE_ROWS = [
  {
    id: 'help_center',
    action: 'helpCenter',
    labelKey: 'mechanical.menu.help_center',
    icon: 'info',
  },
  {
    id: 'search_commands',
    action: 'conceptSearch',
    labelKey: 'infocenter.search_label',
    icon: 'search',
  },
  {
    id: 'options',
    action: 'options',
    labelKey: 'file.options',
    icon: 'settings',
  },
  {
    id: 'about',
    action: 'about',
    labelKey: 'file.about',
    icon: 'app',
  },
];

beforeEach(() => {
  resetTaskPaneTabsState();
});
afterEach(() => {
  resetTaskPaneTabsState();
});

function physicalLines(text) {
  return text.endsWith('\n') ? text.slice(0, -1).split('\n').length : text.split('\n').length;
}

function scopedRules(css) {
  const clean = css.replace(/\/\*[\s\S]*?\*\//g, '');
  const out = [];
  for (const chunk of clean.split('}')) {
    const open = chunk.indexOf('{');
    if (open === -1) continue;
    const selector = chunk.slice(0, open).trim();
    if (selector === '') continue;
    out.push({ selector, body: chunk.slice(open + 1) });
  }
  return out;
}

function readTestFile(name) {
  return readFile(new URL(name, import.meta.url), 'utf8');
}

test('resources is the first real content entry, before file explorer', () => {
  assert.deepEqual(MECHANICAL_TASKPANE_ENTRIES.map(entry => entry.id), FULL_ENTRY_IDS);
  assert.equal(MECHANICAL_TASKPANE_ENTRIES.length, 12);
  assert.equal(MECHANICAL_TASKPANE_ENTRIES.filter(entry => entry.kind === 'content').length, 11);
  assert.equal(MECHANICAL_TASKPANE_ENTRIES.filter(entry => entry.kind === 'action').length, 1);
  const ids = MECHANICAL_TASKPANE_ENTRIES.map(entry => entry.id);
  assert.equal(ids.indexOf('resources'), 0, 'resources is the first entry');
  assert.equal(ids.indexOf('file_explorer'), ids.indexOf('resources') + 1, 'file explorer follows resources');
  assert.deepEqual(
    ids.slice(0, 5),
    ['resources', 'file_explorer', 'view_palette', 'appearance', 'custom_properties'],
    'the official reference entries keep their relative order',
  );
  const entry = taskPaneEntry('resources');
  assert.equal(entry.kind, 'content');
  assert.equal(entry.content, 'resources');
  assert.equal(entry.labelKey, 'mechanical.taskpane.resources');
  assert.equal(entry.icon, 'info');
});

test('resources toggles the drawer, forwards no action and stays outside simplified mode', () => {
  assert.deepEqual(taskPaneClick(null, 'resources'), { content: 'resources', run: false });
  assert.deepEqual(taskPaneClick('resources', 'resources'), { content: null, run: false });
  assert.deepEqual(taskPaneClick('recent', 'resources'), { content: 'resources', run: false });
  assert.deepEqual(taskPaneClick('resources', 'options'), { content: 'resources', run: true });
  const actions = [];
  runTaskPaneEntry('resources', { runAction: action => { actions.push(action); } });
  assert.deepEqual(actions, [], 'resources opens the drawer and forwards no shell action');

  assert.deepEqual([...MECHANICAL_TASKPANE_SIMPLIFIED_IDS], ['view_palette', 'appearance']);
  assert.equal(MECHANICAL_TASKPANE_SIMPLIFIED_IDS.length, 2);
  assert.equal(MECHANICAL_TASKPANE_SIMPLIFIED_PENDING.length, 2);
  assert.deepEqual(
    taskPanePendingEntries(true).map(pending => pending.id),
    ['3dexperience', 'design_library'],
  );
  assert.equal(taskPaneEntryVisibleInSimplified('resources'), false);
  assert.equal(taskPaneContentInMode('resources', true), null);
  assert.equal(taskPaneContentInMode('resources', false), 'resources');
  assert.deepEqual(
    taskPaneVisibleEntryIds(FULL_ENTRY_IDS, new Set(), true),
    ['view_palette', 'appearance'],
  );
});

test('the default custom order lists all twelve real entries including resources', () => {
  assert.deepEqual([...taskPaneTabOrderSnapshot()], FULL_ENTRY_IDS);
  assert.equal(taskPaneTabOrderSnapshot().length, 12);
  assert.deepEqual([...taskPaneTabsSnapshot().hiddenIds], []);
  assert.equal(taskPaneTabsSnapshot().orderIds.includes('resources'), true);
});

test('the body lists the four existing shell actions and runs them through shell.runAction', async () => {
  const body = await readModule(BODY);
  assert.ok(body.includes("import { SHELL_ACTIONS } from '../../ribbon/actions.ts';"));
  assert.ok(body.includes("import { useI18n, useShell } from '../../context.ts';"));
  assert.ok(body.includes('const shell = useShell();'));
  assert.ok(body.includes("aria-label={t('mechanical.taskpane.resources')}"));
  assert.ok(body.includes('<button'));
  assert.ok(body.includes('type="button"'));
  assert.ok(body.includes('{t(row.labelKey)}'));
  assert.ok(body.includes('<Icon name={row.icon} size={16} />'));
  assert.ok(body.includes('onClick={() => shell.runAction(row.action)}'));
  assert.equal(/action:\s*'/.test(body), false, 'rows use SHELL_ACTIONS constants, not raw action strings');
  for (const row of RESOURCE_ROWS) {
    assert.equal(SHELL_ACTIONS[row.action], row.action, `${row.action} is an existing shell action`);
    assert.ok(body.includes(`action: SHELL_ACTIONS.${row.action}`), `body dispatches ${row.action}`);
    assert.ok(body.includes(`labelKey: '${row.labelKey}'`), `body reuses ${row.labelKey}`);
    assert.ok(body.includes(`icon: '${row.icon}'`), `body uses the ${row.icon} icon`);
    assert.ok(body.includes(`id: '${row.id}'`));
  }
  const used = [...body.matchAll(/SHELL_ACTIONS\.([A-Za-z0-9_]+)/g)].map(match => match[1]);
  assert.deepEqual(
    [...new Set(used)].sort(),
    RESOURCE_ROWS.map(row => row.action).sort(),
    'the body adds no fifth action token',
  );
  for (const banned of [
    "'cad_command'",
    '"cad_command"',
    'invoke(',
    '@tauri-apps',
    'localStorage',
    'sessionStorage',
    'indexedDB',
    'queueCadCommand',
    'runCommand',
    'fetch(',
  ]) {
    assert.equal(body.includes(banned), false, `the body must not add ${banned}`);
  }
  assert.doesNotMatch(body, /[\u3400-\u4dbf\u4e00-\u9fff]/, 'the body carries no raw copy');
  assert.ok(body.includes("import './mechanical-taskpane-resources.css';"));
});

test('the Task Pane opens ResourcesBody under the resources content id', async () => {
  const component = await readModule(COMPONENT);
  assert.ok(component.includes("import { ResourcesBody } from './ResourcesBody.tsx';"));
  assert.match(
    component,
    /openContent === 'recent' \? \(\s*<RecentFilesBody \/>\s*\)\s*: openContent === 'resources' \? \(\s*<ResourcesBody \/>\s*\)/,
    'the resources content opens the body in the existing drawer',
  );
  assert.equal(component.includes('runAction('), false, 'the drawer wrapper calls no shell action itself');
  for (const kept of [
    'sw-taskpane__drawer',
    'sw-taskpane__drawer-body',
    'const outcome = taskPaneClick(openContent, entry.id);',
    'const railEntries = taskPaneVisibleEntryIds(tabs.orderIds, tabs.hiddenIds, simplified)',
    'moveTaskPaneTab(',
    'togglePinned',
    'setTaskPaneFloating(',
  ]) {
    assert.ok(component.includes(kept), `the Task Pane keeps ${kept}`);
  }
  for (const banned of ["'cad_command'", '"cad_command"', 'invoke(', '@tauri-apps', 'localStorage', 'sessionStorage', 'fetch(']) {
    assert.equal(component.includes(banned), false, `the pane must not add ${banned}`);
  }
  assert.match(
    component,
    /openContent === 'recent' \? \([\s\S]*?<RecentFilesBody \/>[\s\S]*?openContent === 'resources' \? \([\s\S]*?<ResourcesBody \/>[\s\S]*?openContent === 'action_recorder' \?/,
    'the resources branch sits between recent and action recorder',
  );
});

test('the resources key and reused action labels are in both catalogs', () => {
  assert.deepEqual(Object.keys(zh).sort(), Object.keys(en).sort());
  assert.equal(zh['mechanical.taskpane.resources'], '资源');
  assert.equal(en['mechanical.taskpane.resources'], 'Resources');
  for (const row of RESOURCE_ROWS) {
    assert.equal(typeof zh[row.labelKey], 'string', `zh-CN is missing ${row.labelKey}`);
    assert.equal(typeof en[row.labelKey], 'string', `en is missing ${row.labelKey}`);
  }
  assert.equal(zh['mechanical.menu.help_center'], '帮助中心');
  assert.equal(en['mechanical.menu.help_center'], 'Help Center');
  assert.equal(zh['infocenter.search_label'], '搜索命令');
  assert.equal(en['infocenter.search_label'], 'Search commands');
  assert.equal(zh['file.options'], '选项');
  assert.equal(en['file.options'], 'Options');
  assert.equal(zh['file.about'], '关于');
  assert.equal(en['file.about'], 'About');
  for (const value of [zh['mechanical.taskpane.resources'], en['mechanical.taskpane.resources']]) {
    assert.doesNotMatch(value, /solidworks|sketchup|revit|autocad/i);
    assert.doesNotMatch(value, /未实现|pending|not implemented/i);
  }
});

test('the resources stylesheet stays mechanical-scoped and styles real rows', async () => {
  const css = await readModule(CSS);
  const clean = css.replace(/\/\*[\s\S]*?\*\//g, '');
  const parsed = scopedRules(css);
  assert.ok(parsed.length >= 8, `expected the full resources coverage, got ${parsed.length} rules`);
  for (const { selector } of parsed) {
    for (const part of selector.split(',')) {
      assert.ok(part.trim().startsWith(SCOPE), `unscoped resources selector: ${part.trim()}`);
      assert.ok(part.includes('.sw-taskpane__resources'), `not a resources selector: ${part.trim()}`);
    }
  }
  for (const className of [
    'sw-taskpane__resources',
    'sw-taskpane__resources-list',
    'sw-taskpane__resources-item',
    'sw-taskpane__resources-row',
    'sw-taskpane__resources-icon',
    'sw-taskpane__resources-label',
  ]) {
    assert.ok(clean.includes(className), `the stylesheet styles ${className}`);
  }
  assert.ok(clean.includes(`${SCOPE} .sw-taskpane__resources-row:focus-visible`), 'row focus is visible');
  assert.ok(clean.includes('min-height: 44px;'), 'rows keep a real 44px target');
  assert.doesNotMatch(clean, /https?:|url\(|@import|@font-face|@keyframes|position: fixed|z-index:/);
  assert.doesNotMatch(clean, /[\u3400-\u4dbf\u4e00-\u9fff]/, 'the stylesheet carries no raw copy');
});

test('the resource model, body, component, stylesheet and suites stay within the line gate', async () => {
  const files = [
    [MODEL, await readModule(MODEL)],
    [BODY, await readModule(BODY)],
    [COMPONENT, await readModule(COMPONENT)],
    [CSS, await readModule(CSS)],
    ['test/mechanical-taskpane-resources.test.ts', await readTestFile('mechanical-taskpane-resources.test.ts')],
    ['test/mechanical-taskpane.test.ts', await readTestFile('mechanical-taskpane.test.ts')],
    ['test/mechanical-taskpane-customize.test.ts', await readTestFile('mechanical-taskpane-customize.test.ts')],
    ['test/mechanical-taskpane-default.test.ts', await readTestFile('mechanical-taskpane-default.test.ts')],
    ['test/mechanical-taskpane-recent.test.ts', await readTestFile('mechanical-taskpane-recent.test.ts')],
    ['test/mechanical-taskpane-rail-drag.test.ts', await readTestFile('mechanical-taskpane-rail-drag.test.ts')],
    ['test/mechanical-taskpane-simplified.test.ts', await readTestFile('mechanical-taskpane-simplified.test.ts')],
  ];
  for (const [label, text] of files) {
    const lines = physicalLines(text);
    assert.ok(lines > 0 && lines <= 1000, `${label} has ${lines} lines`);
  }
});
