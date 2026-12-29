// Split out of `context-toolbar-persist.test.ts` (piece 2) to keep both files within the 500-line gate.
import test, { afterEach, beforeEach } from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { readModule } from './helpers.ts';
import {
  CONTEXT_TOOLBAR_STORAGE_KEY,
  CONTEXT_TOOLBAR_STORAGE_VERSION,
  contextToolbarSnapshot,
  hydrateContextToolbar,
  parseContextToolbarStorage,
  reloadContextToolbarForTests,
  resetContextToolbar,
  setContextToolbarStorageForTests,
  setShowFlipAlignmentLockRotation,
  setShowInShortcutMenu,
  setShowOnSelection,
  setShowQuickConfigurations,
  setShowQuickMates,
  subscribeContextToolbar,
} from '../src/domains/mechanical/context-toolbar-store.ts';


const STORE = 'domains/mechanical/context-toolbar-store.ts';

beforeEach(() => {
  setContextToolbarStorageForTests(null);
});
afterEach(() => {
  setContextToolbarStorageForTests(null);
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
    gets: 0,
    keys: [],
    getItem: key => {
      storage.gets += 1;
      storage.keys.push(key);
      return entries.has(key) ? entries.get(key) : null;
    },
    setItem: (key, value) => {
      storage.writes += 1;
      storage.keys.push(key);
      entries.set(key, String(value));
    },
    removeItem: key => {
      storage.removes += 1;
      storage.keys.push(key);
      entries.delete(key);
    },
  };
  return storage;
}

function withInjected(storage, body) {
  setContextToolbarStorageForTests(storage);
  try {
    return body(storage);
  } finally {
    setContextToolbarStorageForTests(null);
  }
}

function replaceLocalStorage(descriptor) {
  const previous = Object.getOwnPropertyDescriptor(globalThis, 'localStorage');
  Object.defineProperty(globalThis, 'localStorage', { configurable: true, ...descriptor });
  return () => {
    if (previous === undefined) delete globalThis.localStorage;
    else Object.defineProperty(globalThis, 'localStorage', previous);
  };
}

const valid = (
  showOnSelection,
  showQuickConfigurations,
  showInShortcutMenu = true,
  showQuickMates = true,
  showFlipAlignmentLockRotation = true,
) => JSON.stringify({
  version: CONTEXT_TOOLBAR_STORAGE_VERSION,
  showOnSelection,
  showQuickConfigurations,
  showInShortcutMenu,
  showQuickMates,
  showFlipAlignmentLockRotation,
});

test('a real change writes only the single versioned key and preserves the other preference', () => {
  const storage = memoryStorage();
  withInjected(storage, () => {
    assert.equal(CONTEXT_TOOLBAR_STORAGE_KEY, 'yacr.mechanical.contextToolbar');
    assert.equal(CONTEXT_TOOLBAR_STORAGE_VERSION, 1);
    assert.deepEqual(
      contextToolbarSnapshot(),
      { showOnSelection: true, showQuickConfigurations: true, showInShortcutMenu: true, showQuickMates: true, showFlipAlignmentLockRotation: true },
    );
    assert.equal(storage.writes, 0, 'the defaults write nothing');

    let calls = 0;
    const unsubscribe = subscribeContextToolbar(() => { calls += 1; });
    const initial = contextToolbarSnapshot();

    setShowOnSelection(true);
    setShowOnSelection('false');
    setShowQuickConfigurations(0);
    setShowQuickConfigurations(null);
    setShowInShortcutMenu('false');
    setShowInShortcutMenu(null);
    setShowQuickMates('false');
    setShowQuickMates(null);
    setShowFlipAlignmentLockRotation('false');
    setShowFlipAlignmentLockRotation(null);
    assert.equal(storage.writes, 0, 'repeated and invalid values write nothing');
    assert.equal(calls, 0, 'repeated and invalid values publish nothing');
    assert.equal(contextToolbarSnapshot(), initial, 'a no-op keeps the same reference');

    setShowQuickConfigurations(false);
    assert.equal(storage.writes, 1);
    assert.equal(storage.entries.size, 1, 'only the single context toolbar key is written');
    assert.deepEqual(JSON.parse(storage.entries.get(CONTEXT_TOOLBAR_STORAGE_KEY)), {
      version: 1,
      showOnSelection: true,
      showQuickConfigurations: false,
      showInShortcutMenu: true,
      showQuickMates: true,
      showFlipAlignmentLockRotation: true,
    });
    assert.deepEqual(
      Object.keys(JSON.parse(storage.entries.get(CONTEXT_TOOLBAR_STORAGE_KEY))),
      ['version', 'showOnSelection', 'showQuickConfigurations', 'showInShortcutMenu', 'showQuickMates', 'showFlipAlignmentLockRotation'],
      'the v1 write order is version, showOnSelection, showQuickConfigurations, showInShortcutMenu, showQuickMates, showFlipAlignmentLockRotation',
    );
    assert.equal(calls, 1);
    assert.equal(Object.isFrozen(contextToolbarSnapshot()), true);
    assert.equal(initial.showQuickConfigurations, true, 'the previous snapshot is unchanged');

    setShowQuickConfigurations(false);
    assert.equal(storage.writes, 1, 'a repeated quick-configurations value writes nothing');

    setShowOnSelection(false);
    assert.equal(storage.writes, 2);
    assert.deepEqual(JSON.parse(storage.entries.get(CONTEXT_TOOLBAR_STORAGE_KEY)), {
      version: 1,
      showOnSelection: false,
      showQuickConfigurations: false,
      showInShortcutMenu: true,
      showQuickMates: true,
      showFlipAlignmentLockRotation: true,
    });
    assert.equal(calls, 2);

    storage.entries.set('unrelated.key', 'keep');
    setShowQuickConfigurations(true);
    assert.equal(storage.writes, 3);
    assert.deepEqual(JSON.parse(storage.entries.get(CONTEXT_TOOLBAR_STORAGE_KEY)), {
      version: 1,
      showOnSelection: false,
      showQuickConfigurations: true,
      showInShortcutMenu: true,
      showQuickMates: true,
      showFlipAlignmentLockRotation: true,
    });
    assert.equal(storage.entries.get('unrelated.key'), 'keep', 'other keys are never touched');
    assert.equal(storage.removes, 0);
    assert.ok(storage.keys.every(key => key === CONTEXT_TOOLBAR_STORAGE_KEY));
    unsubscribe();
  });
});

test('the parser accepts only a complete v1 boolean payload and ignores unknown fields', () => {
  assert.equal(parseContextToolbarStorage(null), null);
  assert.equal(parseContextToolbarStorage(undefined), null);
  assert.equal(parseContextToolbarStorage(''), null);
  assert.equal(parseContextToolbarStorage('{'), null);
  assert.equal(parseContextToolbarStorage('null'), null);
  assert.equal(parseContextToolbarStorage('true'), null);
  assert.equal(parseContextToolbarStorage('1'), null);
  assert.equal(parseContextToolbarStorage('[]'), null);
  assert.equal(parseContextToolbarStorage('"text"'), null);
  assert.equal(parseContextToolbarStorage(JSON.stringify({ version: 2, showOnSelection: false, showQuickConfigurations: false })), null);
  assert.equal(parseContextToolbarStorage(JSON.stringify({ version: '1', showOnSelection: false, showQuickConfigurations: false })), null);
  assert.equal(parseContextToolbarStorage(JSON.stringify({ showOnSelection: false, showQuickConfigurations: false, showInShortcutMenu: true })), null);
  assert.equal(parseContextToolbarStorage(JSON.stringify({ version: 1 })), null, 'missing both fields defaults');
  assert.equal(parseContextToolbarStorage(JSON.stringify({ version: 1, showOnSelection: false })), null, 'missing one field defaults');
  assert.equal(parseContextToolbarStorage(JSON.stringify({ version: 1, showQuickConfigurations: false })), null, 'missing one field defaults');
  assert.equal(parseContextToolbarStorage(JSON.stringify({ version: 1, showOnSelection: 1, showQuickConfigurations: false })), null);
  assert.equal(parseContextToolbarStorage(JSON.stringify({ version: 1, showOnSelection: false, showQuickConfigurations: 'false' })), null);
  assert.equal(parseContextToolbarStorage(JSON.stringify({ version: 1, showOnSelection: null, showQuickConfigurations: false })), null);
  assert.equal(
    parseContextToolbarStorage(JSON.stringify({ version: 1, showOnSelection: false, showQuickConfigurations: false, showInShortcutMenu: 'false' })),
    null,
    'a present but wrong-typed showInShortcutMenu rejects the whole payload',
  );
  assert.equal(
    parseContextToolbarStorage(JSON.stringify({ version: 1, showOnSelection: false, showQuickConfigurations: false, showInShortcutMenu: null })),
    null,
  );
  assert.equal(
    parseContextToolbarStorage(JSON.stringify({ version: 1, showOnSelection: false, showQuickConfigurations: false, showInShortcutMenu: 1 })),
    null,
  );
  assert.equal(
    parseContextToolbarStorage(JSON.stringify({ version: 1, showOnSelection: false, showQuickConfigurations: false, showQuickMates: 'false' })),
    null,
    'a present but wrong-typed showQuickMates rejects the whole payload',
  );
  assert.equal(
    parseContextToolbarStorage(JSON.stringify({ version: 1, showOnSelection: false, showQuickConfigurations: false, showQuickMates: null })),
    null,
  );
  assert.equal(
    parseContextToolbarStorage(JSON.stringify({ version: 1, showOnSelection: false, showQuickConfigurations: false, showQuickMates: 1 })),
    null,
  );
  assert.equal(
    parseContextToolbarStorage(JSON.stringify({ version: 1, showOnSelection: false, showQuickConfigurations: false, showFlipAlignmentLockRotation: 'false' })),
    null,
    'a present but wrong-typed showFlipAlignmentLockRotation rejects the whole payload',
  );
  assert.equal(
    parseContextToolbarStorage(JSON.stringify({ version: 1, showOnSelection: false, showQuickConfigurations: false, showFlipAlignmentLockRotation: null })),
    null,
  );
  assert.equal(
    parseContextToolbarStorage(JSON.stringify({ version: 1, showOnSelection: false, showQuickConfigurations: false, showFlipAlignmentLockRotation: 1 })),
    null,
  );
  assert.equal(parseContextToolbarStorage(JSON.stringify({ version: 1, showOnSelection: false, showQuickConfigurations: false, note: 'x'.repeat(5000) })), null, 'oversized payloads are refused');

  const unknown = parseContextToolbarStorage(JSON.stringify({
    version: 1,
    showOnSelection: false,
    showQuickConfigurations: true,
    futureField: ['ignored'],
  }));
  assert.deepEqual(
    unknown,
    { showOnSelection: false, showQuickConfigurations: true, showInShortcutMenu: true, showQuickMates: true, showFlipAlignmentLockRotation: true },
    'unknown fields are ignored and missing legacy showInShortcutMenu/showQuickMates default to true',
  );
  assert.equal(Object.isFrozen(unknown), true);
  assert.deepEqual(
    parseContextToolbarStorage(JSON.stringify({ version: 1, showOnSelection: false, showQuickConfigurations: false })),
    { showOnSelection: false, showQuickConfigurations: false, showInShortcutMenu: true, showQuickMates: true, showFlipAlignmentLockRotation: true },
    'a legacy v1 payload without showInShortcutMenu/showQuickMates keeps the other two values and defaults the new ones',
  );
  assert.deepEqual(
    parseContextToolbarStorage(valid(false, false)),
    { showOnSelection: false, showQuickConfigurations: false, showInShortcutMenu: true, showQuickMates: true, showFlipAlignmentLockRotation: true },
  );
  assert.deepEqual(
    parseContextToolbarStorage(valid(false, true, false)),
    { showOnSelection: false, showQuickConfigurations: true, showInShortcutMenu: false, showQuickMates: true, showFlipAlignmentLockRotation: true },
    'the values restore independently',
  );
  assert.deepEqual(
    parseContextToolbarStorage(valid(false, true, false, false)),
    { showOnSelection: false, showQuickConfigurations: true, showInShortcutMenu: false, showQuickMates: false, showFlipAlignmentLockRotation: true },
    'showQuickMates restores independently of the other three',
  );
  assert.deepEqual(
    parseContextToolbarStorage(valid(false, true, false, false, false)),
    { showOnSelection: false, showQuickConfigurations: true, showInShortcutMenu: false, showQuickMates: false, showFlipAlignmentLockRotation: false },
    'showFlipAlignmentLockRotation restores independently of the other four',
  );
  assert.deepEqual(
    parseContextToolbarStorage(valid(true, true)),
    { showOnSelection: true, showQuickConfigurations: true, showInShortcutMenu: true, showQuickMates: true, showFlipAlignmentLockRotation: true },
  );
});

test('hydration falls back to defaults without writing or removing storage and notifies only on change', () => {
  const storage = memoryStorage();
  withInjected(storage, () => {
    assert.deepEqual(contextToolbarSnapshot(), { showOnSelection: true, showQuickConfigurations: true, showInShortcutMenu: true, showQuickMates: true, showFlipAlignmentLockRotation: true });
    assert.equal(storage.writes + storage.removes, 0, 'an absent key writes and removes nothing');
    assert.ok(storage.gets >= 1, 'injection hydration reads the key once and writes nothing');

    let calls = 0;
    const unsubscribe = subscribeContextToolbar(() => { calls += 1; });
    const before = contextToolbarSnapshot();

    hydrateContextToolbar();
    assert.equal(calls, 0, 'hydrating the same state publishes nothing');
    assert.equal(contextToolbarSnapshot(), before, 'hydrating an unchanged state keeps the reference');

    setShowOnSelection(false);
    assert.equal(calls, 1);
    const writes = storage.writes;
    const removes = storage.removes;

    storage.entries.set(CONTEXT_TOOLBAR_STORAGE_KEY, '{bad json');
    hydrateContextToolbar();
    assert.deepEqual(contextToolbarSnapshot(), { showOnSelection: true, showQuickConfigurations: true, showInShortcutMenu: true, showQuickMates: true, showFlipAlignmentLockRotation: true }, 'bad JSON defaults');
    assert.equal(calls, 2, 'a real hydration change notifies once');
    assert.equal(storage.writes, writes, 'hydration does not write');
    assert.equal(storage.removes, removes, 'hydration does not remove');

    storage.entries.set(CONTEXT_TOOLBAR_STORAGE_KEY, JSON.stringify({ version: 2, showOnSelection: false, showQuickConfigurations: false }));
    hydrateContextToolbar();
    assert.deepEqual(contextToolbarSnapshot(), { showOnSelection: true, showQuickConfigurations: true, showInShortcutMenu: true, showQuickMates: true, showFlipAlignmentLockRotation: true }, 'wrong version defaults');
    assert.equal(calls, 2, 'a hydration that keeps the default publishes nothing');

    storage.entries.set(CONTEXT_TOOLBAR_STORAGE_KEY, valid(false, true));
    hydrateContextToolbar();
    assert.deepEqual(contextToolbarSnapshot(), { showOnSelection: false, showQuickConfigurations: true, showInShortcutMenu: true, showQuickMates: true, showFlipAlignmentLockRotation: true }, 'valid persisted state restores');
    assert.equal(calls, 3);
    assert.equal(Object.isFrozen(contextToolbarSnapshot()), true);
    assert.equal(storage.writes, writes, 'valid hydration does not write');
    assert.equal(storage.removes, removes, 'valid hydration does not remove');

    hydrateContextToolbar();
    assert.equal(calls, 3, 'repeating hydration of the same state stays silent');
    unsubscribe();
  });
});

test('another window writing or clearing the key re-hydrates without writing back', () => {
  const storage = memoryStorage({ 'unrelated.key': 'keep' });
  withInjected(storage, () => {
    let calls = 0;
    const unsubscribe = subscribeContextToolbar(() => { calls += 1; });
    const writes = storage.writes;
    const removes = storage.removes;

    storage.entries.set(CONTEXT_TOOLBAR_STORAGE_KEY, valid(false, true));
    hydrateContextToolbar();
    assert.deepEqual(
      contextToolbarSnapshot(),
      { showOnSelection: false, showQuickConfigurations: true, showInShortcutMenu: true, showQuickMates: true, showFlipAlignmentLockRotation: true },
      'a foreign write restores the persisted pair',
    );
    assert.equal(calls, 1, 'the foreign change publishes once');
    assert.equal(storage.writes, writes, 'a foreign write is never echoed back');
    assert.equal(storage.removes, removes, 'a foreign write is not removed');

    hydrateContextToolbar();
    assert.equal(calls, 1, 're-hydrating the same foreign state stays silent');

    storage.entries.delete(CONTEXT_TOOLBAR_STORAGE_KEY);
    hydrateContextToolbar();
    assert.deepEqual(
      contextToolbarSnapshot(),
      { showOnSelection: true, showQuickConfigurations: true, showInShortcutMenu: true, showQuickMates: true, showFlipAlignmentLockRotation: true },
      'a clear returns both preferences to the defaults',
    );
    assert.equal(calls, 2, 'the clear publishes once');
    assert.equal(storage.entries.get('unrelated.key'), 'keep', 'other keys are untouched');
    assert.equal(storage.writes, writes, 'a clear is not written back');
    assert.equal(storage.removes, removes, 'a clear is not removed again');
    unsubscribe();
  });
});

test('storage is injected/reloaded and a restart restores all five persisted preferences', () => {
  const storage = memoryStorage();
  withInjected(storage, () => {
    setShowOnSelection(false);
    setShowQuickConfigurations(false);
    setShowInShortcutMenu(false);
    setShowQuickMates(false);
    setShowFlipAlignmentLockRotation(false);
    assert.deepEqual(
      contextToolbarSnapshot(),
      { showOnSelection: false, showQuickConfigurations: false, showInShortcutMenu: false, showQuickMates: false, showFlipAlignmentLockRotation: false },
    );

    let calls = 0;
    const unsubscribe = subscribeContextToolbar(() => { calls += 1; });
    reloadContextToolbarForTests();
    assert.deepEqual(
      contextToolbarSnapshot(),
      { showOnSelection: false, showQuickConfigurations: false, showInShortcutMenu: false, showQuickMates: false, showFlipAlignmentLockRotation: false },
      'a reload/restart restores the persisted quintuple',
    );
    assert.equal(calls, 1, 'reload notifies only because the default snapshot really changed');
    assert.equal(Object.isFrozen(contextToolbarSnapshot()), true);
    const writes = storage.writes;
    hydrateContextToolbar();
    assert.equal(calls, 1);
    assert.equal(storage.writes, writes, 'restart hydration writes nothing');

    // The storage-injection hook itself forgets the cached snapshot and
    // hydrates again, so it models a fresh launch too.
    setContextToolbarStorageForTests(storage);
    assert.deepEqual(
      contextToolbarSnapshot(),
      { showOnSelection: false, showQuickConfigurations: false, showInShortcutMenu: false, showQuickMates: false, showFlipAlignmentLockRotation: false },
    );
    unsubscribe();
  });
});

test('showInShortcutMenu changes independently, persists all five values and restores by reset', () => {
  const storage = memoryStorage();
  withInjected(storage, () => {
    let calls = 0;
    const unsubscribe = subscribeContextToolbar(() => { calls += 1; });

    setShowInShortcutMenu(false);
    assert.equal(calls, 1);
    assert.deepEqual(
      contextToolbarSnapshot(),
      { showOnSelection: true, showQuickConfigurations: true, showInShortcutMenu: false, showQuickMates: true, showFlipAlignmentLockRotation: true },
      'the shortcut-menu preference changes alone',
    );
    assert.equal(storage.writes, 1);
    assert.deepEqual(JSON.parse(storage.entries.get(CONTEXT_TOOLBAR_STORAGE_KEY)), {
      version: 1,
      showOnSelection: true,
      showQuickConfigurations: true,
      showInShortcutMenu: false,
      showQuickMates: true,
      showFlipAlignmentLockRotation: true,
    });

    setShowInShortcutMenu(false);
    assert.equal(calls, 1, 'repeating false writes and publishes nothing');
    assert.equal(storage.writes, 1);

    setShowOnSelection(false);
    assert.equal(calls, 2);
    assert.deepEqual(JSON.parse(storage.entries.get(CONTEXT_TOOLBAR_STORAGE_KEY)), {
      version: 1,
      showOnSelection: false,
      showQuickConfigurations: true,
      showInShortcutMenu: false,
      showQuickMates: true,
      showFlipAlignmentLockRotation: true,
    }, 'a change to another preference preserves the hidden shortcut-menu preference');

    // A legacy payload (no showInShortcutMenu) restores the old two values and
    // defaults the new one to true without rewriting storage.
    const writes = storage.writes;
    storage.entries.set(
      CONTEXT_TOOLBAR_STORAGE_KEY,
      JSON.stringify({ version: 1, showOnSelection: false, showQuickConfigurations: false }),
    );
    hydrateContextToolbar();
    assert.equal(calls, 3);
    assert.deepEqual(
      contextToolbarSnapshot(),
      { showOnSelection: false, showQuickConfigurations: false, showInShortcutMenu: true, showQuickMates: true, showFlipAlignmentLockRotation: true },
      'a legacy persisted payload defaults only the new preference',
    );
    assert.equal(storage.writes, writes, 'legacy hydration writes nothing back');

    resetContextToolbar();
    assert.deepEqual(
      contextToolbarSnapshot(),
      { showOnSelection: true, showQuickConfigurations: true, showInShortcutMenu: true, showQuickMates: true, showFlipAlignmentLockRotation: true },
      'reset restores the third preference to true too',
    );
    assert.equal(calls, 4);
    assert.equal(storage.entries.has(CONTEXT_TOOLBAR_STORAGE_KEY), false);
    unsubscribe();
  });
});
export { STORE, memoryStorage, physicalLines, replaceLocalStorage, stripComments, valid, withInjected };
