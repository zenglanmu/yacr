// Mechanical Task Pane pin persistence and new-document auto-collapse.
//
// The pin store persists its boolean under one versioned localStorage key
// (`yacr.mechanical.taskPanePinned` v1 `{version, pinned}`). A real change
// writes only that key; a repeated value writes nothing; reset removes only
// that key and restores pinned=true. Hydration is safe for absent/blocked
// storage, bad JSON, a wrong version and a non-boolean pinned value (all fall
// back to true) and never throws. Separately, an unpinned, expanded, visible
// pane collapses when `shell.status.documentLabel` changes to a different
// non-empty document label; a first observation, a missing label, a pinned,
// hidden or already collapsed pane never collapses. The store and helper are
// imported and executed; the component is read as shipped source.
import test, { afterEach, beforeEach } from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { readModule } from './helpers.ts';
import {
  TASK_PANE_PIN_STORAGE_KEY,
  TASK_PANE_PIN_STORAGE_VERSION,
  hydrateTaskPanePin,
  resetTaskPanePinState,
  setPinned,
  subscribeTaskPanePin,
  taskPanePinSnapshot,
  togglePinned,
} from '../src/domains/mechanical/taskpane-pin-store.ts';
import {
  shouldAutoCollapseTaskPaneForDocument,
} from '../src/domains/mechanical/taskpane-autocollapse.ts';
import {
  resetTaskPaneUiState,
  setCollapsed,
  setOpenContent,
  taskPaneUiSnapshot,
  toggleCollapsed,
} from '../src/domains/mechanical/taskpane-ui-store.ts';

const COMPONENT = 'domains/mechanical/MechanicalTaskPane.tsx';

beforeEach(() => {
  resetTaskPanePinState();
  resetTaskPaneUiState();
});
afterEach(() => {
  resetTaskPanePinState();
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
  const storage = memoryStorage({ [TASK_PANE_PIN_STORAGE_KEY]: raw });
  withLocalStorage(storage, () => {
    assert.doesNotThrow(() => hydrateTaskPanePin(), raw);
  });
  return storage;
}

test('a real pin change writes only the versioned pin key and a repeated state writes nothing', () => {
  const storage = memoryStorage();
  withLocalStorage(storage, () => {
    assert.equal(TASK_PANE_PIN_STORAGE_KEY, 'yacr.mechanical.taskPanePinned');
    assert.equal(TASK_PANE_PIN_STORAGE_VERSION, 1);

    assert.equal(setPinned(true), false, 'the default pinned=true writes nothing');
    assert.equal(storage.writes, 0);

    assert.equal(setPinned(false), true);
    assert.equal(storage.entries.size, 1, 'only the single pin key is written');
    assert.deepEqual(JSON.parse(storage.entries.get(TASK_PANE_PIN_STORAGE_KEY)), {
      version: 1,
      pinned: false,
    });
    assert.deepEqual(
      Object.keys(JSON.parse(storage.entries.get(TASK_PANE_PIN_STORAGE_KEY))),
      ['version', 'pinned'],
      'the v1 write order is version, pinned',
    );
    assert.equal(storage.writes, 1);

    assert.equal(setPinned(false), false, 'a repeated state writes nothing');
    assert.equal(storage.writes, 1);

    assert.equal(togglePinned(), true);
    assert.deepEqual(JSON.parse(storage.entries.get(TASK_PANE_PIN_STORAGE_KEY)), {
      version: 1,
      pinned: true,
    });
    assert.equal(storage.writes, 2);
    assert.equal(setPinned(true), false, 'a repeated state after toggle writes nothing');
    assert.equal(storage.writes, 2);

    assert.equal(togglePinned(), true);
    assert.equal(storage.writes, 3);
    assert.deepEqual(JSON.parse(storage.entries.get(TASK_PANE_PIN_STORAGE_KEY)), {
      version: 1,
      pinned: false,
    });
    assert.equal(storage.entries.size, 1);
  });
});

test('reset removes only the pin key and restores default; a restart hydrates the persisted state', () => {
  const storage = memoryStorage();
  withLocalStorage(storage, () => {
    assert.equal(setPinned(false), true);
    const persisted = storage.entries.get(TASK_PANE_PIN_STORAGE_KEY);
    storage.entries.set('unrelated.key', 'keep');

    resetTaskPanePinState();
    assert.equal(storage.entries.has(TASK_PANE_PIN_STORAGE_KEY), false, 'reset removes the pin key');
    assert.equal(storage.entries.get('unrelated.key'), 'keep', 'reset never touches other keys');
    assert.deepEqual(taskPanePinSnapshot(), { pinned: true }, 'reset restores pinned=true');

    storage.entries.set(TASK_PANE_PIN_STORAGE_KEY, persisted);
    hydrateTaskPanePin();
    assert.deepEqual(taskPanePinSnapshot(), { pinned: false }, 'a restart restores the persisted unpinned state');
    assert.equal(Object.isFrozen(taskPanePinSnapshot()), true);

    let calls = 0;
    const unsubscribe = subscribeTaskPanePin(() => { calls += 1; });
    hydrateTaskPanePin();
    assert.equal(calls, 0, 'hydrating the same state publishes nothing');
    unsubscribe();

    assert.equal(togglePinned(), true);
    assert.deepEqual(JSON.parse(storage.entries.get(TASK_PANE_PIN_STORAGE_KEY)), {
      version: 1,
      pinned: true,
    });
  });
});

test('hydrating a persisted pinned=false publishes a frozen snapshot', () => {
  resetTaskPanePinState();
  const storage = hydrateWith(JSON.stringify({ version: 1, pinned: false }));
  assert.deepEqual(taskPanePinSnapshot(), { pinned: false });
  assert.equal(Object.isFrozen(taskPanePinSnapshot()), true);
  assert.equal(storage.writes, 0, 'hydration reads without writing');
  resetTaskPanePinState();
});

test('bad JSON, wrong versions and non-boolean pinned values fall back to pinned=true without throwing', () => {
  for (const raw of [
    '',
    '{',
    'null',
    '[]',
    'true',
    '"false"',
    '{}',
    '{"version":1}',
    '{"version":1,"pinned":"false"}',
    '{"version":1,"pinned":0}',
    '{"version":1,"pinned":null}',
    '{"version":2,"pinned":false}',
    '{"pinned":false}',
  ]) {
    resetTaskPanePinState();
    hydrateWith(raw);
    assert.deepEqual(taskPanePinSnapshot(), { pinned: true }, `bad payload falls back: ${raw}`);
  }
});

test('absent, throwing or getter-throwing storage falls back safely and keeps in-memory behaviour', () => {
  withLocalStorage(undefined, () => {
    assert.doesNotThrow(() => hydrateTaskPanePin());
    assert.deepEqual(taskPanePinSnapshot(), { pinned: true });
    assert.equal(setPinned(false), true);
    assert.equal(taskPanePinSnapshot().pinned, false, 'the in-memory session still changes');
    assert.doesNotThrow(() => resetTaskPanePinState());
    assert.equal(taskPanePinSnapshot().pinned, true);
  });

  const throwing = {
    getItem() { throw new Error('denied'); },
    setItem() { throw new Error('denied'); },
    removeItem() { throw new Error('denied'); },
  };
  withLocalStorage(throwing, () => {
    assert.doesNotThrow(() => hydrateTaskPanePin());
    assert.deepEqual(taskPanePinSnapshot(), { pinned: true });
    assert.equal(setPinned(false), true);
    assert.equal(taskPanePinSnapshot().pinned, false, 'the in-memory session still changes');
    assert.doesNotThrow(() => resetTaskPanePinState());
    assert.equal(taskPanePinSnapshot().pinned, true);
  });

  const restore = replaceLocalStorage({
    get() { throw new Error('SecurityError'); },
  });
  try {
    assert.doesNotThrow(() => hydrateTaskPanePin());
    assert.deepEqual(taskPanePinSnapshot(), { pinned: true });
    assert.equal(setPinned(false), true);
    assert.equal(taskPanePinSnapshot().pinned, false);
    assert.doesNotThrow(() => resetTaskPanePinState());
    assert.equal(taskPanePinSnapshot().pinned, true);
  } finally {
    restore();
  }
});

test('a document-label change collapses only an unpinned, expanded, visible pane', () => {
  assert.equal(
    shouldAutoCollapseTaskPaneForDocument('a.dwg', 'b.dwg', true, false, false),
    true,
    'a different document label while unpinned collapses',
  );
  assert.equal(
    shouldAutoCollapseTaskPaneForDocument('a.dwg', 'a.dwg', true, false, false),
    false,
    'the same document label never collapses',
  );
  assert.equal(
    shouldAutoCollapseTaskPaneForDocument(null, 'b.dwg', true, false, false),
    false,
    'the first observation (initial mount) never collapses',
  );
  assert.equal(
    shouldAutoCollapseTaskPaneForDocument('a.dwg', null, true, false, false),
    false,
    'a missing current label never collapses',
  );
  assert.equal(
    shouldAutoCollapseTaskPaneForDocument(null, null, true, false, false),
    false,
    'a missing label on both sides never collapses',
  );
  assert.equal(
    shouldAutoCollapseTaskPaneForDocument('a.dwg', '', true, false, false),
    false,
    'an empty current label never collapses',
  );
  assert.equal(
    shouldAutoCollapseTaskPaneForDocument('', 'b.dwg', true, false, false),
    false,
    'an empty previous label never collapses',
  );
  assert.equal(
    shouldAutoCollapseTaskPaneForDocument(undefined, 'b.dwg', true, false, false),
    false,
    'a missing previous label never collapses',
  );
  assert.equal(
    shouldAutoCollapseTaskPaneForDocument('a.dwg', 'b.dwg', false, false, false),
    false,
    'a hidden pane never collapses',
  );
  assert.equal(
    shouldAutoCollapseTaskPaneForDocument('a.dwg', 'b.dwg', true, true, false),
    false,
    'an already collapsed pane never collapses',
  );
  assert.equal(
    shouldAutoCollapseTaskPaneForDocument('a.dwg', 'b.dwg', true, false, true),
    false,
    'a pinned pane never collapses',
  );
  assert.equal(
    shouldAutoCollapseTaskPaneForDocument('a.dwg', 'b.dwg', false, true, true),
    false,
  );
});

test('new-document auto-collapse reuses the existing collapse transition and clears the drawer', () => {
  setOpenContent('view_palette');
  assert.equal(setPinned(false), true);
  const collapse = shouldAutoCollapseTaskPaneForDocument(
    'a.dwg',
    'b.dwg',
    true,
    taskPaneUiSnapshot().collapsed,
    taskPanePinSnapshot().pinned,
  );
  assert.equal(collapse, true);
  setCollapsed(true);
  assert.deepEqual(
    taskPaneUiSnapshot(),
    { collapsed: true, openContent: null },
    'the new-document transition closes the drawer and collapses the rail',
  );
  assert.equal(taskPanePinSnapshot().pinned, false, 'the pin state survives the document collapse');
  toggleCollapsed();
  assert.deepEqual(taskPaneUiSnapshot(), { collapsed: false, openContent: null }, 'the rail toggle expands again');
  assert.equal(togglePinned(), true);
  assert.equal(taskPanePinSnapshot().pinned, true);
});

test('the component wires the document-label effect through the pure helper before the render gate', async () => {
  const component = stripComments(await readModule(COMPONENT));
  assert.match(
    component,
    /import\s*\{[^}]*\bshouldAutoCollapseTaskPaneForDocument\b[^}]*\}\s*from '\.\/taskpane-autocollapse\.ts';/,
  );
  assert.ok(
    component.includes('const rawDocumentLabel = shell.status?.documentLabel;'),
    'the effect reads the host document label from shell.status',
  );
  assert.ok(
    component.includes('const documentLabel = typeof rawDocumentLabel === \'string\' ? rawDocumentLabel : null;'),
    'a missing or non-string host label becomes null',
  );
  assert.ok(
    component.includes('const previousDocumentLabel = useRef<string | null>(null);'),
    'a previous-label ref avoids collapsing on first mount',
  );
  const effect = between(
    component,
    'const previous = previousDocumentLabel.current;',
    '}, [documentLabel, visible, collapsed, pinned]);',
  );
  assert.ok(effect.includes('previousDocumentLabel.current = documentLabel;'), 'the ref records the current label');
  assert.ok(effect.includes('shouldAutoCollapseTaskPaneForDocument('), 'the effect uses the pure classifier');
  assert.ok(effect.includes('setCollapsed(true);'), 'the effect collapses through the existing UI store');
  const effectAt = component.indexOf('shouldAutoCollapseTaskPaneForDocument(');
  const early = component.search(/if \(\s*renderedDomain/);
  assert.ok(effectAt > 0 && effectAt < early, 'the document collapse effect runs before the render gate');
  assert.equal(component.includes('setCollapsed(false)'), false, 'the component never expands the collapse flag directly');
  assert.equal(
    (component.match(/setCollapsed\(/g) ?? []).length,
    2,
    'only the two unpinned auto-collapse paths set the collapse flag directly',
  );
  assert.equal(
    (component.match(/\[documentLabel, visible, collapsed, pinned\]/g) ?? []).length,
    1,
    'one document-label effect with explicit dependencies',
  );
});

test('the new-document path adds no command, IPC, storage access or raw copy', async () => {
  const auto = stripComments(await readModule('domains/mechanical/taskpane-autocollapse.ts'));
  for (const token of [
    'invoke(',
    'queueCadCommand',
    'localStorage',
    'sessionStorage',
    'indexedDB',
    'cad_',
    'cad_command',
    'window.',
    'document.',
    '@tauri-apps',
    'fetch(',
    "from 'react'",
    'writeSetting',
    'readSettings',
  ]) {
    assert.equal(auto.includes(token), false, `auto-collapse module must not use ${token}`);
  }
  assert.ok(auto.includes('shouldAutoCollapseTaskPaneForDocument'), 'the helper classifies document changes');

  const component = stripComments(await readModule(COMPONENT));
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
    'SHELL_ACTIONS.taskPane',
  ]) {
    assert.equal(component.includes(banned), false, `the pane must not add ${banned}`);
  }
});

test('the persistence and document-collapse suite stays within the file-size gate', async () => {
  const text = await readFile(new URL(import.meta.url), 'utf8');
  const lines = physicalLines(text);
  assert.ok(lines > 0 && lines <= 1000, `test/mechanical-taskpane-pin-persist.test.ts has ${lines} lines`);
});
