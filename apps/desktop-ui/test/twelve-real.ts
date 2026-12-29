// Split out of `mechanical-taskpane-customize.test.ts` (piece 2) to keep both files within the 500-line gate.
import test, { afterEach, beforeEach } from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { readCatalog, readModule } from './helpers.ts';
import { MECHANICAL_TASKPANE_ENTRIES } from '../src/domains/mechanical/taskpane.ts';
import {
  hydrateTaskPaneTabs,
  moveTaskPaneTab,
  resetTaskPaneTabsState,
  setTaskPaneDefault,
  setTaskPaneTabVisible,
  subscribeTaskPaneTabs,
  TASK_PANE_TABS_STORAGE_KEY,
  TASK_PANE_TABS_STORAGE_VERSION,
  taskPaneDefaultContent,
  taskPaneDefaultIdSnapshot,
  taskPaneTabOrderSnapshot,
  taskPaneTabVisible,
  taskPaneTabsSnapshot,
  toggleTaskPaneTabVisible,
} from '../src/domains/mechanical/taskpane-tabs-store.ts';
import {
  resetTaskPaneUiState,
  setOpenContent,
  taskPaneUiSnapshot,
  toggleCollapsed,
} from '../src/domains/mechanical/taskpane-ui-store.ts';


const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');

const STORE = 'domains/mechanical/taskpane-tabs-store.ts';
const COMPONENT = 'domains/mechanical/MechanicalTaskPane.tsx';
const DIALOG = 'domains/mechanical/TaskPaneTabsDialog.tsx';
const CSS = 'domains/mechanical/mechanical-taskpane-customize.css';
const RAIL_CSS = 'domains/mechanical/mechanical-taskpane.css';
const SCOPE = ':root[data-domain="mechanical"]';

const ENTRY_IDS = [
  'resources', 'file_explorer', 'view_palette', 'appearance', 'custom_properties',
  'properties', 'parameters', 'fileinfo', 'recent', 'options',
  'action_recorder', 'diagnostics',
];

const CUSTOM_ORDER = [
  'diagnostics', 'options', 'appearance', 'view_palette', 'custom_properties',
  'properties', 'parameters', 'fileinfo', 'file_explorer', 'recent',
  'resources', 'action_recorder',
];

beforeEach(() => {
  resetTaskPaneUiState();
  resetTaskPaneTabsState();
});
afterEach(() => {
  resetTaskPaneUiState();
  resetTaskPaneTabsState();
});

function physicalLines(text) {
  return text.endsWith('\n') ? text.slice(0, -1).split('\n').length : text.split('\n').length;
}

function stripComments(source) {
  return source
    .replace(/\/\*[\s\S]*?\*\//g, '')
    .replace(/(^|[^:])\/\/[^\n]*/g, '$1');
}

function memoryStorage(initial = {}) {
  const entries = new Map(Object.entries(initial));
  const storage = {
    entries,
    writes: 0,
    removes: 0,
    getItem: key => (entries.has(key) ? entries.get(key) : null),
    setItem: (key, value) => {
      storage.writes += 1;
      entries.set(key, String(value));
    },
    removeItem: key => {
      storage.removes += 1;
      entries.delete(key);
    },
  };
  return storage;
}

function replaceLocalStorage(descriptor) {
  const previous = Object.getOwnPropertyDescriptor(globalThis, 'localStorage');
  Object.defineProperty(globalThis, 'localStorage', { configurable: true, ...descriptor });
  return () => {
    if (previous === undefined) delete globalThis.localStorage;
    else Object.defineProperty(globalThis, 'localStorage', previous);
  };
}

function withLocalStorage(storage, body) {
  const restore = replaceLocalStorage({ writable: true, value: storage });
  try {
    return body();
  } finally {
    restore();
  }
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

test('all twelve real entries start visible and only visible entries remain', () => {
  assert.deepEqual(MECHANICAL_TASKPANE_ENTRIES.map(entry => entry.id), ENTRY_IDS);
  assert.deepEqual([...taskPaneTabsSnapshot().hiddenIds], [], 'the default hidden set is empty');
  assert.deepEqual([...taskPaneTabOrderSnapshot()], ENTRY_IDS, 'the default order is the table order');
  assert.equal(Object.isFrozen(taskPaneTabsSnapshot().orderIds), true, 'the order is frozen');
  assert.equal(Object.isFrozen(taskPaneTabsSnapshot()), true, 'the snapshot is frozen');
  for (const entry of MECHANICAL_TASKPANE_ENTRIES) {
    assert.equal(taskPaneTabVisible(entry.id), true, `${entry.id} starts visible`);
  }

  const before = taskPaneTabsSnapshot();
  let calls = 0;
  const unsubscribe = subscribeTaskPaneTabs(() => { calls += 1; });
  assert.equal(setTaskPaneTabVisible('view_palette', false), true, 'hiding changes the state');
  assert.equal(calls, 1, 'one publication per real transition');
  assert.equal(taskPaneTabVisible('view_palette'), false);
  assert.equal(before.hiddenIds.size, 0, 'the previous snapshot is not mutated');
  assert.notEqual(taskPaneTabsSnapshot(), before, 'a change publishes a fresh snapshot');
  assert.equal(Object.isFrozen(taskPaneTabsSnapshot()), true);
  assert.equal(taskPaneTabsSnapshot().hiddenIds.size, 1);

  assert.equal(setTaskPaneTabVisible('view_palette', false), false, 'a repeated hide publishes nothing');
  assert.equal(calls, 1);
  assert.equal(toggleTaskPaneTabVisible('view_palette'), true, 'toggle shows the hidden entry again');
  assert.equal(taskPaneTabVisible('view_palette'), true);
  assert.equal(calls, 2);
  assert.equal(setTaskPaneTabVisible('view_palette', true), false, 'showing an already visible entry is a no-op');
  assert.equal(calls, 2);
  assert.equal(setTaskPaneTabVisible('not_an_entry', false), false, 'unknown ids are ignored');
  assert.equal(calls, 2);
  unsubscribe();
  setTaskPaneTabVisible('appearance', false);
  assert.equal(calls, 2, 'an unsubscribed listener is not called');
});

test('the last visible entry cannot be hidden and stays published untouched', () => {
  const all = MECHANICAL_TASKPANE_ENTRIES.map(entry => entry.id);
  const last = all[all.length - 1];
  for (const id of all.slice(0, -1)) {
    assert.equal(setTaskPaneTabVisible(id, false), true, `${id} hides`);
  }
  assert.equal(all.filter(taskPaneTabVisible).length, 1);
  assert.equal(taskPaneTabVisible(last), true, 'one entry remains visible');

  const before = taskPaneTabsSnapshot();
  let calls = 0;
  const unsubscribe = subscribeTaskPaneTabs(() => { calls += 1; });
  assert.equal(setTaskPaneTabVisible(last, false), false, 'hiding the last visible entry is refused');
  assert.equal(toggleTaskPaneTabVisible(last), false, 'toggle also refuses it');
  assert.equal(calls, 0, 'the refusal publishes nothing');
  assert.equal(taskPaneTabsSnapshot(), before, 'the snapshot is untouched');
  assert.equal(taskPaneTabVisible(last), true);
  assert.equal(all.filter(taskPaneTabVisible).length, 1);
  unsubscribe();
});

test('hiding the open content closes the drawer through the existing store', () => {
  setOpenContent('view_palette');
  assert.equal(setTaskPaneTabVisible('view_palette', false), true);
  assert.equal(taskPaneUiSnapshot().openContent, null, 'hiding the open content closes the drawer');

  resetTaskPaneUiState();
  resetTaskPaneTabsState();
  setOpenContent('parameters');
  assert.equal(setTaskPaneTabVisible('appearance', false), true, 'hiding another content entry succeeds');
  assert.equal(
    taskPaneUiSnapshot().openContent,
    'parameters',
    'hiding a different content entry keeps the open drawer',
  );

  setOpenContent('parameters');
  assert.equal(setTaskPaneTabVisible('options', false), true, 'the action entry can be hidden');
  assert.equal(
    taskPaneUiSnapshot().openContent,
    'parameters',
    'hiding the options action keeps the open drawer',
  );

  assert.equal(setTaskPaneTabVisible('parameters', false), true);
  assert.equal(taskPaneUiSnapshot().openContent, null);
  assert.equal(setTaskPaneTabVisible('parameters', true), true);
  assert.equal(taskPaneUiSnapshot().openContent, null, 'showing an entry does not reopen the drawer');
});

test('resetting the tab store restores all twelve entries and notifies once', () => {
  setTaskPaneTabVisible('view_palette', false);
  setTaskPaneTabVisible('diagnostics', false);
  assert.equal(taskPaneTabsSnapshot().hiddenIds.size, 2);
  let calls = 0;
  const unsubscribe = subscribeTaskPaneTabs(() => { calls += 1; });
  resetTaskPaneTabsState();
  assert.equal(calls, 1, 'reset notifies subscribers once');
  assert.deepEqual([...taskPaneTabsSnapshot().hiddenIds], []);
  for (const entry of MECHANICAL_TASKPANE_ENTRIES) {
    assert.equal(taskPaneTabVisible(entry.id), true, `${entry.id} is visible again`);
  }
  unsubscribe();
});

test('the default content id is validated, persisted, cleared on hide and cleared on reset', () => {
  const storage = memoryStorage();
  withLocalStorage(storage, () => {
    assert.equal(taskPaneDefaultIdSnapshot(), null);
    assert.equal(taskPaneDefaultContent(), null);
    let calls = 0;
    const unsubscribe = subscribeTaskPaneTabs(() => { calls += 1; });
    assert.equal(setTaskPaneDefault('parameters'), true);
    assert.equal(calls, 1);
    assert.equal(taskPaneDefaultIdSnapshot(), 'parameters');
    assert.equal(taskPaneDefaultContent(), 'parameters');
    assert.deepEqual(JSON.parse(storage.entries.get(TASK_PANE_TABS_STORAGE_KEY)), {
      version: 3, hidden: [], order: ENTRY_IDS, defaultId: 'parameters',
    });
    assert.deepEqual(
      Object.keys(JSON.parse(storage.entries.get(TASK_PANE_TABS_STORAGE_KEY))),
      ['version', 'hidden', 'order', 'defaultId'],
      'the v3 write order is version, hidden, order, defaultId',
    );
    assert.equal(setTaskPaneDefault('parameters'), false, 'the same default is a no-op');
    assert.equal(calls, 1);
    assert.equal(setTaskPaneDefault('options'), true, 'an action entry normalizes to no default');
    assert.equal(taskPaneDefaultIdSnapshot(), null);
    assert.equal(setTaskPaneDefault('options'), false);
    assert.equal(calls, 2);
    assert.equal(setTaskPaneDefault(null), false);
    assert.equal(setTaskPaneDefault('fileinfo'), true);
    assert.equal(setTaskPaneDefault(null), true);
    assert.equal(taskPaneDefaultIdSnapshot(), null);
    assert.equal(calls, 4);
    assert.equal(setTaskPaneDefault('fileinfo'), true);
    assert.equal(setTaskPaneTabVisible('fileinfo', false), true);
    assert.equal(taskPaneDefaultIdSnapshot(), null, 'hiding the default content clears it');
    assert.equal(taskPaneDefaultContent(), null);
    assert.deepEqual(JSON.parse(storage.entries.get(TASK_PANE_TABS_STORAGE_KEY)), {
      version: 3, hidden: ['fileinfo'], order: ENTRY_IDS, defaultId: null,
    });
    assert.equal(setTaskPaneDefault('fileinfo'), true, 'a hidden content can be marked but does not resolve');
    assert.equal(taskPaneDefaultIdSnapshot(), 'fileinfo');
    assert.equal(taskPaneDefaultContent(), null);
    unsubscribe();
    resetTaskPaneTabsState();
    assert.equal(taskPaneDefaultIdSnapshot(), null);
    assert.equal(storage.entries.has(TASK_PANE_TABS_STORAGE_KEY), false);
  });
});

test('the tab store persists only its one key and uses no session storage, other key, IPC or command', async () => {
  const source = stripComments(await readModule(STORE));
  assert.equal(TASK_PANE_TABS_STORAGE_KEY, 'yacr.mechanical.taskPaneTabs');
  assert.equal(TASK_PANE_TABS_STORAGE_VERSION, 3);
  assert.deepEqual(
    [...new Set([...source.matchAll(/['"](yacr\.[^'"]+)['"]/g)].map(match => match[1]))],
    ['yacr.mechanical.taskPaneTabs'],
    'the store names exactly one storage key',
  );
  assert.ok(source.includes('localStorage'), 'the preference uses localStorage');
  for (const token of [
    'invoke(',
    'queueCadCommand',
    'sessionStorage',
    'indexedDB',
    'cad_',
    'cad_command',
    'window.',
    'document.',
    '@tauri-apps',
    'fetch(',
    'XMLHttpRequest',
    "from 'react'",
    "from 'react-dom'",
    'SHELL_ACTIONS',
    'writeSetting',
    'readSettings',
  ]) {
    assert.equal(source.includes(token), false, `the tab store must not use ${token}`);
  }
  assert.doesNotMatch(
    source,
    /\b(?:getItem|setItem|removeItem)\(\s*['"]/,
    'every storage access goes through the one key constant',
  );
  assert.ok(source.includes('storage.getItem(TASK_PANE_TABS_STORAGE_KEY)'));
  assert.ok(source.includes('storage.setItem(TASK_PANE_TABS_STORAGE_KEY, JSON.stringify(payload))'));
  assert.ok(source.includes('storage.removeItem(TASK_PANE_TABS_STORAGE_KEY)'));
  assert.doesNotMatch(source, /\.clear\(|\.key\(/, 'the store never touches other storage entries');
  for (const name of [
    'taskPaneTabVisible',
    'setTaskPaneTabVisible',
    'toggleTaskPaneTabVisible',
    'taskPaneDefaultIdSnapshot',
    'setTaskPaneDefault',
    'taskPaneDefaultContent',
    'taskPaneTabsSnapshot',
    'taskPaneTabOrderSnapshot',
    'moveTaskPaneTab',
    'subscribeTaskPaneTabs',
    'hydrateTaskPaneTabs',
    'resetTaskPaneTabsState',
  ]) {
    assert.ok(source.includes(`export function ${name}`), `the tab store exports ${name}`);
  }
  assert.ok(source.includes("from './taskpane-ui-store.ts'"), 'it reuses the existing drawer store');
  assert.ok(source.includes('setOpenContent('), 'hiding the open content closes the existing drawer');
  assert.ok(source.includes('Object.freeze'), 'published snapshots are frozen');
  assert.doesNotMatch(source, /[\u3400-\u4dbf\u4e00-\u9fff]/, 'the store carries no raw copy');
});

test('hiding and showing persist only real hidden ids in one versioned JSON entry', () => {
  const storage = memoryStorage();
  withLocalStorage(storage, () => {
    assert.equal(setTaskPaneTabVisible('view_palette', false), true);
    assert.equal(storage.entries.size, 1, 'only the single preference key is written');
    assert.deepEqual(JSON.parse(storage.entries.get(TASK_PANE_TABS_STORAGE_KEY)), {
      version: 3,
      hidden: ['view_palette'],
      order: ENTRY_IDS,
      defaultId: null,
    });
    assert.equal(storage.writes, 1);

    assert.equal(setTaskPaneTabVisible('diagnostics', false), true);
    assert.deepEqual(JSON.parse(storage.entries.get(TASK_PANE_TABS_STORAGE_KEY)), {
      version: 3,
      hidden: ['view_palette', 'diagnostics'],
      order: ENTRY_IDS,
      defaultId: null,
    });
    assert.equal(storage.writes, 2);

    assert.equal(toggleTaskPaneTabVisible('view_palette'), true);
    assert.deepEqual(JSON.parse(storage.entries.get(TASK_PANE_TABS_STORAGE_KEY)), {
      version: 3,
      hidden: ['diagnostics'],
      order: ENTRY_IDS,
      defaultId: null,
    });
    assert.equal(storage.writes, 3);

    assert.equal(setTaskPaneTabVisible('view_palette', true), false, 'a repeated show is a no-op');
    assert.equal(setTaskPaneTabVisible('not_an_entry', false), false, 'an unknown id is a no-op');
    assert.equal(storage.writes, 3, 'no-op transitions write nothing');
    assert.equal(storage.entries.size, 1);
  });
});

test('hydration restores only real hidden ids and ignores unknown ids and duplicates', () => {
  const storage = memoryStorage({
    [TASK_PANE_TABS_STORAGE_KEY]: JSON.stringify({
      version: 1,
      hidden: ['diagnostics', 'not_an_entry', 'view_palette', 'diagnostics', 7, null],
    }),
  });
  withLocalStorage(storage, () => {
    hydrateTaskPaneTabs();
    assert.equal(Object.isFrozen(taskPaneTabsSnapshot()), true);
    assert.deepEqual([...taskPaneTabsSnapshot().hiddenIds], ['view_palette', 'diagnostics']);
    assert.deepEqual([...taskPaneTabOrderSnapshot()], ENTRY_IDS, 'a v1 payload gets the default order');
    assert.equal(taskPaneTabVisible('view_palette'), false);
    assert.equal(taskPaneTabVisible('diagnostics'), false);
    assert.equal(
      MECHANICAL_TASKPANE_ENTRIES.filter(entry => taskPaneTabVisible(entry.id)).length,
      10,
    );

    // A later real change rewrites the entry in canonical table order and drops
    // the unknown ids that were present in storage.
    assert.equal(setTaskPaneTabVisible('appearance', false), true);
    assert.deepEqual(JSON.parse(storage.entries.get(TASK_PANE_TABS_STORAGE_KEY)), {
      version: 3,
      hidden: ['view_palette', 'appearance', 'diagnostics'],
      order: ENTRY_IDS,
      defaultId: null,
    });
  });
});

test('a restart hydrates the hidden ids the previous session wrote', () => {
  const storage = memoryStorage();
  withLocalStorage(storage, () => {
    assert.equal(setTaskPaneTabVisible('parameters', false), true);
    const persisted = storage.entries.get(TASK_PANE_TABS_STORAGE_KEY);
    assert.deepEqual(JSON.parse(persisted), {
      version: 3, hidden: ['parameters'], order: ENTRY_IDS, defaultId: null,
    });

    // reset clears the one key and the in-memory state (all visible); restore
    // the captured value, then hydrate as a fresh module load would.
    resetTaskPaneTabsState();
    assert.equal(storage.entries.has(TASK_PANE_TABS_STORAGE_KEY), false);
    assert.deepEqual([...taskPaneTabsSnapshot().hiddenIds], []);
    storage.entries.set(TASK_PANE_TABS_STORAGE_KEY, persisted);
    hydrateTaskPaneTabs();
    assert.deepEqual([...taskPaneTabsSnapshot().hiddenIds], ['parameters']);
    assert.deepEqual([...taskPaneTabOrderSnapshot()], ENTRY_IDS);
    assert.equal(taskPaneTabVisible('parameters'), false);
    assert.equal(taskPaneTabVisible('diagnostics'), true);
  });
});

test('moveTaskPaneTab reorders real ids before another id or to the end, keeping hidden ids hidden', () => {
  const initial = taskPaneTabsSnapshot();
  let calls = 0;
  const unsubscribe = subscribeTaskPaneTabs(() => { calls += 1; });

  assert.equal(moveTaskPaneTab('diagnostics', 'view_palette'), true);
  assert.deepEqual([...taskPaneTabOrderSnapshot()], [
    'resources', 'file_explorer', 'diagnostics', 'view_palette', 'appearance', 'custom_properties',
    'properties', 'parameters', 'fileinfo', 'recent', 'options', 'action_recorder',
  ]);
  assert.equal(calls, 1, 'one publication per real move');
  assert.deepEqual([...initial.orderIds], ENTRY_IDS, 'the previous snapshot is not mutated');
  assert.equal(Object.isFrozen(taskPaneTabOrderSnapshot()), true);

  assert.equal(moveTaskPaneTab('diagnostics', 'view_palette'), false, 'same place is a no-op');
  assert.equal(calls, 1, 'a no-op publishes nothing');

  assert.equal(moveTaskPaneTab('view_palette', null), true, 'move to the end');
  assert.deepEqual([...taskPaneTabOrderSnapshot()], [
    'resources', 'file_explorer', 'diagnostics', 'appearance', 'custom_properties', 'properties',
    'parameters', 'fileinfo', 'recent', 'options', 'action_recorder', 'view_palette',
  ]);

  assert.equal(moveTaskPaneTab('options', 'diagnostics'), true);
  assert.equal(setTaskPaneTabVisible('options', false), true, 'hide the moved entry');
  assert.equal(moveTaskPaneTab('fileinfo', 'options'), true, 'move a visible entry before a hidden one');
  assert.equal(taskPaneTabVisible('options'), false, 'moving does not reveal a hidden entry');
  assert.deepEqual([...taskPaneTabOrderSnapshot()], [
    'resources', 'file_explorer', 'fileinfo', 'options', 'diagnostics', 'appearance',
    'custom_properties', 'properties', 'parameters', 'recent', 'action_recorder', 'view_palette',
  ]);
  assert.equal(moveTaskPaneTab('options', null), true, 'a hidden entry can move to the end');
  assert.equal(setTaskPaneTabVisible('options', true), true, 'show it again');
  assert.deepEqual([...taskPaneTabOrderSnapshot()], [
    'resources', 'file_explorer', 'fileinfo', 'diagnostics', 'appearance', 'custom_properties',
    'properties', 'parameters', 'recent', 'action_recorder', 'view_palette', 'options',
  ], 'showing again keeps the moved place');

  const before = taskPaneTabsSnapshot();
  const callsBefore = calls;
  for (const [id, beforeId] of [
    ['not_an_entry', 'view_palette'],
    ['options', 'not_an_entry'],
    ['options', 'options'],
  ]) {
    assert.equal(moveTaskPaneTab(id, beforeId), false, `${id} before ${beforeId} is refused`);
  }
  assert.equal(calls, callsBefore, 'refused moves publish nothing');
  assert.equal(taskPaneTabsSnapshot(), before, 'refused moves keep the same snapshot');
  unsubscribe();
});
export { COMPONENT, CSS, CUSTOM_ORDER, DIALOG, ENTRY_IDS, RAIL_CSS, SCOPE, STORE, en, memoryStorage, physicalLines, replaceLocalStorage, scopedRules, stripComments, withLocalStorage, zh };
