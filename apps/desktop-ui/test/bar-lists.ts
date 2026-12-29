// Split out of `mechanical-taskpane.test.ts` (piece 2) to keep both files within the 500-line gate.
import test, { afterEach, beforeEach } from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import {
  MECHANICAL_TASKPANE_ENTRIES,
  nextTaskPaneContent,
  runTaskPaneEntry,
  taskPaneClick,
  taskPaneEntry,
} from '../src/domains/mechanical/taskpane.ts';
import {
  mechanicalManagerSnapshot,
  setMechanicalManager,
} from '../src/domains/mechanical/manager-store.ts';
import {
  focusedTrayPanel,
  resetDomainStore,
  setTrayHidden,
  trayHidden,
} from '../src/domains/store.ts';
import { SHELL_ACTIONS } from '../src/ribbon/actions.ts';
import {
  resetTaskPaneUiState,
  setCollapsed,
  setOpenContent,
  subscribeTaskPaneUi,
  taskPaneUiSnapshot,
  toggleCollapsed,
} from '../src/domains/mechanical/taskpane-ui-store.ts';
import { readCatalog, readModule } from './helpers.ts';


const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');

const MODEL = 'domains/mechanical/taskpane.ts';
const STORE = 'domains/mechanical/taskpane-ui-store.ts';
const COMPONENT = 'domains/mechanical/MechanicalTaskPane.tsx';
const CSS = 'domains/mechanical/mechanical-taskpane.css';
const WORKSPACE = 'components/Workspace.tsx';
const SCOPE = ':root[data-domain="mechanical"]';

const CONTENT_IDS = [
  'resources', 'file_explorer', 'view_palette', 'appearance', 'custom_properties',
  'properties', 'parameters', 'fileinfo', 'recent', 'action_recorder', 'diagnostics',
];
const ACTION_IDS = ['options'];
beforeEach(() => resetTaskPaneUiState());
afterEach(() => resetTaskPaneUiState());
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

test('the bar lists the twelve real entries with their kinds and content ids', () => {
  assert.deepEqual(
    MECHANICAL_TASKPANE_ENTRIES.map(entry => [entry.id, entry.kind, entry.content, entry.labelKey]),
    [
      ['resources', 'content', 'resources', 'mechanical.taskpane.resources'],
      ['file_explorer', 'content', 'file_explorer', 'mechanical.taskpane.file_explorer'],
      ['view_palette', 'content', 'view_palette', 'drawing.panel.view_palette'],
      ['appearance', 'content', 'appearance', 'mechanical.manager.appearance'],
      ['custom_properties', 'content', 'custom_properties', 'mechanical.taskpane.custom_properties'],
      ['properties', 'content', 'properties', 'properties.panel'],
      ['parameters', 'content', 'parameters', 'parameters.open'],
      ['fileinfo', 'content', 'fileinfo', 'fileinfo.title'],
      ['recent', 'content', 'recent', 'mechanical.taskpane.recent'],
      ['options', 'action', undefined, 'file.options'],
      ['action_recorder', 'content', 'action_recorder', 'recorder.title'],
      ['diagnostics', 'content', 'diagnostics', 'diagnostics.open'],
    ],
  );
  assert.deepEqual(MECHANICAL_TASKPANE_ENTRIES.map(entry => entry.icon), [
    'info', 'open', 'drawing', 'palette', 'properties', 'properties', 'properties', 'info', 'open', 'settings', 'record', 'diagnostics',
  ]);
  assert.equal(new Set(MECHANICAL_TASKPANE_ENTRIES.map(entry => entry.id)).size, 12, 'ids are unique');
  for (const entry of MECHANICAL_TASKPANE_ENTRIES) {
    assert.equal(typeof zh[entry.labelKey], 'string', `zh-CN is missing ${entry.labelKey}`);
    assert.equal(typeof en[entry.labelKey], 'string', `en is missing ${entry.labelKey}`);
    assert.ok(zh[entry.labelKey].length > 0 && en[entry.labelKey].length > 0, `${entry.labelKey} is empty`);
  }
  assert.deepEqual(
    MECHANICAL_TASKPANE_ENTRIES.filter(entry => entry.kind === 'content').map(entry => entry.content),
    CONTENT_IDS,
  );
  assert.equal(MECHANICAL_TASKPANE_ENTRIES.filter(entry => entry.kind === 'content').length, 11, 'eleven content entries');
  assert.deepEqual(MECHANICAL_TASKPANE_ENTRIES.filter(entry => entry.kind === 'action').map(entry => entry.id), ACTION_IDS, 'only options stays an action entry');
  const ids = MECHANICAL_TASKPANE_ENTRIES.map(entry => entry.id);
  assert.deepEqual(
    ids.slice(0, 5),
    ['resources', 'file_explorer', 'view_palette', 'appearance', 'custom_properties'],
    'the official reference entries keep their relative order',
  );
  assert.equal(ids[9], 'options', 'the options action stays at its existing extra-entry slot');
  assert.deepEqual(
    MECHANICAL_TASKPANE_ENTRIES.slice(8).map(entry => [entry.id, entry.kind, entry.content]),
    [
      ['recent', 'content', 'recent'],
      ['options', 'action', undefined],
      ['action_recorder', 'content', 'action_recorder'],
      ['diagnostics', 'content', 'diagnostics'],
    ],
    'the extra-entry tail keeps its order and content mapping',
  );
  for (const entry of MECHANICAL_TASKPANE_ENTRIES) {
    assert.equal(taskPaneEntry(entry.id), entry, `${entry.id} resolves to its table row`);
  }
});
test('content entries toggle or switch the local open content and run nothing', () => {
  assert.equal(nextTaskPaneContent(null, 'view_palette'), 'view_palette');
  assert.equal(nextTaskPaneContent('view_palette', 'view_palette'), null, 'the same entry closes');
  assert.equal(nextTaskPaneContent('view_palette', 'appearance'), 'appearance', 'another entry switches');
  assert.equal(nextTaskPaneContent('appearance', 'properties'), 'properties');
  assert.equal(nextTaskPaneContent('properties', 'parameters'), 'parameters');
  assert.equal(nextTaskPaneContent('parameters', 'parameters'), null, 'parameters closes on a second click');
  assert.equal(nextTaskPaneContent('parameters', 'view_palette'), 'view_palette');
  assert.equal(nextTaskPaneContent('parameters', 'fileinfo'), 'fileinfo');
  assert.equal(nextTaskPaneContent('fileinfo', 'fileinfo'), null, 'file info closes on a second click');
  assert.equal(nextTaskPaneContent('fileinfo', 'properties'), 'properties');
  assert.deepEqual(taskPaneClick(null, 'view_palette'), { content: 'view_palette', run: false });
  assert.deepEqual(taskPaneClick('view_palette', 'view_palette'), { content: null, run: false });
  assert.deepEqual(taskPaneClick('view_palette', 'appearance'), { content: 'appearance', run: false });
  assert.deepEqual(taskPaneClick('properties', 'properties'), { content: null, run: false });
  assert.deepEqual(taskPaneClick('view_palette', 'parameters'), { content: 'parameters', run: false });
  assert.deepEqual(taskPaneClick('parameters', 'parameters'), { content: null, run: false });
  assert.deepEqual(taskPaneClick('parameters', 'properties'), { content: 'properties', run: false });
  assert.deepEqual(taskPaneClick(null, 'fileinfo'), { content: 'fileinfo', run: false });
  assert.deepEqual(taskPaneClick('fileinfo', 'fileinfo'), { content: null, run: false });
  assert.deepEqual(taskPaneClick('parameters', 'fileinfo'), { content: 'fileinfo', run: false });
  assert.deepEqual(taskPaneClick(null, 'action_recorder'), { content: 'action_recorder', run: false });
  assert.deepEqual(taskPaneClick('action_recorder', 'action_recorder'), { content: null, run: false });
  assert.deepEqual(taskPaneClick('fileinfo', 'action_recorder'), { content: 'action_recorder', run: false });
  assert.deepEqual(taskPaneClick('action_recorder', 'diagnostics'), { content: 'diagnostics', run: false });
  assert.deepEqual(taskPaneClick('diagnostics', 'diagnostics'), { content: null, run: false });
});

test('content entries leave the manager store, the tray and the shell alone', () => {
  const initial = mechanicalManagerSnapshot().active;
  setMechanicalManager('mechanical.configurations');
  resetDomainStore();
  setTrayHidden(true);
  assert.equal(trayHidden(), true, 'precondition: the tray is hidden');
  for (const id of CONTENT_IDS) {
    const actions = [];
    runTaskPaneEntry(id, { runAction: action => { actions.push(action); } });
    assert.deepEqual(actions, [], `${id} forwards no shell action`);
    assert.equal(
      mechanicalManagerSnapshot().active,
      'mechanical.configurations',
      `${id} leaves the left manager alone`,
    );
    assert.equal(trayHidden(), true, `${id} leaves the tray visibility alone`);
    assert.equal(focusedTrayPanel(), null, `${id} opens no named tray panel`);
    assert.equal(taskPaneClick('view_palette', id).run, false, `${id} runs no action`);
  }
  setMechanicalManager(initial);
  resetDomainStore();
});

test('action entries keep the open content and forward exactly one shared shell action', () => {
  for (const id of ACTION_IDS) {
    assert.deepEqual(
      taskPaneClick('appearance', id),
      { content: 'appearance', run: true },
      `${id} keeps the open content`,
    );
    assert.deepEqual(taskPaneClick(null, id), { content: null, run: true });
  }
});

test('file info opens in the drawer and never forwards the shared file-info shell action', () => {
  const initial = mechanicalManagerSnapshot().active;
  const actions = [];
  runTaskPaneEntry('fileinfo', { runAction: action => { actions.push(action); } });
  assert.deepEqual(actions, [], 'file info opens in the drawer instead of the shared shell action');
  assert.equal(SHELL_ACTIONS.fileinfo, 'fileinfo');
  assert.equal(mechanicalManagerSnapshot().active, initial, 'file info leaves the manager strip alone');
  const entry = taskPaneEntry('fileinfo');
  assert.equal(entry.kind, 'content');
  assert.equal(entry.content, 'fileinfo');
  assert.equal(entry.labelKey, 'fileinfo.title');
  assert.equal(entry.icon, 'info');
  assert.deepEqual(taskPaneClick(null, 'fileinfo'), { content: 'fileinfo', run: false });
  assert.deepEqual(taskPaneClick('fileinfo', 'fileinfo'), { content: null, run: false });
  assert.deepEqual(
    taskPaneClick('fileinfo', 'parameters'),
    { content: 'parameters', run: false },
    'another content entry switches away from file info',
  );
  assert.deepEqual(
    taskPaneClick('fileinfo', 'options'),
    { content: 'fileinfo', run: true },
    'an action entry keeps the file info drawer open',
  );
});

test('parameters is a content entry and never forwards the parameters shell action', () => {
  const entry = taskPaneEntry('parameters');
  assert.equal(entry.kind, 'content');
  assert.equal(entry.content, 'parameters');
  assert.equal(entry.labelKey, 'parameters.open');
  assert.equal(entry.icon, 'properties');
  const actions = [];
  runTaskPaneEntry('parameters', { runAction: action => { actions.push(action); } });
  assert.deepEqual(actions, [], 'parameters opens in the drawer instead of the shared shell action');
  assert.deepEqual(taskPaneClick(null, 'parameters'), { content: 'parameters', run: false });
  assert.deepEqual(taskPaneClick('parameters', 'parameters'), { content: null, run: false });
  assert.deepEqual(
    taskPaneClick('parameters', 'fileinfo'),
    { content: 'fileinfo', run: false },
    'the file info entry is a content entry and switches the drawer',
  );
  assert.deepEqual(
    taskPaneClick('parameters', 'options'),
    { content: 'parameters', run: true },
    'an action entry keeps the parameters drawer open',
  );
});

test('options forwards only the shared options shell action', () => {
  const initial = mechanicalManagerSnapshot().active;
  resetDomainStore();
  setTrayHidden(true);
  assert.equal(trayHidden(), true, 'precondition: the tray is hidden');
  const actions = [];
  runTaskPaneEntry('options', { runAction: action => { actions.push(action); } });
  assert.equal(mechanicalManagerSnapshot().active, initial, 'options leaves the manager strip alone');
  assert.equal(trayHidden(), true, 'options leaves the tray visibility alone');
  assert.equal(focusedTrayPanel(), null, 'options opens no named tray panel');
  assert.deepEqual(actions, [SHELL_ACTIONS.options]);
  assert.equal(SHELL_ACTIONS.options, 'options');
  setMechanicalManager(initial);
  resetDomainStore();
});

test('the action recorder and diagnostics are content entries and forward no shell action', () => {
  const initial = mechanicalManagerSnapshot().active;
  resetDomainStore();
  setTrayHidden(true);
  assert.equal(trayHidden(), true, 'precondition: the tray is hidden');
  const actions = [];
  for (const id of ['action_recorder', 'diagnostics']) {
    const entry = taskPaneEntry(id);
    assert.equal(entry.kind, 'content', `${id} opens in the drawer`);
    assert.equal(entry.content, id, `${id} maps to its own content id`);
    runTaskPaneEntry(id, { runAction: action => { actions.push(action); } });
    assert.equal(mechanicalManagerSnapshot().active, initial, `${id} leaves the manager strip alone`);
    assert.equal(trayHidden(), true, `${id} leaves the tray visibility alone`);
    assert.equal(focusedTrayPanel(), null, `${id} opens no named tray panel`);
    assert.deepEqual(taskPaneClick(null, id), { content: id, run: false }, `${id} toggles the drawer`);
    assert.deepEqual(taskPaneClick(id, id), { content: null, run: false }, `${id} closes on a second click`);
  }
  assert.deepEqual(actions, [], 'neither forwards its old shared shell action');
  assert.equal(SHELL_ACTIONS.actionRecorder, 'actionRecorder', 'the shared action token is unchanged');
  assert.equal(SHELL_ACTIONS.diagnostics, 'diagnostics', 'the shared action token is unchanged');
  setMechanicalManager(initial);
  resetDomainStore();
});

test('the model forwards shared shell actions and never touches the manager or IPC', async () => {
  const model = await readModule(MODEL);
  assert.ok(model.includes("import { SHELL_ACTIONS } from '../../ribbon/actions.ts';"));
  assert.equal(
    model.includes('SHELL_ACTIONS.parameters'),
    false,
    'parameters is a content entry and forwards no shell action',
  );
  assert.match(
    model,
    /case 'resources':\s*case 'file_explorer':\s*case 'view_palette':\s*case 'appearance':\s*case 'custom_properties':\s*case 'properties':\s*case 'parameters':\s*case 'fileinfo':\s*case 'recent':\s*case 'action_recorder':\s*case 'diagnostics':\s*return;/,
    'the content branch includes resources, file explorer, custom properties, parameters, file info, recent files, action recorder and diagnostics',
  );
  assert.equal(
    model.includes('SHELL_ACTIONS.fileinfo'),
    false,
    'file info is a content entry and forwards no shell action',
  );
  assert.ok(model.includes('shell.runAction(SHELL_ACTIONS.options);'));
  assert.equal(model.includes('SHELL_ACTIONS.actionRecorder'), false, 'action recorder is a content entry');
  assert.equal(model.includes('SHELL_ACTIONS.diagnostics'), false, 'diagnostics is a content entry');
  for (const dropped of [
    'setMechanicalManager',
    'focusTrayPanel',
    'setTrayHidden',
    'manager-store.ts',
    "../store.ts'",
  ]) {
    assert.equal(model.includes(dropped), false, `content entries no longer use ${dropped}`);
  }
  for (const banned of [
    "'cad_command'",
    '"cad_command"',
    'invoke(',
    '@tauri-apps',
    'localStorage',
    'sessionStorage',
    'indexedDB',
    'runCommand',
    'fetch(',
    'addEventListener',
  ]) {
    assert.equal(model.includes(banned), false, `the model must not add ${banned}`);
  }
  for (const entry of MECHANICAL_TASKPANE_ENTRIES) {
    assert.equal('command' in entry, false, `${entry.id} carries no command`);
    assert.equal('action' in entry, false, `${entry.id} carries no raw action token`);
  }
  assert.doesNotMatch(model, /[\u3400-\u4dbf\u4e00-\u9fff]/, 'the model carries no raw copy');
});
export { ACTION_IDS, COMPONENT, CONTENT_IDS, CSS, MODEL, SCOPE, STORE, WORKSPACE, en, physicalLines, scopedRules, zh };
