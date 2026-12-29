// Split out of `mechanical-taskpane-resize.test.ts` (piece 2) to keep both files within the 500-line gate.
import test, { afterEach, beforeEach } from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { readCatalog, readModule } from './helpers.ts';
import {
  TASK_PANE_WIDTH_DEFAULT,
  TASK_PANE_WIDTH_MAX,
  TASK_PANE_WIDTH_MIN,
  TASK_PANE_WIDTH_STEP,
  clampTaskPaneWidth,
  resizeTaskPaneWidth,
  stepTaskPaneWidth,
} from '../src/domains/mechanical/taskpane-resize.ts';
import {
  TASK_PANE_WIDTH_STORAGE_KEY,
  TASK_PANE_WIDTH_STORAGE_VERSION,
  hydrateTaskPaneWidth,
  resetTaskPaneWidthState,
  setTaskPaneWidth,
  subscribeTaskPaneWidth,
  taskPaneWidthSnapshot,
  taskPaneWidthValue,
} from '../src/domains/mechanical/taskpane-width-store.ts';
import {
  resetTaskPaneUiState,
  setOpenContent,
  taskPaneUiSnapshot,
  toggleCollapsed,
} from '../src/domains/mechanical/taskpane-ui-store.ts';


const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');

const RESIZE = 'domains/mechanical/taskpane-resize.ts';
const STORE = 'domains/mechanical/taskpane-width-store.ts';
const COMPONENT = 'domains/mechanical/MechanicalTaskPane.tsx';
const CSS = 'domains/mechanical/mechanical-taskpane.css';
const SCOPE = ':root[data-domain="mechanical"]';

beforeEach(() => {
  resetTaskPaneWidthState();
  resetTaskPaneUiState();
});
afterEach(() => {
  resetTaskPaneWidthState();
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
  const storage = memoryStorage({ [TASK_PANE_WIDTH_STORAGE_KEY]: raw });
  withLocalStorage(storage, () => {
    assert.doesNotThrow(() => hydrateTaskPaneWidth(), raw);
  });
  return storage;
}

test('the width constants keep the shipped 350px drawer inside a bounded range', () => {
  assert.equal(TASK_PANE_WIDTH_DEFAULT, 350);
  assert.equal(TASK_PANE_WIDTH_MIN, 240);
  assert.equal(TASK_PANE_WIDTH_MAX, 620);
  assert.equal(TASK_PANE_WIDTH_STEP, 16);
  assert.ok(TASK_PANE_WIDTH_MIN < TASK_PANE_WIDTH_DEFAULT);
  assert.ok(TASK_PANE_WIDTH_DEFAULT < TASK_PANE_WIDTH_MAX);
});

test('clampTaskPaneWidth is strict at both ends and falls back for non-finite input', () => {
  assert.equal(clampTaskPaneWidth(350), 350);
  assert.equal(clampTaskPaneWidth(TASK_PANE_WIDTH_MIN), 240);
  assert.equal(clampTaskPaneWidth(TASK_PANE_WIDTH_MAX), 620);
  assert.equal(clampTaskPaneWidth(241), 241);
  assert.equal(clampTaskPaneWidth(619), 619);
  assert.equal(clampTaskPaneWidth(0), 240);
  assert.equal(clampTaskPaneWidth(-500), 240);
  assert.equal(clampTaskPaneWidth(9999), 620);
  assert.equal(clampTaskPaneWidth(Number.NaN), 350);
  assert.equal(clampTaskPaneWidth(Number.POSITIVE_INFINITY), 350);
  assert.equal(clampTaskPaneWidth(Number.NEGATIVE_INFINITY), 350);
  // Whole pixels keep the inline width and aria-valuenow stable.
  assert.equal(clampTaskPaneWidth(350.4), 350);
  assert.equal(clampTaskPaneWidth(350.6), 351);
});

test('resizeTaskPaneWidth inverts the pointer delta because the drawer is docked right', () => {
  assert.equal(resizeTaskPaneWidth(350, 500, 500), 350);
  assert.equal(resizeTaskPaneWidth(350, 500, 440), 410, 'dragging the separator left widens the drawer');
  assert.equal(resizeTaskPaneWidth(350, 500, 560), 290, 'dragging the separator right narrows the drawer');
  assert.equal(resizeTaskPaneWidth(350, 500, 530), 320);
  assert.equal(resizeTaskPaneWidth(350, 500, 470), 380);
  assert.equal(resizeTaskPaneWidth(350, 500, 0), 620, 'a wide drag clamps to the maximum');
  assert.equal(resizeTaskPaneWidth(350, 500, 900), 240, 'a narrow drag clamps to the minimum');
  // A start width outside the range is clamped before the delta is applied.
  assert.equal(resizeTaskPaneWidth(1000, 0, 0), 620);
  assert.equal(resizeTaskPaneWidth(1000, 0, 100), 520);
  assert.equal(resizeTaskPaneWidth(0, 0, 0), 240);
  // Non-finite coordinates keep the width the drag started from.
  assert.equal(resizeTaskPaneWidth(350, 500, Number.NaN), 350);
  assert.equal(resizeTaskPaneWidth(350, Number.NaN, 500), 350);
  assert.equal(resizeTaskPaneWidth(350, 500, Number.POSITIVE_INFINITY), 350);
  // A non-finite start width falls back to the default before the delta applies.
  assert.equal(resizeTaskPaneWidth(Number.NaN, 500, 440), 410);
  assert.equal(resizeTaskPaneWidth(Number.POSITIVE_INFINITY, 500, 440), 410);
  assert.equal(resizeTaskPaneWidth(Number.NEGATIVE_INFINITY, 500, 560), 290);
  assert.equal(resizeTaskPaneWidth(Number.NaN, Number.NaN, 600), 350);
});

test('stepTaskPaneWidth moves by the delta and never leaves the range', () => {
  assert.equal(stepTaskPaneWidth(350, TASK_PANE_WIDTH_STEP), 366);
  assert.equal(stepTaskPaneWidth(350, -TASK_PANE_WIDTH_STEP), 334);
  assert.equal(stepTaskPaneWidth(240, -16), 240);
  assert.equal(stepTaskPaneWidth(620, 16), 620);
  assert.equal(stepTaskPaneWidth(230, 16), 256, 'an out-of-range start clamps before the step');
  assert.equal(stepTaskPaneWidth(1000, -16), 604);
  assert.equal(stepTaskPaneWidth(350, 0), 350);
  // Non-finite delta keeps the current width; non-finite width uses the default.
  assert.equal(stepTaskPaneWidth(350, Number.NaN), 350);
  assert.equal(stepTaskPaneWidth(350, Number.POSITIVE_INFINITY), 350);
  assert.equal(stepTaskPaneWidth(Number.NaN, 16), 366);
});

test('the resize helpers never mutate their inputs or the exported limits', () => {
  const limits = [TASK_PANE_WIDTH_DEFAULT, TASK_PANE_WIDTH_MIN, TASK_PANE_WIDTH_MAX, TASK_PANE_WIDTH_STEP];
  const input = { startWidth: 350, startX: 400, currentX: 450 };
  const snapshot = { ...input };

  assert.equal(resizeTaskPaneWidth(input.startWidth, input.startX, input.currentX), 300);
  assert.equal(clampTaskPaneWidth(TASK_PANE_WIDTH_MAX + 1000), 620);
  assert.equal(stepTaskPaneWidth(TASK_PANE_WIDTH_DEFAULT, -TASK_PANE_WIDTH_STEP), 334);
  assert.deepEqual(input, snapshot, 'the caller values are untouched');
  assert.deepEqual(
    [TASK_PANE_WIDTH_DEFAULT, TASK_PANE_WIDTH_MIN, TASK_PANE_WIDTH_MAX, TASK_PANE_WIDTH_STEP],
    limits,
    'the exported limits are untouched',
  );
});

test('the pure resize module has no DOM, storage, IPC, command or global state', async () => {
  const source = await readModule(RESIZE);
  const clean = stripComments(source);
  assert.doesNotMatch(clean, /\b(invoke|fetch|navigator|globalThis)\b/);
  assert.doesNotMatch(clean, /\b(window|document|localStorage|sessionStorage|indexedDB)\s*[.[]/);
  assert.doesNotMatch(clean, /'cad_[a-z_]+'|@tauri-apps/);
  assert.ok(!clean.includes('XMLHttpRequest'));
});

test('the width store defaults to 350px, publishes frozen snapshots and notifies once per change', () => {
  assert.equal(TASK_PANE_WIDTH_STORAGE_VERSION, 1);
  assert.deepEqual(taskPaneWidthSnapshot(), { width: 350 });
  assert.equal(taskPaneWidthValue(), 350);
  assert.equal(Object.isFrozen(taskPaneWidthSnapshot()), true);
  const before = taskPaneWidthSnapshot();
  assert.equal(taskPaneWidthSnapshot(), before, 'an unchanged store returns the same snapshot object');
  assert.equal(setTaskPaneWidth(350), false, 'the default width is a no-op');
  assert.equal(setTaskPaneWidth(Number.NaN), false, 'an invalid value falls back to the unchanged default');

  let calls = 0;
  const unsubscribe = subscribeTaskPaneWidth(() => { calls += 1; });
  assert.equal(setTaskPaneWidth(400), true);
  assert.equal(calls, 1, 'one publication for a real width change');
  assert.deepEqual(taskPaneWidthSnapshot(), { width: 400 });
  assert.equal(taskPaneWidthValue(), 400);
  assert.equal(before.width, 350, 'the previous snapshot is not mutated');
  assert.notEqual(taskPaneWidthSnapshot(), before, 'a change publishes a fresh snapshot');
  assert.equal(Object.isFrozen(taskPaneWidthSnapshot()), true);
  assert.equal(setTaskPaneWidth(400), false, 'the same width is a no-op');
  assert.equal(calls, 1);

  unsubscribe();
  setTaskPaneWidth(450);
  assert.equal(calls, 1, 'an unsubscribed listener is not called');
  assert.equal(taskPaneWidthValue(), 450, 'state still changes after unsubscribe');
});

test('a real change writes only the versioned width key and a repeated width writes nothing', () => {
  const storage = memoryStorage();
  withLocalStorage(storage, () => {
    assert.equal(TASK_PANE_WIDTH_STORAGE_KEY, 'yacr.mechanical.taskPaneWidth');
    assert.equal(setTaskPaneWidth(420), true);
    assert.equal(storage.entries.size, 1, 'only the single width key is written');
    assert.deepEqual(JSON.parse(storage.entries.get(TASK_PANE_WIDTH_STORAGE_KEY)), {
      version: 1,
      width: 420,
    });
    assert.deepEqual(
      Object.keys(JSON.parse(storage.entries.get(TASK_PANE_WIDTH_STORAGE_KEY))),
      ['version', 'width'],
      'the v1 write order is version, width',
    );
    assert.equal(storage.writes, 1);

    assert.equal(setTaskPaneWidth(420), false, 'a repeated width writes nothing');
    assert.equal(setTaskPaneWidth(420.2), false, 'a value that rounds to the same width writes nothing');
    assert.equal(storage.writes, 1);

    assert.equal(setTaskPaneWidth(9999), true, 'an out-of-range request clamps and changes');
    assert.deepEqual(JSON.parse(storage.entries.get(TASK_PANE_WIDTH_STORAGE_KEY)), {
      version: 1,
      width: 620,
    });
    assert.equal(storage.writes, 2);

    assert.equal(setTaskPaneWidth(Number.NaN), true, 'a non-finite request falls back to the default width');
    assert.deepEqual(JSON.parse(storage.entries.get(TASK_PANE_WIDTH_STORAGE_KEY)), {
      version: 1,
      width: 350,
    });
    assert.equal(storage.writes, 3);
    assert.equal(storage.entries.size, 1);
  });
});

test('a restart restores the persisted width; out-of-range values clamp and a repeat hydrates quietly', () => {
  const storage = memoryStorage();
  withLocalStorage(storage, () => {
    assert.equal(setTaskPaneWidth(480), true);
    const persisted = storage.entries.get(TASK_PANE_WIDTH_STORAGE_KEY);

    resetTaskPaneWidthState();
    assert.equal(storage.entries.has(TASK_PANE_WIDTH_STORAGE_KEY), false, 'reset removes the key');
    assert.equal(taskPaneWidthValue(), 350, 'reset restores the default');

    storage.entries.set(TASK_PANE_WIDTH_STORAGE_KEY, persisted);
    hydrateTaskPaneWidth();
    assert.equal(taskPaneWidthValue(), 480);
    assert.deepEqual(taskPaneWidthSnapshot(), { width: 480 });
    assert.equal(Object.isFrozen(taskPaneWidthSnapshot()), true);

    storage.entries.set(TASK_PANE_WIDTH_STORAGE_KEY, JSON.stringify({ version: 1, width: 9999 }));
    hydrateTaskPaneWidth();
    assert.equal(taskPaneWidthValue(), 620, 'an out-of-range persisted width clamps to the maximum');

    storage.entries.set(TASK_PANE_WIDTH_STORAGE_KEY, JSON.stringify({ version: 1, width: 0 }));
    hydrateTaskPaneWidth();
    assert.equal(taskPaneWidthValue(), 240, 'an out-of-range persisted width clamps to the minimum');

    let calls = 0;
    const unsubscribe = subscribeTaskPaneWidth(() => { calls += 1; });
    hydrateTaskPaneWidth();
    assert.equal(calls, 0, 'hydration with the same value publishes nothing');
    unsubscribe();
  });
});

test('bad JSON, wrong versions, wrong shapes and non-finite widths fall back to 350px without throwing', () => {
  for (const raw of [
    '',
    '{',
    'null',
    '[]',
    'true',
    '"350"',
    '{}',
    '{"version":1}',
    '{"version":1,"width":"420"}',
    '{"version":1,"width":null}',
    '{"version":1,"width":true}',
    '{"version":2,"width":480}',
    '{"width":480}',
    '{"version":1,"width":1e999}',
  ]) {
    resetTaskPaneWidthState();
    hydrateWith(raw);
    assert.equal(taskPaneWidthValue(), 350, `bad payload falls back: ${raw}`);
    assert.deepEqual(taskPaneWidthSnapshot(), { width: 350 }, raw);
  }
});

test('absent, throwing or getter-throwing storage falls back safely and keeps in-memory behaviour', () => {
  withLocalStorage(undefined, () => {
    assert.doesNotThrow(() => hydrateTaskPaneWidth());
    assert.equal(taskPaneWidthValue(), 350);
    assert.equal(setTaskPaneWidth(500), true);
    assert.equal(taskPaneWidthValue(), 500, 'the in-memory session still changes');
    assert.doesNotThrow(() => resetTaskPaneWidthState());
    assert.equal(taskPaneWidthValue(), 350);
  });

  const throwing = {
    getItem() { throw new Error('denied'); },
    setItem() { throw new Error('denied'); },
    removeItem() { throw new Error('denied'); },
  };
  withLocalStorage(throwing, () => {
    assert.doesNotThrow(() => hydrateTaskPaneWidth());
    assert.equal(taskPaneWidthValue(), 350);
    assert.equal(setTaskPaneWidth(500), true);
    assert.equal(taskPaneWidthValue(), 500, 'the in-memory session still changes');
    assert.doesNotThrow(() => resetTaskPaneWidthState());
    assert.equal(taskPaneWidthValue(), 350);
  });

  const restore = replaceLocalStorage({
    get() { throw new Error('SecurityError'); },
  });
  try {
    assert.doesNotThrow(() => hydrateTaskPaneWidth());
    assert.equal(taskPaneWidthValue(), 350);
    assert.equal(setTaskPaneWidth(510), true);
    assert.equal(taskPaneWidthValue(), 510);
    assert.doesNotThrow(() => resetTaskPaneWidthState());
    assert.equal(taskPaneWidthValue(), 350);
  } finally {
    restore();
  }
});

test('the width store is one versioned key with no other storage, IPC, command or React', async () => {
  const source = stripComments(await readModule(STORE));
  assert.equal(TASK_PANE_WIDTH_STORAGE_KEY, 'yacr.mechanical.taskPaneWidth');
  assert.equal(TASK_PANE_WIDTH_STORAGE_VERSION, 1);
  assert.deepEqual(
    [...new Set([...source.matchAll(/['"](yacr\.[^'"]+)['"]/g)].map(match => match[1]))],
    ['yacr.mechanical.taskPaneWidth'],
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
    assert.equal(source.includes(token), false, `the width store must not use ${token}`);
  }
  assert.doesNotMatch(
    source,
    /\b(?:getItem|setItem|removeItem)\(\s*['"]/,
    'every storage access goes through the one key constant',
  );
  assert.ok(source.includes('storage.getItem(TASK_PANE_WIDTH_STORAGE_KEY)'));
  assert.ok(source.includes('storage.setItem(TASK_PANE_WIDTH_STORAGE_KEY, JSON.stringify(payload))'));
  assert.ok(source.includes('storage.removeItem(TASK_PANE_WIDTH_STORAGE_KEY)'));
  assert.doesNotMatch(source, /\.clear\(|\.key\(/, 'the store never touches other storage entries');
  assert.ok(source.includes('clampTaskPaneWidth'), 'hydrate/set reuse the pure clamp arithmetic');
  for (const name of [
    'taskPaneWidthSnapshot',
    'taskPaneWidthValue',
    'subscribeTaskPaneWidth',
    'hydrateTaskPaneWidth',
    'setTaskPaneWidth',
    'resetTaskPaneWidthState',
  ]) {
    assert.ok(source.includes(`export function ${name}`), `the width store exports ${name}`);
  }
  assert.ok(source.includes('Object.freeze'), 'published snapshots are frozen');
  assert.doesNotMatch(source, /[\u3400-\u4dbf\u4e00-\u9fff]/, 'the store carries no raw copy');
});
export { COMPONENT, CSS, RESIZE, SCOPE, STORE, between, blockFor, en, hydrateWith, memoryStorage, physicalLines, replaceLocalStorage, scopedRules, stripComments, withLocalStorage, zh };
