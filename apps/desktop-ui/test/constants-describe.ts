// Split out of `mechanical-taskpane-float.test.ts` (piece 2) to keep both files within the 500-line gate.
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
export { COMPONENT, CSS, FLOAT, FLOATING_SELECTOR, SCOPE, STORE, between, blockFor, en, hydrateWith, memoryStorage, physicalLines, replaceLocalStorage, scopedRules, stripComments, withLocalStorage, zh };
