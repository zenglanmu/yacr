// Mechanical Task Pane tab customization: the hidden set, order and default id
// persisted under one versioned localStorage key (with safe hydrate and
// fallbacks), the last-visible guard, hiding the open content closes the
// drawer, hiding the default content clears the default, the shared ContextMenu
// "Customize…" row on a tab/title right-click, the Customize Task Pane Tabs
// dialog (all twelve real entries, checkbox = visible, last visible disabled,
// content-only default toggle), the mechanical-scoped dialog stylesheet, the
// bilingual labels and the unchanged rail/drawer geometry. The store is
// imported and executed with an injected global localStorage;
// component/dialog/stylesheet contracts read the shipped source.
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

test('move and visibility changes persist version 2 with the full order and a restart restores both', () => {
  const storage = memoryStorage();
  withLocalStorage(storage, () => {
    assert.equal(moveTaskPaneTab('diagnostics', 'view_palette'), true);
    const order = [
      'resources', 'file_explorer', 'diagnostics', 'view_palette', 'appearance', 'custom_properties',
      'properties', 'parameters', 'fileinfo', 'recent', 'options', 'action_recorder',
    ];
    assert.deepEqual(JSON.parse(storage.entries.get(TASK_PANE_TABS_STORAGE_KEY)), {
      version: 3, hidden: [], order, defaultId: null,
    });
    assert.equal(storage.writes, 1);

    assert.equal(setTaskPaneTabVisible('diagnostics', false), true);
    assert.deepEqual(JSON.parse(storage.entries.get(TASK_PANE_TABS_STORAGE_KEY)), {
      version: 3, hidden: ['diagnostics'], order, defaultId: null,
    });
    assert.equal(storage.writes, 2);

    assert.equal(moveTaskPaneTab('diagnostics', null), true, 'a hidden tab can move');
    const movedOrder = [...ENTRY_IDS];
    assert.deepEqual(JSON.parse(storage.entries.get(TASK_PANE_TABS_STORAGE_KEY)), {
      version: 3, hidden: ['diagnostics'], order: movedOrder, defaultId: null,
    });
    assert.equal(storage.writes, 3);
    assert.equal(moveTaskPaneTab('diagnostics', null), false, 'the end move is now a no-op');
    assert.equal(storage.writes, 3, 'a no-op move writes nothing');
    assert.equal(taskPaneTabVisible('diagnostics'), false, 'moving never reveals a hidden tab');

    assert.equal(setTaskPaneTabVisible('diagnostics', true), true);
    const persisted = storage.entries.get(TASK_PANE_TABS_STORAGE_KEY);
    assert.deepEqual(JSON.parse(persisted), {
      version: 3, hidden: [], order: movedOrder, defaultId: null,
    });

    resetTaskPaneTabsState();
    assert.equal(storage.entries.has(TASK_PANE_TABS_STORAGE_KEY), false);
    assert.deepEqual([...taskPaneTabOrderSnapshot()], ENTRY_IDS);
    storage.entries.set(TASK_PANE_TABS_STORAGE_KEY, persisted);
    hydrateTaskPaneTabs();
    assert.deepEqual([...taskPaneTabOrderSnapshot()], movedOrder);
    assert.deepEqual([...taskPaneTabsSnapshot().hiddenIds], []);
  });
});

test('version 1 hidden-only payloads keep the default order; invalid version 2 orders fall back without losing hidden ids', () => {
  const legacy = memoryStorage({
    [TASK_PANE_TABS_STORAGE_KEY]: JSON.stringify({ version: 1, hidden: ['parameters'] }),
  });
  withLocalStorage(legacy, () => {
    hydrateTaskPaneTabs();
    assert.deepEqual([...taskPaneTabsSnapshot().hiddenIds], ['parameters']);
    assert.deepEqual([...taskPaneTabOrderSnapshot()], ENTRY_IDS);
  });

  for (const order of [
    null,
    'view_palette',
    [],
    CUSTOM_ORDER.slice(0, 9),
    [...CUSTOM_ORDER.slice(0, 9), 'not_an_entry'],
    [...CUSTOM_ORDER.slice(0, 9), CUSTOM_ORDER[0]],
    [...CUSTOM_ORDER, 'view_palette'],
  ]) {
    const bad = memoryStorage({
      [TASK_PANE_TABS_STORAGE_KEY]: JSON.stringify({ version: 2, hidden: ['view_palette'], order }),
    });
    withLocalStorage(bad, () => {
      assert.doesNotThrow(() => hydrateTaskPaneTabs(), JSON.stringify(order));
      assert.deepEqual([...taskPaneTabsSnapshot().hiddenIds], ['view_palette'], `hidden kept for ${JSON.stringify(order)}`);
      assert.deepEqual([...taskPaneTabOrderSnapshot()], ENTRY_IDS, `order falls back for ${JSON.stringify(order)}`);
    });
  }

  const missingOrder = memoryStorage({
    [TASK_PANE_TABS_STORAGE_KEY]: JSON.stringify({ version: 2, hidden: ['diagnostics'] }),
  });
  withLocalStorage(missingOrder, () => {
    hydrateTaskPaneTabs();
    assert.deepEqual([...taskPaneTabsSnapshot().hiddenIds], ['diagnostics']);
    assert.deepEqual([...taskPaneTabOrderSnapshot()], ENTRY_IDS, 'a missing order gets the default order');
  });

  const valid = memoryStorage({
    [TASK_PANE_TABS_STORAGE_KEY]: JSON.stringify({ version: 2, hidden: ['parameters'], order: CUSTOM_ORDER }),
  });
  withLocalStorage(valid, () => {
    hydrateTaskPaneTabs();
    assert.deepEqual([...taskPaneTabsSnapshot().hiddenIds], ['parameters']);
    assert.deepEqual([...taskPaneTabOrderSnapshot()], CUSTOM_ORDER);
  });
});

test('bad JSON, stale versions, wrong shapes and blocked storage fall back to all visible without throwing', () => {
  const storage = memoryStorage({
    [TASK_PANE_TABS_STORAGE_KEY]: JSON.stringify({ version: 1, hidden: ['diagnostics'] }),
  });
  withLocalStorage(storage, () => {
    hydrateTaskPaneTabs();
    assert.deepEqual([...taskPaneTabsSnapshot().hiddenIds], ['diagnostics']);

    for (const raw of [
      '',
      '{',
      'null',
      '[]',
      'true',
      '"diagnostics"',
      '{}',
      JSON.stringify({ version: 1 }),
      JSON.stringify({ version: 1, hidden: 'diagnostics' }),
      JSON.stringify({ version: 1, hidden: [1, null, false, {}] }),
      JSON.stringify({ version: 2, hidden: 'diagnostics' }),
      JSON.stringify({ version: 2, hidden: [1, null, false, {}] }),
      JSON.stringify({ version: 4, hidden: ['diagnostics'] }),
      JSON.stringify({ hidden: ['diagnostics'] }),
    ]) {
      storage.entries.set(TASK_PANE_TABS_STORAGE_KEY, raw);
      assert.doesNotThrow(() => hydrateTaskPaneTabs(), raw);
      assert.deepEqual([...taskPaneTabsSnapshot().hiddenIds], [], raw);
      for (const entry of MECHANICAL_TASKPANE_ENTRIES) {
        assert.equal(taskPaneTabVisible(entry.id), true, `${raw}: ${entry.id} visible`);
      }
    }
  });

  withLocalStorage(undefined, () => {
    assert.doesNotThrow(() => hydrateTaskPaneTabs());
    assert.deepEqual([...taskPaneTabsSnapshot().hiddenIds], []);
    assert.equal(setTaskPaneTabVisible('diagnostics', false), true, 'in-memory works without storage');
    assert.doesNotThrow(() => resetTaskPaneTabsState());
    assert.equal(taskPaneTabVisible('diagnostics'), true);
  });

  const throwing = {
    getItem() { throw new Error('denied'); },
    setItem() { throw new Error('denied'); },
    removeItem() { throw new Error('denied'); },
  };
  withLocalStorage(throwing, () => {
    assert.doesNotThrow(() => hydrateTaskPaneTabs());
    assert.deepEqual([...taskPaneTabsSnapshot().hiddenIds], []);
    assert.equal(setTaskPaneTabVisible('view_palette', false), true);
    assert.equal(taskPaneTabVisible('view_palette'), false, 'the session state still changes');
    assert.doesNotThrow(() => resetTaskPaneTabsState());
    assert.equal(taskPaneTabVisible('view_palette'), true);
  });

  const restore = replaceLocalStorage({
    get() { throw new Error('SecurityError'); },
  });
  try {
    assert.doesNotThrow(() => hydrateTaskPaneTabs());
    assert.deepEqual([...taskPaneTabsSnapshot().hiddenIds], []);
    assert.equal(setTaskPaneTabVisible('appearance', false), true);
    assert.equal(taskPaneTabVisible('appearance'), false);
    assert.doesNotThrow(() => resetTaskPaneTabsState());
    assert.equal(taskPaneTabVisible('appearance'), true);
  } finally {
    restore();
  }
});

test('a persisted value that hides every entry falls back to all visible', () => {
  const all = MECHANICAL_TASKPANE_ENTRIES.map(entry => entry.id);
  const storage = memoryStorage({
    [TASK_PANE_TABS_STORAGE_KEY]: JSON.stringify({ version: 1, hidden: all }),
  });
  withLocalStorage(storage, () => {
    assert.doesNotThrow(() => hydrateTaskPaneTabs());
    assert.deepEqual([...taskPaneTabsSnapshot().hiddenIds], []);
    assert.equal(all.filter(taskPaneTabVisible).length, all.length, 'every real entry is visible');
  });

  const withUnknown = memoryStorage({
    [TASK_PANE_TABS_STORAGE_KEY]: JSON.stringify({ version: 1, hidden: [...all, 'not_an_entry'] }),
  });
  withLocalStorage(withUnknown, () => {
    hydrateTaskPaneTabs();
    assert.deepEqual([...taskPaneTabsSnapshot().hiddenIds], []);
    assert.equal(all.filter(taskPaneTabVisible).length, all.length);
  });

  const withOrder = memoryStorage({
    [TASK_PANE_TABS_STORAGE_KEY]: JSON.stringify({
      version: 2,
      hidden: all,
      order: CUSTOM_ORDER,
    }),
  });
  withLocalStorage(withOrder, () => {
    hydrateTaskPaneTabs();
    assert.deepEqual([...taskPaneTabsSnapshot().hiddenIds], []);
    assert.equal(all.filter(taskPaneTabVisible).length, all.length, 'all-hidden still falls back to all visible');
    assert.deepEqual([...taskPaneTabOrderSnapshot()], CUSTOM_ORDER, 'a valid order survives the all-hidden fallback');
  });
});

test('reset clears the one key, restores all entries and the last-visible refusal writes nothing', () => {
  const storage = memoryStorage();
  withLocalStorage(storage, () => {
    const all = MECHANICAL_TASKPANE_ENTRIES.map(entry => entry.id);
    for (const id of all.slice(0, -1)) {
      assert.equal(setTaskPaneTabVisible(id, false), true, `${id} hides`);
    }
    assert.equal(all.filter(taskPaneTabVisible).length, 1);
    const persisted = storage.entries.get(TASK_PANE_TABS_STORAGE_KEY);
    const writes = storage.writes;
    assert.equal(setTaskPaneTabVisible(all[all.length - 1], false), false, 'the last visible entry stays');
    assert.equal(storage.writes, writes, 'the refusal writes nothing');
    assert.equal(storage.entries.get(TASK_PANE_TABS_STORAGE_KEY), persisted);
    assert.equal(all.filter(taskPaneTabVisible).length, 1);

    resetTaskPaneTabsState();
    assert.equal(storage.entries.has(TASK_PANE_TABS_STORAGE_KEY), false, 'reset removes the preference key');
    assert.deepEqual([...taskPaneTabsSnapshot().hiddenIds], []);
    assert.deepEqual([...taskPaneTabOrderSnapshot()], ENTRY_IDS, 'reset restores the default order');
    assert.equal(all.filter(taskPaneTabVisible).length, all.length);
  });
});

test('only hidden ids are persisted; open content and collapsed stay session-only', () => {
  const storage = memoryStorage();
  withLocalStorage(storage, () => {
    setOpenContent('parameters');
    toggleCollapsed();
    assert.equal(taskPaneUiSnapshot().collapsed, true);
    assert.equal(storage.entries.size, 0, 'session presentation writes no storage');

    setTaskPaneTabVisible('diagnostics', false);
    const persisted = JSON.parse(storage.entries.get(TASK_PANE_TABS_STORAGE_KEY));
    assert.deepEqual(persisted, {
      version: 3, hidden: ['diagnostics'], order: ENTRY_IDS, defaultId: null,
    });
    assert.deepEqual(Object.keys(persisted).sort(), ['defaultId', 'hidden', 'order', 'version']);

    setOpenContent('fileinfo');
    toggleCollapsed();
    assert.equal(taskPaneUiSnapshot().collapsed, false);
    assert.deepEqual(JSON.parse(storage.entries.get(TASK_PANE_TABS_STORAGE_KEY)), {
      version: 3,
      hidden: ['diagnostics'],
      order: ENTRY_IDS,
      defaultId: null,
    });
    assert.equal(storage.writes, 1, 'only the tab visibility change wrote the key');
  });
});

test('the pane renders only visible entries and offers Customize from tabs and the drawer title', async () => {
  const component = await readModule(COMPONENT);
  assert.ok(component.includes("import { ContextMenu } from '../../components/ContextMenu.tsx';"));
  assert.ok(component.includes("import { TaskPaneTabsDialog } from './TaskPaneTabsDialog.tsx';"));
  assert.ok(component.includes("from './taskpane-tabs-store.ts'"));
  assert.ok(component.includes('subscribeTaskPaneTabs'));
  assert.match(
    component,
    /useSyncExternalStore\(\s*subscribeTaskPaneTabs,\s*taskPaneTabsSnapshot,\s*taskPaneTabsSnapshot,?\s*\)/,
    'the rail subscribes to the tab visibility store so edits re-render it',
  );
  assert.match(
    component,
    /const railEntries = taskPaneVisibleEntryIds\(tabs\.orderIds, tabs\.hiddenIds, simplified\)\s*\.map\(id => taskPaneEntry\(id\)\);/,
    'the rail maps only the visible entries in the persisted order, filtered by the simplified subset',
  );
  assert.equal(
    (component.match(/onContextMenu=\{openCustomizeMenu\}/g) ?? []).length,
    2,
    'both tab buttons and the drawer title/head open the shared menu',
  );
  assert.ok(component.includes("key: 'mechanical.taskpane.customize'"));
  assert.ok(component.includes("icon: 'settings'"));
  assert.ok(component.includes('command: null'));
  assert.ok(component.includes('event.preventDefault();'));
  assert.ok(component.includes('setMenuAnchor({ x: event.clientX, y: event.clientY });'));
  assert.ok(component.includes('menu={CUSTOMIZE_MENU}'));
  assert.ok(component.includes('anchor={menuAnchor}'));
  assert.match(component, /setMenuAnchor\(null\);\s*setCustomizeOpen\(true\);/, 'running the row opens the dialog');
  assert.ok(component.includes('setCustomizeOpen(false);'), 'opening the menu closes the dialog');
  assert.ok(component.includes('onDismiss={() => setMenuAnchor(null)}'));
  assert.ok(component.includes('createPortal('));
  assert.ok(component.includes('document.body'));
  assert.ok(component.includes('<TaskPaneTabsDialog onClose={() => setCustomizeOpen(false)} />'));

  // The accepted rail/drawer/collapse/toggle behaviours stay in the same
  // component and are not replaced by the customization overlay.
  for (const kept of [
    'aria-expanded={!collapsed}',
    'aria-pressed={pressed}',
    'const onToggleCollapsed = () => toggleCollapsed();',
    "t(collapsed ? 'mechanical.taskpane.expand' : 'mechanical.taskpane.collapse')",
    'const outcome = taskPaneClick(openContent, entry.id);',
    'setOpenContent(outcome.content);',
    'sw-taskpane__drawer',
    "t('layers.close')",
    'onClick={() => setOpenContent(null)}',
  ]) {
    assert.ok(component.includes(kept), `the Task Pane keeps ${kept}`);
  }
  for (const banned of [
    "'cad_command'",
    'invoke(',
    '@tauri-apps',
    'localStorage',
    'sessionStorage',
    'indexedDB',
    'queueCadCommand',
    'fetch(',
  ]) {
    assert.equal(component.includes(banned), false, `the pane must not add ${banned}`);
  }
  assert.doesNotMatch(component, /[\u3400-\u4dbf\u4e00-\u9fff]/, 'the component carries no raw copy');
});

test('the Customize dialog lists all twelve real entries with checked = visible and guards the last one', async () => {
  const dialog = await readModule(DIALOG);
  assert.ok(dialog.includes("import { createPortal } from 'react-dom';"));
  assert.ok(dialog.includes("import { useI18n } from '../../context.ts';"));
  assert.ok(dialog.includes("import { IconButton } from '../../components/primitives.tsx';"));
  assert.ok(
    dialog.includes('const orderedEntries = snapshot.orderIds.map(id => taskPaneEntry(id));'),
    'the dialog lists the real entry table in the persisted order',
  );
  assert.ok(dialog.includes('{orderedEntries.map(entry => {'), 'the dialog renders the ordered rows');
  assert.ok(
    MECHANICAL_TASKPANE_ENTRIES.some(entry => entry.id === 'options' && entry.kind === 'action'),
    'the options action is one of the real entries listed',
  );
  assert.ok(dialog.includes('role="dialog"'));
  assert.ok(dialog.includes('aria-modal="true"'));
  assert.ok(dialog.includes('aria-labelledby="taskpane-customize-title"'));
  assert.ok(dialog.includes("t('mechanical.taskpane.customize_tabs')"));
  assert.ok(dialog.includes("label={t('layers.close')}"), 'the close button uses the shared close label');
  assert.ok(dialog.includes('type="checkbox"'));
  assert.ok(dialog.includes('checked={checked}'));
  assert.ok(dialog.includes('disabled={disabled}'));
  assert.match(dialog, /const checked = !snapshot\.hiddenIds\.has\(entry\.id\);/);
  assert.match(
    dialog,
    /const disabled = checked && visibleCount <= 1;/,
    'the last visible entry checkbox is disabled',
  );
  assert.ok(dialog.includes('setTaskPaneTabVisible(entry.id, event.target.checked)'));
  assert.ok(dialog.includes('t(entry.labelKey)'), 'labels reuse each real entry label key');
  assert.ok(dialog.includes("event.key !== 'Escape'"));
  assert.ok(dialog.includes('event.preventDefault();'));
  assert.ok(dialog.includes('event.stopPropagation();'));
  assert.ok(dialog.includes("window.addEventListener('keydown', onKeyDown, true);"));
  assert.ok(dialog.includes('event.target === event.currentTarget'), 'the backdrop closes on its own press');
  assert.ok(dialog.includes('dialogRef.current?.focus?.({ preventScroll: true });'), 'focus moves into the dialog');
  assert.ok(dialog.includes('previous.focus({ preventScroll: true })'), 'focus returns to the opener');
  assert.ok(dialog.includes('createPortal('));
  assert.ok(dialog.includes('document.body'));
  assert.ok(dialog.includes('subscribeTaskPaneTabs'));
  assert.ok(dialog.includes('useSyncExternalStore'));
  assert.ok(dialog.includes("import './mechanical-taskpane-customize.css';"));
  assert.ok(dialog.includes('setTaskPaneDefault('), 'the default toggle uses the one store transition');
  assert.ok(dialog.includes('const defaultId = snapshot.defaultId;'));
  assert.ok(dialog.includes('aria-pressed={defaultId === entry.id}'));
  assert.ok(dialog.includes("t('mechanical.taskpane.default')"));
  assert.ok(dialog.includes("t('options.pending.unavailable')"));
  assert.ok(dialog.includes("disabled={!isContent}"));
  assert.ok(dialog.includes('setTaskPaneDefault(isDefault ? null : entry.id)'));
  assert.ok(dialog.includes("draggable={false}"));
  assert.ok(dialog.includes('onDragStart={event => {'));
  assert.ok(dialog.includes('event.stopPropagation();'));
  for (const token of [
    'draggable',
    'onDragStart',
    'onDragOver',
    'onDragLeave',
    'onDrop',
    'onDragEnd',
    'event.dataTransfer.effectAllowed = \'move\';',
    'event.dataTransfer.setData(\'text/plain\', entry.id);',
    'event.dataTransfer.dropEffect = \'move\';',
    'event.dataTransfer.getData(\'text/plain\')',
    'moveTaskPaneTab(',
    'is-drop-before',
    'is-drop-after',
    'is-dragging',
    'suppressClickUntil',
    'onClick={event => {',
  ]) {
    assert.ok(dialog.includes(token), `the dialog wires drag reorder: ${token}`);
  }
  for (const banned of [
    "'cad_command'",
    'invoke(',
    '@tauri-apps',
    'localStorage',
    'sessionStorage',
    'indexedDB',
    'queueCadCommand',
    'fetch(',
  ]) {
    assert.equal(dialog.includes(banned), false, `the dialog must not add ${banned}`);
  }
});

test('the dialog stylesheet is mechanical-scoped and leaves the accepted rail/drawer geometry alone', async () => {
  const css = await readModule(CSS);
  const clean = css.replace(/\/\*[\s\S]*?\*\//g, '');
  const parsed = scopedRules(css);
  assert.ok(parsed.length >= 6, `expected the full dialog coverage, got ${parsed.length} rules`);
  for (const { selector } of parsed) {
    for (const part of selector.split(',')) {
      assert.ok(part.trim().startsWith(SCOPE), `unscoped selector: ${part.trim()}`);
      assert.ok(
        part.includes('.sw-taskpane-customize'),
        `not a task pane customize selector: ${part.trim()}`,
      );
    }
  }
  const backdrop = parsed.find(rule => rule.selector === `${SCOPE} .sw-taskpane-customize__backdrop`);
  assert.ok(backdrop, 'the backdrop rule exists');
  assert.ok(backdrop.body.includes('position: fixed;'));
  assert.ok(backdrop.body.includes('inset: 0;'));
  assert.ok(backdrop.body.includes('z-index: 60;'));
  const dialog = parsed.find(rule => rule.selector === `${SCOPE} .sw-taskpane-customize`);
  assert.ok(dialog, 'the dialog card rule exists');
  assert.ok(dialog.body.includes('display: flex;'));
  assert.ok(dialog.body.includes('flex-direction: column;'));
  assert.ok(dialog.body.includes('background: var(--chrome-2);'));
  assert.ok(dialog.body.includes('overflow: hidden;'));
  assert.ok(clean.includes(':focus-visible'), 'focus rings are styled');
  assert.ok(clean.includes('outline: 1px solid var(--focus);'));
  assert.ok(clean.includes('input:disabled'), 'the disabled last-visible checkbox is styled');
  assert.ok(clean.includes('cursor: not-allowed;'));
  assert.ok(clean.includes('cursor: grab;'), 'the draggable rows show a grab cursor');
  assert.ok(clean.includes('cursor: grabbing;'), 'a dragged row shows the grabbing cursor');
  assert.ok(clean.includes('.sw-taskpane-customize__row.is-dragging'), 'the dragged row is styled');
  assert.ok(clean.includes('.sw-taskpane-customize__row.is-drop-before::before'), 'the before-drop indicator exists');
  assert.ok(clean.includes('.sw-taskpane-customize__row.is-drop-after::before'), 'the after-drop indicator exists');
  assert.ok(clean.includes('.sw-taskpane-customize__default'), 'the default toggle is styled');
  assert.ok(clean.includes('.sw-taskpane-customize__default[aria-pressed="true"]'), 'the pressed default is marked');
  assert.ok(clean.includes('.sw-taskpane-customize__default:disabled'), 'the disabled action default is styled');
  assert.equal(clean.includes('.sw-taskpane__drawer'), false, 'the dialog CSS does not touch the drawer geometry');
  assert.equal(clean.includes('.sw-taskpane__button'), false, 'the dialog CSS does not touch the rail buttons');
  assert.equal(clean.includes('.sw-taskpane-dock'), false, 'the dialog CSS does not touch the dock');
  assert.equal(clean.includes('.sw-taskpane__entries'), false, 'the dialog CSS does not touch the entries wrapper');
  assert.equal(clean.includes('@import'), false, 'the stylesheet is self-contained');
  assert.equal(clean.includes('url('), false, 'the stylesheet loads no external asset');

  const rail = await readModule(RAIL_CSS);
  assert.ok(rail.includes('flex: 0 0 26px;'), 'the accepted 26px rail is unchanged');
  assert.ok(rail.includes('width: 26px;'));
  assert.ok(rail.includes('flex: 0 0 350px;'), 'the accepted 350px drawer is unchanged');
  assert.ok(rail.includes('width: 350px;'));
  assert.ok(rail.includes('padding-top: 52px;'), 'the top inset is unchanged');
});

test('both catalogs carry the two new customize labels and the same Task Pane key set', async () => {
  assert.deepEqual(Object.keys(zh).sort(), Object.keys(en).sort());
  assert.equal(zh['mechanical.taskpane.customize'], '自定义…');
  assert.equal(en['mechanical.taskpane.customize'], 'Customize…');
  assert.equal(zh['mechanical.taskpane.customize_tabs'], '自定义任务窗格选项卡');
  assert.equal(en['mechanical.taskpane.customize_tabs'], 'Customize Task Pane Tabs');
  assert.equal(zh['mechanical.taskpane.default'], '默认');
  assert.equal(en['mechanical.taskpane.default'], 'Default');
  for (const catalog of [zh, en]) {
    assert.deepEqual(
      Object.keys(catalog).filter(key => key.startsWith('mechanical.taskpane.')).sort(),
      [
        'mechanical.taskpane.collapse',
        'mechanical.taskpane.custom_properties',
        'mechanical.taskpane.customize',
        'mechanical.taskpane.customize_tabs',
        'mechanical.taskpane.default',
        'mechanical.taskpane.dock',
        'mechanical.taskpane.expand', 'mechanical.taskpane.file_explorer', 'mechanical.taskpane.file_explorer_prompt',
        'mechanical.taskpane.label',
        'mechanical.taskpane.pending.design_library',
        'mechanical.taskpane.pending.experience',
        'mechanical.taskpane.pending.unavailable',
        'mechanical.taskpane.pin',
        'mechanical.taskpane.recent',
        'mechanical.taskpane.recent_clear_filters', 'mechanical.taskpane.recent_clear_search',
        'mechanical.taskpane.recent_pinned_empty',
        'mechanical.taskpane.recent_pinned_only',
        'mechanical.taskpane.recent_refresh',
        'mechanical.taskpane.resize',
        'mechanical.taskpane.resources',
        'mechanical.taskpane.unpin',
      ],
      'the resize label joins the existing Task Pane keys alongside the default label',
    );
  }
  for (const entry of MECHANICAL_TASKPANE_ENTRIES) {
    assert.equal(typeof zh[entry.labelKey], 'string', `zh-CN is missing ${entry.labelKey}`);
    assert.equal(typeof en[entry.labelKey], 'string', `en is missing ${entry.labelKey}`);
  }
  assert.equal(typeof zh['layers.close'], 'string');
  assert.equal(typeof en['layers.close'], 'string');
});

test('the changed modules and this suite stay within the file-size gate', async () => {
  const files = [
    [STORE, await readModule(STORE)],
    [COMPONENT, await readModule(COMPONENT)],
    [DIALOG, await readModule(DIALOG)],
    [CSS, await readModule(CSS)],
    ['test/mechanical-taskpane-customize.test.ts', await readFile(new URL(import.meta.url), 'utf8')],
  ];
  for (const [label, text] of files) {
    const lines = physicalLines(text);
    assert.ok(lines > 0 && lines <= 1000, `${label} has ${lines} lines`);
  }
});
