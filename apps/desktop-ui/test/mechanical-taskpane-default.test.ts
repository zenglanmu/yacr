// Mechanical Task Pane default tab: the v3 preference schema
// `{version, hidden, order, defaultId}` with safe hydration/fallbacks, the
// content-only default selector and setter, hiding the default clears it, the
// Customize dialog's pressed/disabled default toggle, and the one-shot mount /
// collapsed→expanded auto-open that never reopens after the user closes the
// drawer. The store/model are imported and executed; component/dialog/stylesheet
// contracts read the shipped source.
import test, { afterEach, beforeEach } from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { readCatalog, readModule } from './helpers.ts';
import { MECHANICAL_TASKPANE_ENTRIES } from '../src/domains/mechanical/taskpane.ts';
import { taskPaneDefaultOpenContent } from '../src/domains/mechanical/taskpane.ts';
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
  taskPaneTabsSnapshot,
} from '../src/domains/mechanical/taskpane-tabs-store.ts';
import {
  resetTaskPaneUiState,
  setOpenContent,
  taskPaneUiSnapshot,
} from '../src/domains/mechanical/taskpane-ui-store.ts';

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');

const STORE = 'domains/mechanical/taskpane-tabs-store.ts';
const COMPONENT = 'domains/mechanical/MechanicalTaskPane.tsx';
const DIALOG = 'domains/mechanical/TaskPaneTabsDialog.tsx';
const CSS = 'domains/mechanical/mechanical-taskpane-customize.css';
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

function hydrateWith(raw) {
  const storage = memoryStorage({ [TASK_PANE_TABS_STORAGE_KEY]: raw });
  withLocalStorage(storage, () => {
    assert.doesNotThrow(() => hydrateTaskPaneTabs(), raw);
  });
  return storage;
}

test('the default is a real content id or null and publishes immutably', () => {
  assert.equal(TASK_PANE_TABS_STORAGE_VERSION, 3);
  assert.equal(taskPaneDefaultIdSnapshot(), null);
  assert.equal(taskPaneDefaultContent(), null);

  let calls = 0;
  const unsubscribe = subscribeTaskPaneTabs(() => { calls += 1; });
  assert.equal(setTaskPaneDefault('diagnostics'), true);
  assert.equal(calls, 1, 'one publication for a real default change');
  const before = taskPaneTabsSnapshot();
  assert.equal(before.defaultId, 'diagnostics');
  assert.equal(taskPaneDefaultIdSnapshot(), 'diagnostics');
  assert.equal(taskPaneDefaultContent(), 'diagnostics');
  assert.equal(Object.isFrozen(before), true);
  assert.equal(setTaskPaneDefault('diagnostics'), false, 'the same default is a no-op');
  assert.equal(calls, 1);

  assert.equal(setTaskPaneDefault('options'), true, 'the action entry normalizes to null');
  assert.equal(taskPaneDefaultIdSnapshot(), null);
  assert.equal(before.defaultId, 'diagnostics', 'the previous snapshot is not mutated');
  assert.equal(calls, 2);
  assert.equal(setTaskPaneDefault(null), false, 'clearing an empty default is a no-op');
  assert.equal(setTaskPaneDefault('not_an_entry'), false, 'an unknown id normalizes to null');

  assert.equal(setTaskPaneDefault('parameters'), true);
  assert.equal(setTaskPaneDefault('not_an_entry'), true, 'an unknown id clears a real default');
  assert.equal(taskPaneDefaultIdSnapshot(), null);
  assert.equal(setTaskPaneDefault('view_palette'), true);
  assert.equal(setTaskPaneDefault(null), true);
  assert.equal(taskPaneDefaultIdSnapshot(), null);
  assert.equal(taskPaneDefaultContent(), null);
  unsubscribe();
});

test('hiding the default content clears the default and closes the open drawer', () => {
  setTaskPaneDefault('view_palette');
  setOpenContent('view_palette');
  assert.equal(taskPaneDefaultContent(), 'view_palette');
  let calls = 0;
  const unsubscribe = subscribeTaskPaneTabs(() => { calls += 1; });
  assert.equal(setTaskPaneTabVisible('view_palette', false), true);
  assert.equal(calls, 1);
  assert.equal(taskPaneDefaultIdSnapshot(), null, 'hiding the default clears the preference');
  assert.equal(taskPaneDefaultContent(), null);
  assert.equal(taskPaneUiSnapshot().openContent, null, 'the open default drawer closes');

  // Hiding a different content keeps the default; hiding the open non-default
  // content still only closes that drawer.
  setTaskPaneTabVisible('view_palette', true);
  setTaskPaneDefault('parameters');
  setOpenContent('fileinfo');
  assert.equal(setTaskPaneTabVisible('fileinfo', false), true);
  assert.equal(taskPaneDefaultIdSnapshot(), 'parameters', 'hiding another content keeps the default');
  assert.equal(taskPaneUiSnapshot().openContent, null);
  assert.equal(setTaskPaneTabVisible('parameters', false), true);
  assert.equal(taskPaneDefaultIdSnapshot(), null);
  assert.equal(taskPaneDefaultContent(), null);
  unsubscribe();

  setTaskPaneTabVisible('parameters', true);
  assert.equal(setTaskPaneDefault('parameters'), true);
  assert.equal(setTaskPaneDefault(null), true);
  assert.equal(taskPaneDefaultContent(), null, 'a cleared default never resolves');
});

test('a hidden content can be marked but the visible selector returns null until shown', () => {
  assert.equal(setTaskPaneTabVisible('view_palette', false), true);
  assert.equal(setTaskPaneDefault('view_palette'), true);
  assert.equal(taskPaneDefaultIdSnapshot(), 'view_palette');
  assert.equal(taskPaneDefaultContent(), null, 'a hidden default does not open');
  assert.equal(setTaskPaneTabVisible('view_palette', true), true);
  assert.equal(taskPaneDefaultContent(), 'view_palette', 'showing it again resolves the stored default');
});

test('v3 persists hidden, order and default and a restart restores all three', () => {
  const storage = memoryStorage();
  withLocalStorage(storage, () => {
    assert.equal(setTaskPaneDefault('parameters'), true);
    assert.equal(storage.writes, 1);
    assert.deepEqual(JSON.parse(storage.entries.get(TASK_PANE_TABS_STORAGE_KEY)), {
      version: 3, hidden: [], order: ENTRY_IDS, defaultId: 'parameters',
    });
    assert.deepEqual(
      Object.keys(JSON.parse(storage.entries.get(TASK_PANE_TABS_STORAGE_KEY))),
      ['version', 'hidden', 'order', 'defaultId'],
    );
    assert.equal(setTaskPaneTabVisible('diagnostics', false), true);
    assert.equal(moveTaskPaneTab('diagnostics', 'view_palette'), true);
    const order = [
      'resources', 'file_explorer', 'diagnostics', 'view_palette', 'appearance', 'custom_properties',
      'properties', 'parameters', 'fileinfo', 'recent', 'options', 'action_recorder',
    ];
    assert.deepEqual(JSON.parse(storage.entries.get(TASK_PANE_TABS_STORAGE_KEY)), {
      version: 3, hidden: ['diagnostics'], order, defaultId: 'parameters',
    });
    assert.equal(storage.writes, 3);
    assert.equal(taskPaneDefaultIdSnapshot(), 'parameters', 'visibility and order changes keep the default');

    const persisted = storage.entries.get(TASK_PANE_TABS_STORAGE_KEY);
    resetTaskPaneTabsState();
    assert.equal(storage.entries.has(TASK_PANE_TABS_STORAGE_KEY), false);
    assert.equal(taskPaneDefaultIdSnapshot(), null);
    storage.entries.set(TASK_PANE_TABS_STORAGE_KEY, persisted);
    hydrateTaskPaneTabs();
    assert.deepEqual([...taskPaneTabsSnapshot().hiddenIds], ['diagnostics']);
    assert.deepEqual([...taskPaneTabOrderSnapshot()], order);
    assert.equal(taskPaneDefaultIdSnapshot(), 'parameters');
    assert.equal(taskPaneDefaultContent(), 'parameters');
    assert.equal(storage.entries.size, 1, 'only the existing tab key is ever written');
  });
});

test('hiding the default clears it in the persisted v3 payload and reset clears the key', () => {
  const storage = memoryStorage();
  withLocalStorage(storage, () => {
    setTaskPaneDefault('fileinfo');
    assert.equal(setTaskPaneTabVisible('fileinfo', false), true);
    assert.deepEqual(JSON.parse(storage.entries.get(TASK_PANE_TABS_STORAGE_KEY)), {
      version: 3, hidden: ['fileinfo'], order: ENTRY_IDS, defaultId: null,
    });
    resetTaskPaneTabsState();
    assert.equal(storage.entries.has(TASK_PANE_TABS_STORAGE_KEY), false);
    assert.equal(taskPaneDefaultIdSnapshot(), null);
    assert.equal(taskPaneDefaultContent(), null);
  });
});

test('version 1 and version 2 payloads keep hidden/order compatibility and have no default', () => {
  hydrateWith(JSON.stringify({ version: 1, hidden: ['parameters'], defaultId: 'fileinfo' }));
  assert.deepEqual([...taskPaneTabsSnapshot().hiddenIds], ['parameters']);
  assert.deepEqual([...taskPaneTabOrderSnapshot()], ENTRY_IDS);
  assert.equal(taskPaneDefaultIdSnapshot(), null, 'v1 has no defaultId');

  resetTaskPaneTabsState();
  hydrateWith(JSON.stringify({
    version: 2, hidden: ['view_palette'], order: CUSTOM_ORDER, defaultId: 'parameters',
  }));
  assert.deepEqual([...taskPaneTabsSnapshot().hiddenIds], ['view_palette']);
  assert.deepEqual([...taskPaneTabOrderSnapshot()], CUSTOM_ORDER);
  assert.equal(taskPaneDefaultIdSnapshot(), null, 'v2 ignores a stray defaultId');
  assert.equal(taskPaneDefaultContent(), null);
});

test('v3 defaultId accepts only real content entries; action, unknown and invalid values become null', () => {
  for (const defaultId of ['options', 'not_an_entry', 7, true, {}, [], null]) {
    resetTaskPaneTabsState();
    hydrateWith(JSON.stringify({
      version: 3, hidden: ['diagnostics'], order: CUSTOM_ORDER, defaultId,
    }));
    assert.equal(taskPaneDefaultIdSnapshot(), null, `defaultId ${JSON.stringify(defaultId)} becomes null`);
    assert.equal(taskPaneDefaultContent(), null);
    assert.deepEqual([...taskPaneTabsSnapshot().hiddenIds], ['diagnostics'], 'hidden survives a bad default');
    assert.deepEqual([...taskPaneTabOrderSnapshot()], CUSTOM_ORDER, 'order survives a bad default');
  }

  resetTaskPaneTabsState();
  hydrateWith(JSON.stringify({
    version: 3, hidden: [], order: CUSTOM_ORDER, defaultId: 'parameters',
  }));
  assert.equal(taskPaneDefaultIdSnapshot(), 'parameters', 'a real content id is kept');
  assert.equal(taskPaneDefaultContent(), 'parameters');
});

test('v3 rehydrates a hidden default as stored but the visible selector is null', () => {
  hydrateWith(JSON.stringify({
    version: 3, hidden: ['view_palette'], order: CUSTOM_ORDER, defaultId: 'view_palette',
  }));
  assert.equal(taskPaneDefaultIdSnapshot(), 'view_palette');
  assert.equal(taskPaneDefaultContent(), null);
});

test('v3 bad order and all-hidden fallbacks keep or clear fields without throwing', () => {
  hydrateWith(JSON.stringify({
    version: 3, hidden: ['diagnostics'], order: ['bad'], defaultId: 'view_palette',
  }));
  assert.deepEqual([...taskPaneTabsSnapshot().hiddenIds], ['diagnostics']);
  assert.deepEqual([...taskPaneTabOrderSnapshot()], ENTRY_IDS, 'bad order falls back');
  assert.equal(taskPaneDefaultIdSnapshot(), 'view_palette', 'the valid default survives the order fallback');

  resetTaskPaneTabsState();
  const all = MECHANICAL_TASKPANE_ENTRIES.map(entry => entry.id);
  hydrateWith(JSON.stringify({
    version: 3, hidden: all, order: CUSTOM_ORDER, defaultId: 'parameters',
  }));
  assert.deepEqual([...taskPaneTabsSnapshot().hiddenIds], [], 'all-hidden falls back to all visible');
  assert.deepEqual([...taskPaneTabOrderSnapshot()], CUSTOM_ORDER);
  assert.equal(taskPaneDefaultIdSnapshot(), 'parameters');
  assert.equal(taskPaneDefaultContent(), 'parameters');

  resetTaskPaneTabsState();
  hydrateWith(JSON.stringify({ version: 3, hidden: ['diagnostics'] }));
  assert.equal(taskPaneDefaultIdSnapshot(), null, 'a missing defaultId is null');
  assert.deepEqual([...taskPaneTabsSnapshot().hiddenIds], ['diagnostics']);
});

test('bad JSON, wrong versions, wrong shapes and blocked storage fall back without throwing', () => {
  for (const raw of [
    '',
    '{',
    'null',
    '[]',
    '{"version":3,"hidden":"diagnostics"}',
    '{"version":4,"hidden":["diagnostics"],"defaultId":"parameters"}',
    '{"hidden":["diagnostics"],"defaultId":"parameters"}',
  ]) {
    resetTaskPaneTabsState();
    hydrateWith(raw);
    assert.deepEqual([...taskPaneTabsSnapshot().hiddenIds], [], raw);
    assert.equal(taskPaneDefaultIdSnapshot(), null, raw);
    assert.equal(taskPaneDefaultContent(), null, raw);
  }

  resetTaskPaneTabsState();
  hydrateWith('{"version":3,"hidden":[1,null,false,{}],"defaultId":"parameters"}');
  assert.deepEqual([...taskPaneTabsSnapshot().hiddenIds], [], 'invalid hidden entries are dropped');
  assert.equal(taskPaneDefaultIdSnapshot(), 'parameters', 'a valid default survives an empty hidden set');

  const throwing = {
    getItem() { throw new Error('denied'); },
    setItem() { throw new Error('denied'); },
    removeItem() { throw new Error('denied'); },
  };
  withLocalStorage(throwing, () => {
    assert.doesNotThrow(() => hydrateTaskPaneTabs());
    assert.equal(setTaskPaneDefault('parameters'), true, 'the in-memory default still works');
    assert.equal(taskPaneDefaultIdSnapshot(), 'parameters');
    assert.doesNotThrow(() => resetTaskPaneTabsState());
    assert.equal(taskPaneDefaultIdSnapshot(), null);
  });
});

test('the dialog renders a real default button only enabled for content entries', async () => {
  const dialog = await readModule(DIALOG);
  assert.ok(dialog.includes('setTaskPaneDefault('), 'the default toggle uses the store transition');
  assert.ok(dialog.includes('const defaultId = snapshot.defaultId;'));
  assert.ok(dialog.includes('const isContent = entry.kind === \'content\';'));
  assert.ok(dialog.includes('const isDefault = defaultId === entry.id;'));
  assert.ok(dialog.includes('aria-pressed={defaultId === entry.id}'));
  assert.ok(dialog.includes('disabled={!isContent}'), 'only content entries enable the default button');
  assert.ok(dialog.includes("t('mechanical.taskpane.default')"));
  assert.ok(dialog.includes("t('options.pending.unavailable')"), 'the action row explains why it is disabled');
  assert.ok(dialog.includes('setTaskPaneDefault(isDefault ? null : entry.id)'), 'pressing the pressed default clears it');
  assert.ok(dialog.includes('className="sw-taskpane-customize__default"'));
  assert.ok(dialog.includes('draggable={false}'));
  assert.ok(dialog.includes('if (blockRowDrag.current) {'), 'the default button press blocks the row drag');
  assert.ok(dialog.includes('onPointerDown={() => { blockRowDrag.current = true; }}'));
  assert.ok(dialog.includes('event.preventDefault();'));
  assert.ok(dialog.includes('event.stopPropagation();'));
  assert.ok(dialog.includes('if (Date.now() < suppressClickUntil.current) return;'));
  assert.ok(dialog.includes('type="button"'), 'the default control is a real button');
  assert.ok(dialog.includes('role="dialog"'));
  assert.ok(dialog.includes('aria-modal="true"'));
  for (const token of [
    'setTaskPaneTabVisible(entry.id, event.target.checked)',
    'moveTaskPaneTab(',
    'onDragStart={event => {',
    'onDragOver={event => {',
    'onDrop={event => {',
    "event.key !== 'Escape'",
    'createPortal(',
  ]) {
    assert.ok(dialog.includes(token), `the dialog keeps ${token}`);
  }
  for (const banned of ["'cad_command'", 'invoke(', '@tauri-apps', 'localStorage', 'sessionStorage', 'indexedDB', 'queueCadCommand', 'fetch(']) {
    assert.equal(dialog.includes(banned), false, `the dialog must not add ${banned}`);
  }
});

test('the default button styles are mechanical-scoped and mark pressed/disabled states', async () => {
  const css = await readModule(CSS);
  const clean = css.replace(/\/\*[\s\S]*?\*\//g, '');
  assert.ok(clean.includes(`${SCOPE} .sw-taskpane-customize__default`));
  assert.ok(clean.includes(`${SCOPE} .sw-taskpane-customize__default[aria-pressed="true"]`));
  assert.ok(clean.includes(`${SCOPE} .sw-taskpane-customize__default:disabled`));
  assert.ok(clean.includes(`${SCOPE} .sw-taskpane-customize__default:focus-visible`));
  assert.ok(clean.includes('cursor: not-allowed;'));
  for (const chunk of clean.split('}')) {
    const open = chunk.indexOf('{');
    if (open === -1) continue;
    const selector = chunk.slice(0, open).trim();
    if (!selector.includes('.sw-taskpane-customize__default')) continue;
    for (const part of selector.split(',')) {
      assert.ok(part.trim().startsWith(SCOPE), `unscoped default selector: ${part.trim()}`);
      assert.ok(part.includes('.sw-taskpane-customize'), `default selector is not dialog-scoped: ${part.trim()}`);
    }
  }
});

test('the default opens once on mount/expand and never after the user closes the drawer', () => {
  const base = {
    openContent: null,
    defaultContent: 'parameters',
    collapsed: false,
    firstVisible: false,
    expandedFromCollapsed: false,
  };
  assert.equal(taskPaneDefaultOpenContent({ ...base, firstVisible: true }), 'parameters');
  assert.equal(taskPaneDefaultOpenContent({ ...base, expandedFromCollapsed: true }), 'parameters');
  assert.equal(taskPaneDefaultOpenContent(base), null, 'an ordinary later render does not reopen');
  assert.equal(taskPaneDefaultOpenContent({ ...base, firstVisible: true, collapsed: true }), null, 'a collapsed mount waits for expand');
  assert.equal(taskPaneDefaultOpenContent({ ...base, expandedFromCollapsed: true, collapsed: true }), null);
  assert.equal(taskPaneDefaultOpenContent({ ...base, firstVisible: true, openContent: 'fileinfo' }), null);
  assert.equal(taskPaneDefaultOpenContent({ ...base, expandedFromCollapsed: true, openContent: 'fileinfo' }), null);
  assert.equal(taskPaneDefaultOpenContent({ ...base, firstVisible: true, defaultContent: null }), null);
  assert.equal(taskPaneDefaultOpenContent({ ...base, expandedFromCollapsed: true, defaultContent: null }), null);

  setTaskPaneDefault('parameters');
  setOpenContent(taskPaneDefaultOpenContent({
    ...base,
    defaultContent: taskPaneDefaultContent(),
    firstVisible: true,
  }));
  assert.equal(taskPaneUiSnapshot().openContent, 'parameters', 'the mount opener uses the existing session store');
  setOpenContent(null);
  assert.equal(taskPaneDefaultOpenContent({
    ...base,
    defaultContent: taskPaneDefaultContent(),
    collapsed: false,
    firstVisible: false,
    expandedFromCollapsed: false,
  }), null, 'closing the drawer settles without reopening');
  assert.equal(taskPaneUiSnapshot().openContent, null);

  setTaskPaneTabVisible('parameters', false);
  assert.equal(taskPaneDefaultContent(), null, 'a hidden default has no content to open');
  assert.equal(taskPaneDefaultIdSnapshot(), null, 'hiding the default clears it');
  assert.equal(taskPaneDefaultOpenContent({
    ...base,
    defaultContent: taskPaneDefaultContent(),
    firstVisible: true,
  }), null);

  setTaskPaneTabVisible('parameters', true);
  assert.equal(setTaskPaneDefault('parameters'), true);
  assert.equal(setTaskPaneDefault(null), true);
  assert.equal(taskPaneDefaultOpenContent({
    ...base,
    defaultContent: taskPaneDefaultContent(),
    firstVisible: true,
  }), null, 'a cleared default does not open');
});

test('the pane wires the one-shot default opener into the existing session store', async () => {
  const component = await readModule(COMPONENT);
  assert.ok(component.includes('taskPaneDefaultOpenContent'));
  assert.ok(component.includes('taskPaneDefaultContent'));
  for (const token of [
    'const wasVisible = useRef(false);',
    'const previousCollapsed = useRef(collapsed);',
    'const defaultOpenSettled = useRef(false);',
    'const becameVisible = !wasVisible.current;',
    'const expandedFromCollapsed = !becameVisible',
    'const firstVisible = becameVisible && !defaultOpenSettled.current;',
    'if (becameVisible) defaultOpenSettled.current = true;',
    'defaultContent: taskPaneContentInMode(taskPaneDefaultContent(), simplified),',
    'collapsed,',
    'firstVisible,',
    'expandedFromCollapsed,',
    'const next = taskPaneDefaultOpenContent({',
    'if (next !== null) setOpenContent(next);',
    '}, [visible, collapsed, openContent, tabs, simplified]);',
  ]) {
    assert.ok(component.includes(token), `the pane default opener contains ${token}`);
  }
  for (const kept of [
    'aria-expanded={!collapsed}',
    'aria-pressed={pressed}',
    'const onToggleCollapsed = () => toggleCollapsed();',
    'const outcome = taskPaneClick(openContent, entry.id);',
    'setOpenContent(outcome.content);',
    'sw-taskpane__drawer',
    "t('layers.close')",
    'onContextMenu={openCustomizeMenu}',
  ]) {
    assert.ok(component.includes(kept), `the Task Pane keeps ${kept}`);
  }
  for (const banned of ["'cad_command'", 'invoke(', '@tauri-apps', 'queueCadCommand', 'fetch(']) {
    assert.equal(component.includes(banned), false, `the pane must not add ${banned}`);
  }
  // The default path is a store transition only: the component never reads or
  // writes browser storage; the tab store owns the one existing key.
  assert.equal(component.includes('TASK_PANE_TABS_STORAGE_KEY'), false);
  assert.equal(component.includes('localStorage'), false);
  const store = await readModule(STORE);
  assert.equal(store.includes("'yacr.mechanical.taskPaneTabs'"), true);
  assert.equal(store.includes('sessionStorage'), false);
  assert.equal(store.includes('cad_command'), false);
  assert.equal(store.includes('invoke('), false);
});

test('the default and resize labels sit in the Task Pane i18n key set and the catalogs match', () => {
  assert.deepEqual(Object.keys(zh).sort(), Object.keys(en).sort());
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
        'mechanical.taskpane.expand',
        'mechanical.taskpane.file_explorer', 'mechanical.taskpane.file_explorer_prompt',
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
});

test('the changed modules, dialog, stylesheet and this suite stay within the file-size gate', async () => {
  const files = [
    [STORE, await readModule(STORE)],
    [COMPONENT, await readModule(COMPONENT)],
    [DIALOG, await readModule(DIALOG)],
    [CSS, await readModule(CSS)],
    ['test/mechanical-taskpane-default.test.ts', await readFile(new URL(import.meta.url), 'utf8')],
  ];
  for (const [label, text] of files) {
    const lines = physicalLines(text);
    assert.ok(lines > 0 && lines <= 1000, `${label} has ${lines} lines`);
  }
});
