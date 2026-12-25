// Mechanical Task Pane floating mode: the session float store (default docked
// at 0,0, set/toggle/dock/position/reset, immutable snapshots, no storage),
// the pure drag threshold and viewport clamp (threshold 5px, pointer delta
// anchored at the dock/title origin, viewport edges and title-row visibility),
// and the component/stylesheet contracts: title-bar pointer capture drag
// (threshold before detaching), floating title-bar move, dock button with the
// new `mechanical.taskpane.dock` label, double-click toggle, inline left/top +
// `is-floating` class on the dock root, docked default geometry preserved,
// hidden/unmount reset, no new command/IPC/storage, scoped CSS and bilingual
// catalogs. The pure modules/store are imported and executed; component and
// stylesheet contracts read the shipped source.
import test, { afterEach, beforeEach } from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { readCatalog, readModule } from './helpers.ts';
import {
  TASK_PANE_DRAG_THRESHOLD,
  TASK_PANE_FLOAT_EDGE,
  TASK_PANE_FLOAT_MIN_VISIBLE,
  TASK_PANE_FLOAT_WIDTH_DEFAULT,
  clampTaskPaneFloatPosition,
  dragTaskPaneFloatPosition,
  taskPaneDragExceeded,
} from '../src/domains/mechanical/taskpane-float.ts';
import {
  TASK_PANE_FLOAT_STORAGE_KEY,
  TASK_PANE_FLOAT_STORAGE_VERSION,
  dockTaskPane,
  hydrateTaskPaneFloat,
  resetTaskPaneFloatState,
  setTaskPaneFloatPosition,
  setTaskPaneFloating,
  subscribeTaskPaneFloat,
  taskPaneFloatSnapshot,
  toggleTaskPaneFloating,
} from '../src/domains/mechanical/taskpane-float-store.ts';
import {
  resetTaskPaneUiState,
  setOpenContent,
} from '../src/domains/mechanical/taskpane-ui-store.ts';

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');

const FLOAT = 'domains/mechanical/taskpane-float.ts';
const STORE = 'domains/mechanical/taskpane-float-store.ts';
const COMPONENT = 'domains/mechanical/MechanicalTaskPane.tsx';
const CSS = 'domains/mechanical/mechanical-taskpane.css';
const SCOPE = ':root[data-domain="mechanical"]';
const FLOATING_SELECTOR = `${SCOPE} .sw-taskpane-dock.is-floating`;

beforeEach(() => {
  resetTaskPaneFloatState();
  resetTaskPaneUiState();
});
afterEach(() => {
  resetTaskPaneFloatState();
  resetTaskPaneUiState();
});

function physicalLines(text) {
  return text.endsWith('\n') ? text.slice(0, -1).split('\n').length : text.split('\n').length;
}

function stripComments(source) {
  return source
    .replace(/\/\*[\s\S]*?\*\//g, '')
    .replace(/(^|[^:])\/\/[^\n]*/g, '$1');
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

function blockFor(css, selector) {
  const found = scopedRules(css).find(rule => rule.selector === selector);
  assert.ok(found, `missing rule: ${selector}`);
  return found.body;
}

function between(source, start, end) {
  const from = source.indexOf(start);
  assert.ok(from >= 0, `missing ${start}`);
  const to = source.indexOf(end, from + start.length);
  assert.ok(to > from, `missing ${end} after ${start}`);
  return source.slice(from, to);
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
  const storage = memoryStorage({ [TASK_PANE_FLOAT_STORAGE_KEY]: raw });
  withLocalStorage(storage, () => {
    assert.doesNotThrow(() => hydrateTaskPaneFloat(), raw);
  });
  return storage;
}

test('the float constants describe the 5px drag threshold and floating window bounds', () => {
  assert.equal(TASK_PANE_DRAG_THRESHOLD, 5);
  assert.equal(TASK_PANE_FLOAT_EDGE, 8);
  assert.equal(TASK_PANE_FLOAT_MIN_VISIBLE, 48);
  assert.equal(TASK_PANE_FLOAT_WIDTH_DEFAULT, 381);
});

test('the drag threshold waits until the pointer moves 5px and ignores non-finite samples', () => {
  assert.equal(taskPaneDragExceeded(100, 100, 100, 100), false);
  assert.equal(taskPaneDragExceeded(100, 100, 104, 100), false, '4px stays a click');
  assert.equal(taskPaneDragExceeded(100, 100, 103, 104), true, 'a 3-4-5 diagonal is 5px');
  assert.equal(taskPaneDragExceeded(100, 100, 105, 100), true, '5px starts the float drag');
  for (const [sx, sy, cx, cy] of [
    [Number.NaN, 0, 10, 10],
    [0, Number.POSITIVE_INFINITY, 10, 10],
    [0, 0, Number.NEGATIVE_INFINITY, 10],
    [0, 0, 10, Number.NaN],
  ]) {
    assert.equal(taskPaneDragExceeded(sx, sy, cx, cy), false, 'non-finite coordinates are never a drag');
  }
});

test('clampTaskPaneFloatPosition keeps the pane inside the viewport and the title row reachable', () => {
  const viewport = { width: 1024, height: 768 };
  assert.deepEqual(clampTaskPaneFloatPosition({ x: -100, y: -100 }, viewport, 381, 400), {
    x: 8,
    y: 8,
  });
  assert.deepEqual(clampTaskPaneFloatPosition({ x: 9999, y: 9999 }, viewport, 381, 400), {
    x: 635,
    y: 360,
  }, 'x max = 1024 - 381 - 8 and y max = 768 - 400 - 8');
  assert.deepEqual(clampTaskPaneFloatPosition({ x: 100.4, y: 200.6 }, viewport, 381, 400), {
    x: 100,
    y: 201,
  }, 'positions round to whole CSS pixels');
  assert.deepEqual(clampTaskPaneFloatPosition({ x: 10, y: 9999 }, viewport, 381, 0), {
    x: 10,
    y: 712,
  }, 'unknown height keeps the 48px title row visible');
  assert.deepEqual(clampTaskPaneFloatPosition({ x: 10, y: 500 }, viewport, 381, 1000), {
    x: 10,
    y: 8,
  }, 'a pane taller than the viewport clamps to the top edge');
  assert.deepEqual(
    clampTaskPaneFloatPosition({ x: 50, y: 60 }, { width: 300, height: 400 }, 381, 0),
    { x: 8, y: 60 },
    'a narrow viewport clamps the pane width before the left edge',
  );
  assert.deepEqual(
    clampTaskPaneFloatPosition({ x: 50, y: 9999 }, { width: 300, height: 400 }, 381, 0),
    { x: 8, y: 344 },
    'the narrow viewport still keeps the title row reachable',
  );
  assert.deepEqual(
    clampTaskPaneFloatPosition({ x: 50, y: 60 }, { width: 0, height: 0 }, 381, 0),
    { x: 0, y: 0 },
    'a missing viewport falls back to the origin',
  );
  assert.deepEqual(
    clampTaskPaneFloatPosition({ x: Number.NaN, y: Number.POSITIVE_INFINITY }, viewport, 381, 400),
    { x: 8, y: 8 },
    'non-finite positions fall back to the edge',
  );
  assert.equal(
    Object.isFrozen(clampTaskPaneFloatPosition({ x: 100, y: 100 }, viewport, 381, 400)),
    true,
    'the returned point is frozen',
  );
  assert.deepEqual(
    clampTaskPaneFloatPosition({ x: 100, y: 100 }, viewport, Number.NaN, 0),
    { x: 100, y: 100 },
    'an invalid width falls back to the nominal floating width',
  );
});

test('dragTaskPaneFloatPosition follows the pointer delta from the dock origin and clamps it', () => {
  const viewport = { width: 1024, height: 768 };
  const origin = { x: 600, y: 100 };
  const start = { x: 700, y: 200 };
  assert.deepEqual(
    dragTaskPaneFloatPosition(origin, start, { x: 720, y: 230 }, viewport, 381, 400),
    { x: 620, y: 130 },
    'the floating pane moves by the pointer delta, not the absolute pointer',
  );
  assert.deepEqual(
    dragTaskPaneFloatPosition(origin, start, { x: 900, y: 900 }, viewport, 381, 400),
    { x: 635, y: 360 },
    'a drag past the viewport edge clamps',
  );
  assert.deepEqual(
    dragTaskPaneFloatPosition(origin, start, { x: Number.NaN, y: 230 }, viewport, 381, 400),
    { x: 600, y: 100 },
    'a bad pointer sample keeps the origin position',
  );
  assert.deepEqual(
    clampTaskPaneFloatPosition(
      { x: 620, y: 130 },
      viewport,
      381,
      400,
    ),
    { x: 620, y: 130 },
  );
});

test('the float store defaults to the docked snapshot and publishes frozen snapshots immutably', () => {
  const snapshot = taskPaneFloatSnapshot();
  assert.deepEqual(snapshot, { floating: false, x: 0, y: 0 });
  assert.equal(Object.isFrozen(snapshot), true);
  assert.equal(taskPaneFloatSnapshot(), snapshot, 'an unchanged store returns the same snapshot object');
  const before = snapshot;

  let calls = 0;
  const unsubscribe = subscribeTaskPaneFloat(() => { calls += 1; });
  assert.equal(setTaskPaneFloating(true), true);
  assert.equal(calls, 1);
  assert.deepEqual(taskPaneFloatSnapshot(), { floating: true, x: 0, y: 0 });
  assert.equal(before.floating, false, 'the previous snapshot is not mutated');
  assert.notEqual(taskPaneFloatSnapshot(), before, 'a change publishes a fresh snapshot');
  assert.equal(Object.isFrozen(taskPaneFloatSnapshot()), true);

  assert.equal(setTaskPaneFloating(true), false, 'the same flag is a no-op');
  assert.equal(calls, 1);
  assert.equal(setTaskPaneFloatPosition(120.4, 80.6), true);
  assert.equal(calls, 2);
  assert.deepEqual(taskPaneFloatSnapshot(), { floating: true, x: 120, y: 81 });
  assert.equal(setTaskPaneFloatPosition(120, 81), false, 'the same rounded position is a no-op');
  assert.equal(calls, 2);
  assert.equal(setTaskPaneFloatPosition(Number.NaN, 10), false, 'a bad coordinate is ignored');
  assert.equal(setTaskPaneFloatPosition(10, Number.POSITIVE_INFINITY), false);
  assert.deepEqual(taskPaneFloatSnapshot(), { floating: true, x: 120, y: 81 });

  unsubscribe();
  setTaskPaneFloatPosition(130, 90);
  assert.equal(calls, 2, 'an unsubscribed listener is not called');
  assert.equal(taskPaneFloatSnapshot().x, 130, 'state still changes after unsubscribe');
});

test('toggle, dock and setFloating transition through the default docked snapshot', () => {
  assert.equal(toggleTaskPaneFloating(), true);
  assert.equal(taskPaneFloatSnapshot().floating, true);
  assert.equal(setTaskPaneFloatPosition(200, 300), true);
  assert.equal(toggleTaskPaneFloating(), true);
  assert.deepEqual(taskPaneFloatSnapshot(), { floating: false, x: 0, y: 0 }, 'docking clears the position');
  assert.equal(dockTaskPane(), false, 'docking an already docked pane is a no-op');
  assert.equal(setTaskPaneFloating(false), false);
  assert.equal(setTaskPaneFloating(1), false, 'only a boolean floating flag is accepted');

  assert.equal(setTaskPaneFloating(true), true);
  assert.equal(setTaskPaneFloatPosition(50, 60), true);
  assert.equal(dockTaskPane(), true);
  assert.deepEqual(taskPaneFloatSnapshot(), { floating: false, x: 0, y: 0 });

  assert.equal(setTaskPaneFloating(true), true);
  assert.equal(setTaskPaneFloatPosition(70, 80), true);
  assert.equal(setTaskPaneFloating(false), true, 'setFloating(false) docks like dockTaskPane');
  assert.deepEqual(taskPaneFloatSnapshot(), { floating: false, x: 0, y: 0 });

  setTaskPaneFloating(true);
  setTaskPaneFloatPosition(5, 6);
  let calls = 0;
  const unsubscribe = subscribeTaskPaneFloat(() => { calls += 1; });
  resetTaskPaneFloatState();
  unsubscribe();
  assert.equal(calls, 1, 'reset notifies subscribers once');
  assert.deepEqual(taskPaneFloatSnapshot(), { floating: false, x: 0, y: 0 });
  assert.equal(Object.isFrozen(taskPaneFloatSnapshot()), true);
});

test('a real float change writes only the versioned float key and a repeated state writes nothing', () => {
  const storage = memoryStorage();
  withLocalStorage(storage, () => {
    assert.equal(TASK_PANE_FLOAT_STORAGE_KEY, 'yacr.mechanical.taskPaneFloat');
    assert.equal(TASK_PANE_FLOAT_STORAGE_VERSION, 1);

    assert.equal(setTaskPaneFloating(true), true);
    assert.equal(storage.entries.size, 1, 'only the single float key is written');
    assert.deepEqual(JSON.parse(storage.entries.get(TASK_PANE_FLOAT_STORAGE_KEY)), {
      version: 1,
      floating: true,
      x: 0,
      y: 0,
    });
    assert.deepEqual(
      Object.keys(JSON.parse(storage.entries.get(TASK_PANE_FLOAT_STORAGE_KEY))),
      ['version', 'floating', 'x', 'y'],
      'the v1 write order is version, floating, x, y',
    );
    assert.equal(storage.writes, 1);

    assert.equal(setTaskPaneFloating(true), false, 'a repeated flag writes nothing');
    assert.equal(storage.writes, 1);

    assert.equal(setTaskPaneFloatPosition(120.4, 80.6), true);
    assert.equal(storage.writes, 2);
    assert.deepEqual(JSON.parse(storage.entries.get(TASK_PANE_FLOAT_STORAGE_KEY)), {
      version: 1,
      floating: true,
      x: 120,
      y: 81,
    });

    assert.equal(setTaskPaneFloatPosition(120, 81), false, 'a repeated position writes nothing');
    assert.equal(storage.writes, 2);

    assert.equal(toggleTaskPaneFloating(), true);
    assert.equal(storage.writes, 3);
    assert.deepEqual(JSON.parse(storage.entries.get(TASK_PANE_FLOAT_STORAGE_KEY)), {
      version: 1,
      floating: false,
      x: 0,
      y: 0,
    });

    assert.equal(dockTaskPane(), false, 'docking an already docked pane writes nothing');
    assert.equal(setTaskPaneFloating(false), false, 'setFloating(false) repeats the dock without writing');
    assert.equal(storage.writes, 3);

    assert.equal(setTaskPaneFloating(true), true);
    assert.equal(setTaskPaneFloatPosition(50, 60), true);
    assert.equal(storage.writes, 5);
    assert.equal(dockTaskPane(), true);
    assert.equal(storage.writes, 6);
    assert.deepEqual(JSON.parse(storage.entries.get(TASK_PANE_FLOAT_STORAGE_KEY)), {
      version: 1,
      floating: false,
      x: 0,
      y: 0,
    });
    assert.equal(storage.entries.size, 1, 'no other storage key is written');
  });
});

test('reset removes only the float key and restores default; a restart hydrates the persisted state', () => {
  const storage = memoryStorage();
  withLocalStorage(storage, () => {
    assert.equal(setTaskPaneFloating(true), true);
    assert.equal(setTaskPaneFloatPosition(220, 140), true);
    const persisted = storage.entries.get(TASK_PANE_FLOAT_STORAGE_KEY);
    storage.entries.set('unrelated.key', 'keep');
    const writesBeforeReset = storage.writes;

    resetTaskPaneFloatState();
    assert.equal(storage.entries.has(TASK_PANE_FLOAT_STORAGE_KEY), false, 'reset removes the float key');
    assert.equal(storage.entries.get('unrelated.key'), 'keep', 'reset never touches other keys');
    assert.equal(storage.removes, 1, 'reset removes only its key');
    assert.deepEqual(taskPaneFloatSnapshot(), { floating: false, x: 0, y: 0 }, 'reset restores the default');
    assert.equal(storage.writes, writesBeforeReset, 'reset does not write');

    storage.entries.set(TASK_PANE_FLOAT_STORAGE_KEY, persisted);
    hydrateTaskPaneFloat();
    assert.deepEqual(
      taskPaneFloatSnapshot(),
      { floating: true, x: 220, y: 140 },
      'a restart restores the persisted float state',
    );
    assert.equal(Object.isFrozen(taskPaneFloatSnapshot()), true);

    let calls = 0;
    const unsubscribe = subscribeTaskPaneFloat(() => { calls += 1; });
    hydrateTaskPaneFloat();
    assert.equal(calls, 0, 'hydrating the same state publishes nothing');
    unsubscribe();

    assert.equal(toggleTaskPaneFloating(), true);
    assert.deepEqual(JSON.parse(storage.entries.get(TASK_PANE_FLOAT_STORAGE_KEY)), {
      version: 1,
      floating: false,
      x: 0,
      y: 0,
    });
  });
});

test('hydrating a persisted floating state publishes a frozen snapshot without writing', () => {
  resetTaskPaneFloatState();
  const storage = hydrateWith(JSON.stringify({ version: 1, floating: true, x: 120, y: 80 }));
  assert.deepEqual(taskPaneFloatSnapshot(), { floating: true, x: 120, y: 80 });
  assert.equal(Object.isFrozen(taskPaneFloatSnapshot()), true);
  assert.equal(storage.writes, 0, 'hydration reads without writing');
  resetTaskPaneFloatState();
});

test('bad JSON, wrong versions, wrong shapes and non-finite numbers fall back to the default docked snapshot', () => {
  for (const raw of [
    '',
    '{',
    'null',
    '[]',
    'true',
    '"false"',
    '{}',
    '{"version":1}',
    '{"version":1,"floating":"true","x":1,"y":2}',
    '{"version":1,"floating":1,"x":1,"y":2}',
    '{"version":1,"floating":true,"x":"1","y":2}',
    '{"version":1,"floating":true,"x":1,"y":null}',
    '{"version":1,"floating":true,"x":1}',
    '{"version":1,"floating":true,"x":1e999,"y":2}',
    '{"version":2,"floating":true,"x":1,"y":2}',
    '{"floating":true,"x":1,"y":2}',
  ]) {
    resetTaskPaneFloatState();
    hydrateWith(raw);
    assert.deepEqual(
      taskPaneFloatSnapshot(),
      { floating: false, x: 0, y: 0 },
      `bad payload falls back: ${raw}`,
    );
  }
});

test('a persisted docked state may carry a zero or retained position and stays docked', () => {
  resetTaskPaneFloatState();
  hydrateWith(JSON.stringify({ version: 1, floating: false, x: 0, y: 0 }));
  assert.deepEqual(taskPaneFloatSnapshot(), { floating: false, x: 0, y: 0 });
  resetTaskPaneFloatState();
  hydrateWith(JSON.stringify({ version: 1, floating: false, x: 12, y: 34 }));
  assert.deepEqual(taskPaneFloatSnapshot(), { floating: false, x: 12, y: 34 });
  assert.equal(taskPaneFloatSnapshot().floating, false, 'a docked preference never starts floating');
  resetTaskPaneFloatState();
});

test('absent, throwing or getter-throwing storage falls back safely and keeps in-memory behaviour', () => {
  withLocalStorage(undefined, () => {
    assert.doesNotThrow(() => hydrateTaskPaneFloat());
    assert.deepEqual(taskPaneFloatSnapshot(), { floating: false, x: 0, y: 0 });
    assert.equal(setTaskPaneFloating(true), true);
    assert.equal(taskPaneFloatSnapshot().floating, true, 'the in-memory session still changes');
    assert.equal(setTaskPaneFloatPosition(40, 50), true);
    assert.deepEqual(taskPaneFloatSnapshot(), { floating: true, x: 40, y: 50 });
    assert.doesNotThrow(() => resetTaskPaneFloatState());
    assert.deepEqual(taskPaneFloatSnapshot(), { floating: false, x: 0, y: 0 });
  });

  const throwing = {
    getItem() { throw new Error('denied'); },
    setItem() { throw new Error('denied'); },
    removeItem() { throw new Error('denied'); },
  };
  withLocalStorage(throwing, () => {
    assert.doesNotThrow(() => hydrateTaskPaneFloat());
    assert.deepEqual(taskPaneFloatSnapshot(), { floating: false, x: 0, y: 0 });
    assert.equal(setTaskPaneFloating(true), true);
    assert.equal(taskPaneFloatSnapshot().floating, true, 'the in-memory session still changes');
    assert.equal(setTaskPaneFloatPosition(40, 50), true);
    assert.equal(taskPaneFloatSnapshot().x, 40);
    assert.doesNotThrow(() => resetTaskPaneFloatState());
    assert.deepEqual(taskPaneFloatSnapshot(), { floating: false, x: 0, y: 0 });
  });

  const restore = replaceLocalStorage({
    get() { throw new Error('SecurityError'); },
  });
  try {
    assert.doesNotThrow(() => hydrateTaskPaneFloat());
    assert.deepEqual(taskPaneFloatSnapshot(), { floating: false, x: 0, y: 0 });
    assert.equal(setTaskPaneFloating(true), true);
    assert.equal(taskPaneFloatSnapshot().floating, true);
    assert.doesNotThrow(() => resetTaskPaneFloatState());
    assert.equal(taskPaneFloatSnapshot().floating, false);
  } finally {
    restore();
  }
});

test('a restored floating position clamps into the viewport and a viewport change writes the clamp back', () => {
  const storage = hydrateWith(JSON.stringify({ version: 1, floating: true, x: 5000, y: 5000 }));
  assert.equal(storage.writes, 0, 'hydrating a restored position writes nothing');
  withLocalStorage(storage, () => {
    hydrateTaskPaneFloat();
    assert.deepEqual(taskPaneFloatSnapshot(), { floating: true, x: 5000, y: 5000 });
    const restored = clampTaskPaneFloatPosition(
      taskPaneFloatSnapshot(),
      { width: 1024, height: 768 },
      381,
      400,
    );
    assert.deepEqual(restored, { x: 635, y: 360 }, 'the restored position keeps the 8px edge and title row');
    assert.equal(setTaskPaneFloatPosition(restored.x, restored.y), true);
    assert.deepEqual(JSON.parse(storage.entries.get(TASK_PANE_FLOAT_STORAGE_KEY)), {
      version: 1,
      floating: true,
      x: 635,
      y: 360,
    });

    const resized = clampTaskPaneFloatPosition(
      taskPaneFloatSnapshot(),
      { width: 600, height: 400 },
      381,
      400,
    );
    assert.deepEqual(resized, { x: 211, y: 8 }, 'a smaller viewport clamps the restored window again');
    assert.equal(setTaskPaneFloatPosition(resized.x, resized.y), true);
    assert.deepEqual(JSON.parse(storage.entries.get(TASK_PANE_FLOAT_STORAGE_KEY)), {
      version: 1,
      floating: true,
      x: 211,
      y: 8,
    });

    const unchanged = clampTaskPaneFloatPosition(
      taskPaneFloatSnapshot(),
      { width: 600, height: 400 },
      381,
      400,
    );
    assert.deepEqual(unchanged, { x: 211, y: 8 });
    assert.equal(setTaskPaneFloatPosition(unchanged.x, unchanged.y), false, 'a valid restore writes nothing');
  });
});

test('the float store persists one versioned key and has no DOM, IPC, command or React', async () => {
  const source = stripComments(await readModule(STORE));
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
    assert.equal(source.includes(token), false, `the float store must not use ${token}`);
  }
  assert.deepEqual(
    source.match(/['"]yacr\.[^'"]*['"]/g) ?? [],
    [`'yacr.mechanical.taskPaneFloat'`],
    'the float store references exactly its one storage key',
  );
  assert.ok(source.includes('localStorage'), 'the float store hydrates its preference from localStorage');
  assert.ok(source.includes('Object.freeze'), 'published snapshots are frozen');
  for (const name of [
    'hydrateTaskPaneFloat',
    'taskPaneFloatSnapshot',
    'subscribeTaskPaneFloat',
    'setTaskPaneFloating',
    'toggleTaskPaneFloating',
    'dockTaskPane',
    'setTaskPaneFloatPosition',
    'resetTaskPaneFloatState',
  ]) {
    assert.ok(source.includes(`export function ${name}`), `the float store exports ${name}`);
  }
  assert.doesNotMatch(source, /[\u3400-\u4dbf\u4e00-\u9fff]/, 'the store carries no raw copy');
});

test('the pure drag geometry module has no DOM, storage, IPC, command or React', async () => {
  const source = stripComments(await readModule(FLOAT));
  assert.doesNotMatch(source, /\b(invoke|fetch|navigator|globalThis)\b/);
  assert.doesNotMatch(source, /\b(window|document|localStorage|sessionStorage|indexedDB)\s*[.[]/);
  assert.doesNotMatch(source, /'cad_[a-z_]+'|@tauri-apps/);
  assert.ok(!source.includes('XMLHttpRequest'));
  assert.ok(!source.includes("from 'react'"));
  for (const name of [
    'taskPaneDragExceeded',
    'clampTaskPaneFloatPosition',
    'dragTaskPaneFloatPosition',
  ]) {
    assert.ok(source.includes(`export function ${name}`), `the float geometry exports ${name}`);
  }
});

test('the pane subscribes to the float store and renders the floating class and inline position', async () => {
  const component = await readModule(COMPONENT);
  assert.ok(component.includes("from './taskpane-float-store.ts'"));
  assert.ok(component.includes("from './taskpane-float.ts'"));
  assert.match(
    component,
    /useSyncExternalStore\(\s*subscribeTaskPaneFloat,\s*taskPaneFloatSnapshot,\s*taskPaneFloatSnapshot,?\s*\)/,
    'the float store is subscribed through useSyncExternalStore',
  );
  assert.ok(
    component.includes('const { floating, x: floatX, y: floatY } = useSyncExternalStore('),
    'the component reads floating and the position from the store snapshot',
  );
  const early = component.search(/if \(\s*renderedDomain/);
  const storeAt = component.indexOf('subscribeTaskPaneFloat');
  assert.ok(storeAt > 0 && storeAt < early, 'the float subscription happens before the gate');
  assert.ok(component.includes('const dockRef = useRef<HTMLDivElement | null>(null);'));
  assert.ok(component.indexOf('const dockRef = useRef<') < early, 'the dock ref is declared before the gate');
  assert.ok(component.includes('const floatDrag = useRef<TaskPaneFloatDrag | null>(null);'));
  assert.ok(component.indexOf('const floatDrag = useRef<') < early, 'the drag ref is declared before the gate');

  assert.ok(
    component.includes(
      "className={['sw-taskpane-dock', collapsed ? 'is-collapsed' : '', floating ? 'is-floating' : ''].filter(Boolean).join(' ')}",
    ),
    'the dock root adds is-floating only while floating',
  );
  assert.ok(
    component.includes('style={floating ? { left: `${floatX}px`, top: `${floatY}px` } : undefined}'),
    'the floating dock root applies left/top inline and leaves docked rendering unstyled',
  );
  assert.ok(
    component.includes('style={{ flex: `0 0 ${taskPaneWidth}px`, width: `${taskPaneWidth}px` }}'),
    'the drawer keeps its existing width style inside the floating dock',
  );
  assert.ok(component.includes('ref={dockRef}'));
  assert.ok(component.includes('sw-taskpane__drawer'), 'the drawer stays in the floating dock');
  assert.ok(component.includes('sw-taskpane__resize'), 'the width separator stays in the floating dock');
  assert.ok(component.includes('sw-taskpane__drawer-body'), 'the body stays the drawer scroller');
});

test('the title bar starts a pointer-capture float drag with the 5px threshold and a docked origin', async () => {
  const component = await readModule(COMPONENT);
  const head = between(component, 'className="sw-taskpane__drawer-head"', '<span className="sw-taskpane__drawer-title">');
  for (const token of [
    'onPointerDown={startTaskPaneFloatDrag}',
    'onPointerMove={moveTaskPaneFloatDrag}',
    'onPointerUp={endTaskPaneFloatDrag}',
    'onPointerCancel={endTaskPaneFloatDrag}',
    'onLostPointerCapture={clearTaskPaneFloatDrag}',
    'onDoubleClick={toggleTaskPaneFloat}',
    'onContextMenu={openCustomizeMenu}',
  ]) {
    assert.ok(head.includes(token), `the drawer title bar provides ${token}`);
  }
  const start = between(component, 'const startTaskPaneFloatDrag', 'const moveTaskPaneFloatDrag');
  for (const token of [
    'if (event.button !== 0) return;',
    "target instanceof Element && target.closest('button') !== null",
    'const dockRect = dock.getBoundingClientRect();',
    'const headRect = event.currentTarget.getBoundingClientRect();',
    'originX: dockRect.left,',
    'originY: headRect.top,',
    'startX: event.clientX,',
    'startY: event.clientY,',
    'moved: floating,',
    'event.currentTarget.setPointerCapture(event.pointerId);',
    'event.preventDefault();',
  ]) {
    assert.ok(start.includes(token), `the drag start provides ${token}`);
  }
  const move = between(component, 'const moveTaskPaneFloatDrag', 'const endTaskPaneFloatDrag');
  for (const token of [
    'drag.pointerId !== event.pointerId',
    '!taskPaneDragExceeded(drag.startX, drag.startY, event.clientX, event.clientY)',
    'dragTaskPaneFloatPosition(',
    '{ width: window.innerWidth, height: window.innerHeight }',
    'setTaskPaneFloatPosition(next.x, next.y);',
    'if (!floating) setTaskPaneFloating(true);',
    'event.preventDefault()',
  ]) {
    assert.ok(move.includes(token), `the drag move provides ${token}`);
  }
  const end = between(component, 'const endTaskPaneFloatDrag', 'const toggleTaskPaneFloat');
  for (const token of [
    'drag.pointerId !== event.pointerId',
    'clearTaskPaneFloatDrag();',
    'event.currentTarget.hasPointerCapture(event.pointerId)',
    'event.currentTarget.releasePointerCapture(event.pointerId);',
  ]) {
    assert.ok(end.includes(token), `the drag end provides ${token}`);
  }
  const dock = between(component, 'const onDockTaskPane', 'const startTaskPaneFloatDrag');
  assert.ok(dock.includes('const onDockTaskPane = () => dockTaskPane();'));
  assert.equal(
    (component.match(/window\.addEventListener/g) ?? []).length,
    1,
    'the only window listener is the viewport resize clamp',
  );
  assert.ok(component.includes("window.addEventListener('resize', clampFloatingTaskPane);"));
  assert.doesNotMatch(
    component,
    /window\.addEventListener\(\s*['"](?:pointer|mouse)/,
    'the drag stays on the captured title bar',
  );
});

test('the pane clamps a hydrated floating position on view and re-clamps on resize without per-render writes', async () => {
  const component = await readModule(COMPONENT);
  const helper = between(component, 'const clampFloatingTaskPane', 'useEffect(() => {');
  for (const token of [
    'const dock = dockRef.current;',
    'dock.getBoundingClientRect()',
    'TASK_PANE_FLOAT_WIDTH_DEFAULT',
    'Math.max(dockRect.width, TASK_PANE_FLOAT_WIDTH_DEFAULT)',
    'const current = taskPaneFloatSnapshot();',
    'clampTaskPaneFloatPosition(',
    '{ width: window.innerWidth, height: window.innerHeight }',
    'setTaskPaneFloatPosition(next.x, next.y);',
  ]) {
    assert.ok(helper.includes(token), `the floating clamp provides ${token}`);
  }
  const effect = between(
    component,
    'if (!visible || !floating) return;',
    '}, [visible, floating]);',
  );
  for (const token of [
    'clampFloatingTaskPane();',
    "window.addEventListener('resize', clampFloatingTaskPane);",
    "window.removeEventListener('resize', clampFloatingTaskPane);",
  ]) {
    assert.ok(effect.includes(token), `the viewport clamp effect provides ${token}`);
  }
  assert.equal(
    (component.match(/\[visible, floating\]/g) ?? []).length,
    1,
    'the clamp effect depends only on visibility and the floating flag, not on the position',
  );
  const early = component.search(/if \(\s*renderedDomain/);
  assert.ok(
    component.indexOf('const clampFloatingTaskPane') > 0
      && component.indexOf('const clampFloatingTaskPane') < early,
    'the clamp helper is declared before the render gate',
  );
  assert.ok(
    component.indexOf("window.addEventListener('resize', clampFloatingTaskPane);") < early,
    'the resize clamp listener is wired before the render gate',
  );
});

test('the floating title bar renders the dock button and double-click toggles back to the dock', async () => {
  const component = await readModule(COMPONENT);
  assert.ok(component.includes('const toggleTaskPaneFloat = (event: MouseEvent<HTMLDivElement>) => {'));
  const toggle = between(component, 'const toggleTaskPaneFloat', 'return (');
  for (const token of [
    "target instanceof Element && target.closest('button') !== null",
    'if (Date.now() < suppressFloatClickUntil.current) return;',
    'if (floating) {',
    'dockTaskPane();',
    'clampTaskPaneFloatPosition(',
    '{ width: window.innerWidth, height: window.innerHeight }',
    'setTaskPaneFloatPosition(next.x, next.y);',
    'setTaskPaneFloating(true);',
  ]) {
    assert.ok(toggle.includes(token), `double-click provides ${token}`);
  }

  const dockButton = between(
    component,
    '{floating ? (',
    ') : null}',
  );
  for (const token of [
    "className=\"sw-taskpane__drawer-dock\"",
    "title={t('mechanical.taskpane.dock')}",
    "aria-label={t('mechanical.taskpane.dock')}",
    'onClick={onDockTaskPane}',
    '<Icon name="dock" size={14} />',
  ]) {
    assert.ok(dockButton.includes(token), `the floating title-bar dock button provides ${token}`);
  }
  assert.ok(component.includes('const onDockTaskPane = () => dockTaskPane();'));
  assert.equal(
    (component.match(/mechanical\.taskpane\.dock/g) ?? []).length,
    2,
    'title and aria-label both use the new dock key',
  );
});

test('hiding, switching domains or unmounting clears the drag and returns to the default dock', async () => {
  const component = await readModule(COMPONENT);
  assert.ok(component.includes('const clearTaskPaneFloatDrag = () => {\n    floatDrag.current = null;\n  };'));
  assert.ok(component.includes(
    'suppressFloatClickUntil.current = 0;\n    clearTaskPaneFloatDrag();\n    dockTaskPane();\n  }, [visible]);',
  ));
  assert.ok(component.includes(
    'useEffect(() => () => {\n    suppressFloatClickUntil.current = 0;\n    clearTaskPaneFloatDrag();\n    dockTaskPane();\n  }, []);',
  ));
  const visibleEffect = between(component, 'useEffect(() => {', 'useEffect(() => () => {');
  for (const token of [
    'if (visible) return;',
    'suppressFloatClickUntil.current = 0;',
    'clearTaskPaneFloatDrag();',
    'dockTaskPane();',
  ]) {
    assert.ok(visibleEffect.includes(token), `the hidden/domain-switch effect provides ${token}`);
  }
  setOpenContent('view_palette');
  setTaskPaneFloating(true);
  assert.equal(taskPaneFloatSnapshot().floating, true);
  dockTaskPane();
  assert.deepEqual(taskPaneFloatSnapshot(), { floating: false, x: 0, y: 0 });
});

test('an initially hidden mount keeps the hydrated float preference for the first real view', async () => {
  const component = await readModule(COMPONENT);
  assert.ok(component.includes('const paneWasVisible = useRef(false);'));
  assert.ok(component.includes('if (visible) paneWasVisible.current = true;'));
  const visibleEffect = between(component, 'useEffect(() => {', 'useEffect(() => () => {');
  const guardAt = visibleEffect.indexOf('if (!paneWasVisible.current) return;');
  const dockAt = visibleEffect.indexOf('dockTaskPane();');
  assert.ok(guardAt > 0, 'the hidden-pane cleanup checks whether the pane was ever visible');
  assert.ok(dockAt > guardAt, 'the initial hidden mount returns before docking away the hydrated preference');
});

test('the float path adds no new command, IPC or storage access to the component', async () => {
  const component = stripComments(await readModule(COMPONENT));
  for (const banned of [
    "'cad_command'",
    'invoke(',
    '@tauri-apps',
    'localStorage',
    'sessionStorage',
    'indexedDB',
    'queueCadCommand',
    'runCommand',
    'fetch(',
    'TASK_PANE_WIDTH_STORAGE_KEY',
    'TASK_PANE_FLOAT_STORAGE_KEY',
  ]) {
    assert.equal(component.includes(banned), false, `the float path must not add ${banned}`);
  }
  for (const kept of [
    'sw-taskpane-dock',
    'sw-taskpane__drawer',
    'sw-taskpane__drawer-head',
    'sw-taskpane__drawer-pin',
    'sw-taskpane__drawer-close',
    'sw-taskpane__drawer-body',
    'sw-taskpane__entries',
    'sw-taskpane__resize',
    'aria-expanded={!collapsed}',
    'aria-pressed={pressed}',
    'onClick={() => setOpenContent(null)}',
    "t('mechanical.taskpane.resize')",
    "t('mechanical.taskpane.label')",
  ]) {
    assert.ok(component.includes(kept), `the floating Task Pane keeps ${kept}`);
  }
  assert.doesNotMatch(component, /[\u3400-\u4dbf\u4e00-\u9fff]/, 'the component carries no raw copy');
});

test('the floating stylesheet is mechanical-scoped, fixed and preserves the docked geometry', async () => {
  const css = await readModule(CSS);
  const rules = scopedRules(css);
  for (const { selector } of rules) {
    for (const part of selector.split(',')) {
      assert.ok(part.trim().startsWith(SCOPE), `unscoped selector: ${part.trim()}`);
      assert.ok(part.includes('.sw-taskpane'), `not a Task Pane selector: ${part.trim()}`);
    }
  }
  const floating = blockFor(css, FLOATING_SELECTOR);
  for (const declaration of [
    'position: fixed;',
    'z-index: 30;',
    'height: auto;',
    'max-height: calc(100vh - 16px);',
    'max-width: calc(100vw - 16px);',
    'padding-top: 0;',
    'border-radius: 4px;',
    'box-shadow: 0 8px 24px rgba(0, 0, 0, 0.25);',
    'overflow: hidden;',
  ]) {
    assert.ok(floating.includes(declaration), `the floating dock sets ${declaration}`);
  }
  for (const rule of rules) {
    if (rule.selector === FLOATING_SELECTOR) continue;
    assert.equal(rule.body.includes('position: fixed'), false, `only floating is fixed: ${rule.selector}`);
    assert.equal(rule.body.includes('z-index:'), false, `only floating sets z-index: ${rule.selector}`);
  }
  assert.equal(stripComments(css).includes('position: absolute'), false, 'no absolute overlay is introduced');

  const rail = blockFor(css, `${SCOPE} .sw-taskpane`);
  assert.ok(rail.includes('flex: 0 0 26px;'), 'the docked rail stays 26px');
  assert.ok(rail.includes('width: 26px;'));
  assert.ok(rail.includes('overflow-y: auto;'));
  const drawer = blockFor(css, `${SCOPE} .sw-taskpane__drawer`);
  assert.ok(drawer.includes('flex: 0 0 350px;'), 'the docked drawer default stays 350px');
  assert.ok(drawer.includes('width: 350px;'));
  assert.ok(drawer.includes('max-width: calc(100vw - 60px);'));
  const dockBlock = blockFor(css, `${SCOPE} .sw-taskpane-dock`);
  assert.ok(dockBlock.includes('height: 100%;'));
  assert.ok(dockBlock.includes('padding-top: 52px;'), 'the docked 52px top inset stays');
  assert.ok(!dockBlock.includes('position:'), 'the docked dock stays in flow');
  assert.ok(!dockBlock.includes('z-index:'), 'the docked dock carries no stacking level');
  const head = blockFor(css, `${SCOPE} .sw-taskpane__drawer-head`);
  assert.ok(head.includes('cursor: grab;'), 'the title bar shows a draggable cursor');
  assert.ok(head.includes('user-select: none;'), 'a title-bar drag never selects text');
  assert.ok(head.includes('touch-action: none;'));
  const floatingRail = blockFor(css, `${SCOPE} .sw-taskpane-dock.is-floating .sw-taskpane`);
  assert.ok(floatingRail.includes('overflow-y: auto;'), 'the floating rail scrolls internally');
  assert.ok(floatingRail.includes('max-height: calc(100vh - 18px);'));
  const floatingDrawer = blockFor(css, `${SCOPE} .sw-taskpane-dock.is-floating .sw-taskpane__drawer`);
  assert.ok(floatingDrawer.includes('min-height: 0;'));
  assert.ok(floatingDrawer.includes('max-height: calc(100vh - 18px);'));
  const dockButton = blockFor(css, `${SCOPE} .sw-taskpane__drawer-dock`);
  assert.ok(dockButton.includes('width: 22px;'));
  assert.ok(dockButton.includes('height: 22px;'));
  assert.ok(dockButton.includes('cursor: pointer;'));
  assert.ok(css.includes(`${SCOPE} .sw-taskpane__drawer-dock:focus-visible`), 'the dock button has a focus ring');
  assert.ok(css.includes(`${SCOPE} .sw-taskpane__drawer-dock:hover`), 'the dock button has hover feedback');
});

test('both catalogs carry the dock label with matching keys and no other new Task Pane key', () => {
  assert.deepEqual(Object.keys(zh).sort(), Object.keys(en).sort());
  assert.equal(zh['mechanical.taskpane.dock'], '停靠任务窗格');
  assert.equal(en['mechanical.taskpane.dock'], 'Dock Task Pane');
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
        'mechanical.taskpane.file_explorer',
        'mechanical.taskpane.file_explorer_prompt',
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
      'the dock label is the only new Task Pane key in this round',
    );
  }
  for (const value of [zh['mechanical.taskpane.dock'], en['mechanical.taskpane.dock']]) {
    assert.doesNotMatch(value, /solidworks|sketchup|revit|autocad/i);
    assert.doesNotMatch(value, /未实现|pending|not implemented/i);
  }
});

test('the new float files, component, stylesheet and this suite stay within the file-size gate', async () => {
  const files = [
    [FLOAT, await readModule(FLOAT)],
    [STORE, await readModule(STORE)],
    [COMPONENT, await readModule(COMPONENT)],
    [CSS, await readModule(CSS)],
    ['icons.tsx', await readModule('icons.tsx')],
    ['test/mechanical-taskpane-float.test.ts', await readFile(new URL(import.meta.url), 'utf8')],
  ];
  for (const [label, text] of files) {
    const lines = physicalLines(text);
    assert.ok(lines > 0 && lines <= 1000, `${label} has ${lines} lines`);
  }
});
